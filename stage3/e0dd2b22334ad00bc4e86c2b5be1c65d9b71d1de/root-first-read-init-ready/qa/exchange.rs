
// Test binary only; real dispatch, poll, pending, finish, Registry and FIFO.
// One OS process per case: the production tables remain one-shot.
#[cfg(all(test, qa_exchange, target_os="linux",target_arch="x86_64"))]
mod exchange_host {
use super::*;
use crate::user_copy::{Placement,Read,Buffer};
use core::{cell::RefCell,ffi::c_char};
extern crate std;
extern crate qa_reader;
extern crate qa_ipc;
extern crate qa_abi;
extern "C" {
    fn qa_prepare_view(volumes:u32,pid:u64);
    fn qa_registry()->u64;
    fn qa_providers();
    fn mrd_storage_entry_v1(entry:*const wire::Entry,bytes:u32)->u32;
}
const CONSOLE:u64=1;
const INIT:u64=10;
const MOUNT:u64=11;
const NONE:u32=0;
const BIND_PHASE:u32=1;
const FIRST:u32=2;
const READY:u32=3;
const RECEIPT:u32=4;
const EMPTY_POLL:u32=5;
const WAIT_STOP:u32=6;
const SEND_STOP:u32=7;
const OTHER:u32=8;
const ABSENT:u64=999;
const READER:u64=1;
#[derive(Clone,Copy)]
struct Frame {
    phase:u32,bytes:u32,deadline:u64,parked:bool,woken:bool,
    copied:u32,data:[u8;256]
}
impl Frame{
    const EMPTY:Self=Self{phase:NONE,bytes:0,deadline:0,parked:false,woken:false,copied:0,data:[0;256]};
}
struct Sim {
    case:u32,vol:u32,now:u64,who:u64,depth:u32,reserving:bool,permission:bool,
    calls:[Frame;2], grant:Option<Grant>, step:u32,
    clocks:[u32;9],visits:[u32;9],copies:[u32;9],dest:[u32;9],responses:[u64;9],
    samples:[u32;9],parts:u32,holds:u32,returns:u32,resets:u32,
    parks:[u32;9],wakes:[u32;9],serial:u64,
    started:bool,prepoll:bool,ready_sent:bool,supervised:bool,
    first_read_end:u64,receipt_end:u64,
}
impl Sim{
    fn new()->Self {
        Self{case:0,vol:0,now:10,who:CONSOLE,depth:0,reserving:true,permission:true,
            calls:[Frame::EMPTY;2],grant:None,step:NONE,
            clocks:[0;9],visits:[0;9],copies:[0;9],dest:[0;9],responses:[ABSENT;9],
            samples:[0;9],parts:0,holds:0,returns:0,resets:0,parks:[0;9],wakes:[0;9],serial:0,
            started:false,prepoll:false,ready_sent:false,supervised:false,
            first_read_end:0,receipt_end:0}
    }
}
std::thread_local! {static SIM: RefCell<Sim>=RefCell::new(Sim::new());}
fn sim<T>(f:impl FnOnce(&mut Sim)->T)->T{SIM.with(|s|f(&mut s.borrow_mut()))}
fn ledger<T>(f:impl FnOnce(&Store)->T)->T {unsafe{f(&*crate::BSP.0.get())}}
fn actor(t:u64)->usize {assert!(matches!(t,INIT|MOUNT));(t-INIT) as usize}
fn expected(t:u64,s:Space)->bool {
    matches!(t,INIT|MOUNT)&&s.token==100+t&&s.owner==sealed(actor(t),100+t).owner
}
fn address(t:u64)->u64{0x11000+0x1000*actor(t) as u64}
fn owner(t:u64)->Owner{
    let p=unsafe{crate::os_ipc_register_v1()};
    assert!(p.status==0 && p.reserved==0 && p.token!=0);
    Owner{pid:t+20,task:t,principal:p.token,space:t+100}
}
fn setup(vol:u32)->Grant {
    unsafe {qa_providers();qa_prepare_view(vol,30);}
    let mut g=Guard::enter().expect("console");
    assert!(g.supervisor);
    let p=owner(INIT);let w=owner(MOUNT);
    let src=g.store().first.source.unwrap();
    let jobs=g.store().first.workers.source.unwrap();
    let epoch=Epoch{view:1,inventory:2};
    assert!(unsafe{src.reserve.unwrap()(p,epoch)});
    let mut m=src.inspect(p,epoch).expect("resident table");
    assert!(unsafe{jobs.reserve.unwrap()(m.identity,w,6)});
    let job=unsafe{jobs.current.unwrap()(6)};
    assert!(job.valid(&m,0,w,&g.store().first.workers));
    assert_eq!(job.reader,READER);
    assert_eq!(job.worker.uid,997);
    unsafe{jobs.commit.unwrap()(w);}
    m.children[0]=w.pid;
    let s=g.store();
    s.issued=w.pid;s.first.returned=true;s.first.member=Some(m);
    for a in [p,w] {
        let init=a.task==INIT;
        s.slots[actor(a.task)]=Record{pid:a.pid,task:a.task,space:a.space,principal:a.principal,
            initial:init,parent:if init{0}else{p.pid},worker:if init{0}else{6},
            native_bytes:if init{354}else{86},reason:NO_RETURN,..EMPTY};
    }
    s.first.workers.jobs[0]=Some(job);
    sim(|x|{x.reserving=false;x.grant=Some(job);});
    assert!(live(s,0)==Some(job));
    job
}
#[no_mangle] static os_process_tick_hz_v1:u32=100;
#[no_mangle] extern "C" fn os_panic(_:*const c_char)->!{panic!("kernel ownership invariant")}
#[no_mangle] extern "C" fn os_thread_exit()->!{panic!("not entering hardware")}
#[no_mangle] extern "C" fn os_user_space_destroy_v1(_:Space)->bool{panic!("unexpected destroy")}

#[no_mangle] extern "C" fn os_user_space_native_release_v1(s:Space,reaper:*const c_void)->bool{
    assert!(expected(MOUNT,s)&&reaper==crate::reaper(1));
    joint(|j|{assert!(j.collected&&!j.freed);j.freed=true;});
    true
}
#[no_mangle] unsafe extern "C" fn os_user_space_init_receive_v1(s:Space,a:u64,r:*const Request,take:Perform)->crate::process_init::values::Answer{
    assert!(expected(INIT,s)&&a==address(INIT));
    let answer=take(r);
    assert_eq!((answer.status,answer.value),(u64::from(wire::AGAIN),0));
    answer
}
#[no_mangle] extern "C" fn os_thread_current_v1()->u64{sim(|x|x.who)}
#[no_mangle] extern "C" fn os_preempt_disable_v1()->bool{sim(|x|{x.depth+=1;true})}
#[no_mangle] extern "C" fn os_preempt_enable_v1()->bool{sim(|x|{assert!(x.depth>0);x.depth-=1;true})}
#[no_mangle] extern "C" fn os_thread_can_park_v1()->bool{sim(|x|x.depth==1)}
#[no_mangle] extern "C" fn os_scheduler_service_context_v1()->bool{sim(|x|x.who==CONSOLE&&x.depth==0)}
#[no_mangle] extern "C" fn os_scheduler_installed_console_v1()->bool{sim(|x|x.who==CONSOLE&&x.depth==1)}
#[no_mangle] extern "C" fn os_scheduler_process_live_v1(t:u64)->bool{matches!(t,INIT|MOUNT)&&sim(|x|!x.reserving)&&(t==INIT||!joint(|j|j.collected))}
#[no_mangle] extern "C" fn os_scheduler_installed_reserved_v1(t:u64,s:Space,r:u32)->bool {
    sim(|x|x.reserving) && expected(t,s) && matches!((t,r),(INIT,4)|(MOUNT,6))
}
#[no_mangle] extern "C" fn os_scheduler_native_current_v1(t:u64,s:Space)->bool {
    sim(|x|x.who==t&&x.depth==1)&&expected(t,s)
}
#[no_mangle] extern "C" fn os_user_space_installed_live_v1(s:Space,t:u64,r:u32)->bool{
    os_scheduler_process_live_v1(t)&&expected(t,s)&&matches!((t,r),(INIT,4)|(MOUNT,6))
}
#[no_mangle] extern "C" fn os_user_space_native_current_v1(s:Space,t:u64)->Placement {
    assert!(os_scheduler_native_current_v1(t,s));Placement{entry:0x10000,top:0x40000,pages:4,reserved:0}
}
#[no_mangle] extern "C" fn os_scheduler_installed_parked_v1(t:u64,s:Space,q:*const c_void)->bool{
    expected(t,s)&&q==wait_key(actor(t))&&sim(|x|x.depth==1&&x.who==CONSOLE&&x.calls[actor(t)].parked)
}
#[no_mangle] extern "C" fn os_user_copy_from_v1(s:Space,a:u64,n:usize)->Read {
    sim(|x|{
        let f=x.calls[actor(x.who)];
        assert!(expected(x.who,s)&&a==address(x.who)&&n==f.bytes as usize);
        Read{status:0,bytes:f.bytes,buffer:Buffer{data:f.data}}
    })
}
#[no_mangle] unsafe extern "C" fn os_user_space_installed_output_v1(s:Space,t:u64,r:u32,q:*const c_void,
    a:u64,cap:u32,n:u32,data:*const u8)->bool {
    assert!(os_scheduler_installed_parked_v1(t,s,q));
    assert!(matches!((t,r),(INIT,4)|(MOUNT,6)));
    sim(|x|{
        let f=&mut x.calls[actor(t)];
        assert_eq!(a,address(t));assert_eq!(cap,f.bytes);
        let j=f.phase as usize;
        if n==0 {
            assert!(data.is_null());x.dest[j]+=1;
            if f.phase==FIRST && matches!((x.case,x.dest[j]),(15,1)|(16,2)) {return false;}
        } else {
            assert!(!data.is_null()&&n<=cap&&f.copied==0);
            f.data[..n as usize].copy_from_slice(core::slice::from_raw_parts(data,n as usize));
            f.copied=n;x.copies[j]+=1;
        }
        true
    })
}
#[no_mangle] extern "C" fn qa_permission()->bool {sim(|x|x.permission)}
#[no_mangle] extern "C" fn os_ticks()->u64 {
    sim(|x|{
        let p=if x.who==CONSOLE{x.step}else{x.calls[actor(x.who)].phase};
        let j=p as usize;
        let k=x.clocks[j];x.clocks[j]+=1;
        // In a successful finite READ these are 0: admission; 1,2:
        // pending+broker; 3: Mounted sample; 4,5: pending+broker again.
        // SEND has no ABI deadline: the broker checks first_deadline
        // before/after its own sample. Other phases use separate indices.
        match (x.case,p,k) {
            (2,FIRST,0)|(3,FIRST,1)|(4,FIRST,2)|(5,FIRST,4)|(6,FIRST,5)|
            (8,READY,0)|(9,READY,2)|(22,READY,2)=>x.now=200,
            (10,READY,2)|(19,FIRST,3)=>x.now=199,
            (5,FIRST,1)=>x.now=111,(5,FIRST,3)=>x.now=195,
            (17,RECEIPT,3)=>x.now=500,
            (25,BIND_PHASE,3)=>x.now=110,
            _=>()
        }
        if matches!(x.case,37|46) && p==RECEIPT && x.samples[RECEIPT as usize]==1 {
            let count=joint(|j|{j.after_sample+=1;j.after_sample});
            if count==2 {x.now=if x.case==37{510}else{509};}
        }
        x.now
    })
}
#[no_mangle] extern "C" fn qa_sample_start()->bool {
    sim(|x|{
        assert!(x.who==CONSOLE&&x.depth==0);
        x.samples[x.step as usize]+=1;
        if (x.step==FIRST&&x.case==11)||(x.step==READY&&x.case==18){x.permission=false;}
        !(x.step==FIRST&&x.case==14)
    })
}
#[no_mangle] extern "C" fn qa_sample_part(){sim(|x|{x.parts+=1;})}
#[no_mangle] extern "C" fn qa_module_event(e:u32)->u32{
    let selected=ledger(|s|s.first.workers.io.selected());
    sim(|x|{
        assert!(x.who==CONSOLE&&x.depth==0);
        if e==3{x.resets+=1;return 0;}
        let Some(a)=selected else {
            // A bounded, empty pre-existing receive is still asleep.
            // Poll performs an idle refresh before revisiting the deadline.
            assert!(x.calls[0].parked && x.step==NONE);
            match e {1=>x.holds+=1,2=>x.returns+=1,_=>panic!()}
            return 0;
        };
        let f=x.calls[a.caller];
        assert_eq!(a.deadline,f.deadline);
        assert_eq!(a.capacity,f.bytes);
        assert!(f.parked && a.offer.generation==x.grant.unwrap().worker.generation);
        assert_eq!(a.offer.deadline,if matches!(a.offer.op,BIND|wire::SEND){0}else{f.deadline});
        assert_eq!(a.offer.current.owner.task,INIT+a.caller as u64);
        assert_eq!(a.offer.role,1);
        if e==1{
            assert_eq!(x.step,NONE);
            assert!(a.offer.serial>x.serial);
            x.serial=a.offer.serial;
            x.visits[f.phase as usize]+=1;
            if f.phase==FIRST && x.case==12{return 1;}
            x.holds+=1;x.step=f.phase;
            if matches!(x.case,20..=23) && f.phase==RECEIPT {
                assert_eq!(a.offer.deadline,if x.case==21{180}else{500});
            }
            if x.case==22 && f.phase==RECEIPT && x.visits[RECEIPT as usize]==2{x.now=x.receipt_end;}
        }else{
            assert_eq!(e,2);
            assert_eq!(x.step,f.phase);
            assert_eq!(a.offer.serial,x.serial);
            x.returns+=1;x.step=NONE;
            if x.case==10&&f.phase==READY{x.now=200;}
            if x.case==7&&f.phase==FIRST{x.now=200;}
            if x.case==46 && f.phase==RECEIPT && x.visits[RECEIPT as usize]==2 {
                assert_eq!(x.now,509);x.now=510;
            }
            if (x.case==13&&f.phase==FIRST)||(x.case==28&&f.phase==READY)||(x.case==42&&f.phase==RECEIPT&&x.visits[RECEIPT as usize]==2){return 1;}
        }
        0
    })
}

#[no_mangle] extern "C" fn os_thread_wake_v1(t:u64,q:*const c_void,cancel:bool)->bool{
    sim(|x|{
        if t==INIT && q==crate::key(1) {
            assert!(x.depth==1 && x.who==CONSOLE && !cancel);
            return false; // nobody blocked on the collection queue
        }
        assert!(x.depth==1&&x.who==CONSOLE&&!cancel&&q==wait_key(actor(t)));
        let f=&mut x.calls[actor(t)];assert!(f.parked&&!f.woken);
        f.parked=false;f.woken=true;x.wakes[f.phase as usize]+=1;
        if x.case==26&&f.phase==FIRST {x.now=200;}
        true
    })
}
fn handle(t:u64,op:u32)->u64{
    let a=sim(|x|x.grant.unwrap());
    match (t,op){
        (MOUNT,wire::READ)=>a.reader,(MOUNT,wire::RECV)=>a.local.recv,(MOUNT,wire::SEND)=>a.local.send,
        (MOUNT,wire::WRITE)=>a.local.error,(INIT,wire::RECV)=>a.ready_recv,(INIT,wire::SEND)=>a.stop_send,
        (INIT,wire::WRITE)=>ledger(|s|s.first.member.unwrap().local[2]),
        _=>panic!("unsupported service call")
    }
}
fn raw(t:u64,mut c:wire::Call,input:&[u8])->(wire::Reply,Frame){
    let op=c.selector as u32;
    let phase=match (t,op,c.c,c.d){
        (MOUNT,wire::READ,160,_)=>BIND_PHASE,(MOUNT,wire::READ,184,200)=>FIRST,
        (MOUNT,wire::SEND,8,0)=>READY,(INIT,wire::RECV,64,_)=>RECEIPT,
        (INIT,wire::SEND,7,_)=>SEND_STOP,(MOUNT,wire::RECV,64,0)=>EMPTY_POLL,
        (MOUNT,wire::RECV,64,_)=>WAIT_STOP,
        (INIT|MOUNT,wire::INFO|wire::PID|wire::TICKS|wire::WRITE,_,_)=>OTHER,
        (INIT,wire::WAIT,_,_)=>OTHER,
        _=>panic!("wrong call shape")
    };
    let j=actor(t);
    let mut phase=phase;
    if op==wire::RECV && t==INIT && c.a==ledger(|s|s.first.member.unwrap().local[4]) {
        assert_eq!(c.d,0);phase=OTHER;
    }
    if c.c!=0 {
        if !(phase==OTHER && op==wire::RECV) {assert_eq!(c.a,handle(t,op));}
        assert!(c.c<=256);
        c.b=address(t);
    }
    let prev=sim(|x|{
        assert_eq!(x.depth,0);assert!(!x.calls[j].parked);
        let mut f=Frame{phase,bytes:c.c as u32,deadline:c.d,..Frame::EMPTY};
        f.data[..input.len()].copy_from_slice(input);
        x.calls[j]=f;
        if phase==FIRST {assert_eq!(x.first_read_end,0);x.first_read_end=c.d;}
        if phase==RECEIPT {x.receipt_end=c.d;}
        core::mem::replace(&mut x.who,t)
    });
    let r=crate::process_native::qa_dispatch(c);
    assert!(unsafe{os_native_reply_valid_v1(c,r)});
    let f=sim(|x|{
        assert_eq!(x.depth,0);assert_eq!(x.who,t);x.who=prev;
        let f=x.calls[j];assert!(!f.parked);
        x.responses[phase as usize]=r.status;
        if phase==READY&&r.status==0{x.ready_sent=true;}
        if phase==RECEIPT&&r.status==0{x.supervised=true;}
        f
    });
    if matches!(op,wire::READ|wire::RECV)&&r.status==0{assert_eq!(r.value,f.copied as u64);}
    if phase==RECEIPT&&r.status==0{
        assert_eq!(r.value,8);assert_eq!(&f.data[..8],b"ready-v1");
        assert_eq!(ledger(|s|s.first.member.unwrap().ready),1);
    }
    (r,f)
}
fn queue_owner()->Option<usize>{
    ledger(|s|s.first.workers.io.slots.iter().flatten().filter(|a|a.reply.is_none()).min_by_key(|a|a.offer.serial).map(|a|a.caller))
}
fn pass(selected:Option<usize>){
    assert_eq!(queue_owner(),selected);
    poll();
    assert!(ledger(|s|s.first.workers.io.selected.is_none()));
    assert!(sim(|x|x.who==CONSOLE&&x.depth==0));
}
#[no_mangle] extern "C" fn os_thread_park_v1(q:*const c_void,end:u64)->u32{
    assert_eq!(end,u64::MAX);
    let (t,phase,id,turn)=sim(|x|{
        assert_eq!(x.depth,1);
        let t=x.who;let f=&mut x.calls[actor(t)];
        assert!(q==wait_key(actor(t))&&!f.parked);
        f.parked=true;f.woken=false;x.depth=0;x.who=CONSOLE;
        let count=&mut x.parks[f.phase as usize];*count+=1;
        (t,f.phase,x.case,*count)
    });
    trace::os_installed_mount_park_v1(sim(|x|x.now),true);
    let caller=actor(t);

    let cancel=id==44 && phase==WAIT_STOP;
    if !cancel {
        pass(Some(caller));
        if phase==RECEIPT && turn==1 && id!=39 {
            assert!(ledger(|s|s.first.workers.io.slots[0].unwrap().sleeping));
            drive();
            // A child that leaves before a SEND is observed on the next
            // console visit; no manufactured READY, retry or deadline.
            if sim(|x|x.calls[0].parked) {pass(None);}
        }
        if phase==READY && matches!(id,40|41) {
            assert!(sim(|x|x.calls[0].woken && x.calls[1].woken));
            unsafe {qa_pause();}
        }
    }
    sim(|x|{
        let f=&mut x.calls[caller];
        assert_eq!((f.parked,f.woken),(cancel,!cancel));f.parked=false;x.who=t;x.depth=1;
    });
    if cancel || (id==41 && phase==READY) || (id==36 && phase==RECEIPT && turn==2) {
        crate::PARK_CANCEL
    } else {crate::PARK_WAKE}
}
#[no_mangle] unsafe extern "C" fn mrd_storage_call_v1(p:*const wire::Call)->wire::Reply{
    let c=*p;let op=c.selector as u32;
    let input=if matches!(op,wire::WRITE|wire::SEND){
        assert!(c.c>0&&c.c<=256);
        core::slice::from_raw_parts(c.b as *const u8,c.c as usize)
    }else{&[]};
    let (r,f)=raw(MOUNT,c,input);
    if r.status==0&&matches!(op,wire::READ|wire::RECV){
        assert!(r.value>0&&r.value<=c.c);
        ptr::copy_nonoverlapping(f.data.as_ptr(),c.b as *mut u8,r.value as usize);
    }
    if op==wire::READ && c.c==160&&r.status==0 {
        sim(|x|{x.started=true;x.now=100;});
    }
    if op==wire::RECV && c.d==0 {sim(|x|x.prepoll=true);}

    if op==wire::READ && c.c==184 && r.status==0 && sim(|x|x.case==38) {
        *(c.b as *mut u8)^=1; // malformed version after a successful kernel reply
    }
    if op==wire::SEND && r.status==0 {
        assert!(matches!(qa_registry(),4|5));
        assert!(sim(|x|x.who==CONSOLE&&x.depth==0));
        qa_pause();
    }
    r
}
#[repr(C,align(16))]
struct Startup<const N:usize>{header:wire::Entry,args:[u8;N]}
const WAITING:u32=u32::MAX;
extern "C" {
    fn qa_resume()->u32;
    fn qa_pause();
    fn mrd_init_v1(entry:*const wire::Entry,bytes:u32,bindings:*const c_void)->u32;
}
#[derive(Default)]
struct Joined {
    child:Option<u32>,collected:bool,freed:bool,spawns:u32,
    polls:u32,waits:u32,stops:u32,after_sample:u32,receipt_calls:u32,
    snap:bool,replies:u64,drain_status:Option<u64>,
}
std::thread_local! {static JOIN:RefCell<Joined>=RefCell::new(Joined::default());}
fn joint<T>(f:impl FnOnce(&mut Joined)->T)->T{JOIN.with(|s|f(&mut s.borrow_mut()))}

#[no_mangle] extern "C" fn qa_worker()->u32 {
    let g=sim(|x|x.grant.unwrap());
    let startup=Startup::<22>{header:wire::Entry{tag:wire::TAG,bytes:86,tick_hz:100,
        pid:g.worker.owner.pid,handles:g.local.handles()},args:arguments(0).try_into().unwrap()};
    unsafe {mrd_storage_entry_v1(ptr::from_ref(&startup).cast(),86)}
}

#[no_mangle] extern "C" fn os_scheduler_process_collect_v1()->u64 {
    assert!(os_scheduler_installed_console_v1());
    joint(|j|{
        assert!(j.child.is_some()&&!j.collected);
        j.collected=true;
        MOUNT
    })
}
fn drive() {
    assert!(sim(|x|x.who==CONSOLE&&x.depth==0));
    assert!(joint(|j| j.child.is_none()));
    let result=unsafe{qa_resume()};
    assert!(sim(|x|x.who==CONSOLE&&x.depth==0));
    if result==WAITING {return;}
    // Only the scheduled entry's return and task handoff are synthetic:
    // supply its real exit code, then run the original detached poll and WAIT.
    joint(|j|j.child=Some(result));
    {
        let mut g=Guard::enter().unwrap();
        let r=&mut g.store().slots[1];
        assert_eq!((r.task,r.reason),(MOUNT,NO_RETURN));
        r.reason=0x101; r.value=result;
    }
    assert!(crate::os_process_poll_v1());
    assert!(joint(|j|j.collected&&j.freed));
}

// Init uses its actual installed argv and initial local table. The two
// synthetic SPAWN boundaries cannot execute or load an additional program.
#[no_mangle] unsafe extern "C" fn mrd_init_call_v1(p:*const wire::Call)->wire::Reply {
    let c=*p;
    let op=c.selector as u32;
    let m=ledger(|s|s.first.member.unwrap());
    let id=sim(|x|x.case);
    let child=m.children[0];
    assert_eq!(c.selector,wire::TAG|u64::from(op));
    if op==wire::SPAWN {
        let n=joint(|j|{j.spawns+=1;j.spawns as usize-1});
        assert!(n<=1);
        let i=5*(n+1);
        assert_eq!(c.a,m.local[i]);
        assert_eq!(c.c as usize,arguments(n).len());
        assert_eq!(core::slice::from_raw_parts(c.b as *const u8,c.c as usize),arguments(n));
        let h=ptr::read_unaligned(c.d as *const wire::Handles);
        assert_eq!([h.input,h.output,h.error,h.send,h.recv],
                   [0,0,m.local[2],m.local[i+1],m.local[i+4]]);
        if n==0 {
            assert_eq!(sim(|x|x.now),10);
            if matches!(id,39|45) {drive();}
            if id==45 {sim(|x|x.now=510);} // SEND may precede even the first parent RECV.
            return ok(child);
        }
        assert!(joint(|j|j.polls==2&&!j.collected));
        assert!(sim(|x|x.supervised));
        return err(DENIED); // intended endpoint, not an actual deviced launch
    }
    if op==wire::WAIT {
        assert_eq!(c.a,child);
        if joint(|j|j.stops==0) {
            assert_eq!(c.b,0);
            let count=joint(|j|{j.polls+=1;j.polls});
            if count==1&&matches!(id,40|41|44) {drive();}
        } else {
            joint(|j|j.waits+=1);
            assert_eq!(c.b,if matches!(id,13|28|42){0}else{sim(|x|x.now)+500});
            if joint(|j|j.child.is_none()) {drive();}
        }
    }
    if op==wire::RECV && c.a==m.local[7] {
        assert_eq!(c.d,510);
        joint(|j|j.receipt_calls+=1);
    }
    if op==wire::SEND {
        assert_eq!(c.a,m.local[8]);
        joint(|j|j.stops+=1);
    }
    let input=if matches!(op,wire::WRITE|wire::SEND) {
        assert!(c.c>0&&c.c<=256);
        core::slice::from_raw_parts(c.b as *const u8,c.c as usize)
    }else{&[]};
    let (r,f)=raw(INIT,c,input);
    if op==wire::RECV&&r.status==0 {
        assert_eq!((r.value,c.a),(8,m.local[7]));
        ptr::copy_nonoverlapping(f.data.as_ptr(),c.b as *mut u8,8);
        if id==43 {*(c.b as *mut u8)^=1;} // return-transport fault, after kernel reply
    }
    if op==wire::WAIT && joint(|j|j.stops!=0) {joint(|j|j.drain_status=Some(r.status));}
    if op==wire::WAIT && r.status==0 {
        let result=joint(|j|j.child.expect("collected"));
        assert_eq!(r.value,(1u64<<32)|u64::from(result));
    }
    r
}

#[test]
fn exchange(){
    let id=std::env::var("CASE").unwrap().parse::<u32>().unwrap();
    let vol=std::env::var("VOLS").unwrap().parse::<u32>().unwrap();
    sim(|x|{x.case=id;x.vol=vol;});
    let _=setup(vol);
    let m=ledger(|s|s.first.member.unwrap());
    let init=Startup::<290>{header:wire::Entry{tag:wire::TAG,bytes:354,tick_hz:100,
        pid:m.identity.owner.pid,handles:m.handles()},args:m.arguments()};
    let result=unsafe{mrd_init_v1(ptr::from_ref(&init).cast(),354,ptr::null())};
    // Not a boot: call the trace tail explicitly, after both processes return.
    let ready=ledger(|s|{let io=&s.first.workers.io;
        assert!(io.selected.is_none()&&io.slots.iter().all(Option::is_none));
        s.first.member.unwrap().ready
    });
    trace::os_installed_mount_failure_v1();
    joint(|j|sim(|x|{
        let r=FIRST as usize;let a=READY as usize;let b=RECEIPT as usize;
        std::println!("JOIN v={} case={} init={} child={:?} next={} polls={} waits={} drain={:?} stops={} ready={} status={}/{}/{} sample={}/{}/{} recv_park={} recv_copy={} replies={} reset={}",
            vol,id,result,j.child,j.spawns-1,j.polls,j.waits,j.drain_status,j.stops,ready,x.responses[r],x.responses[a],x.responses[b],
            x.samples[r],x.samples[a],x.samples[b],x.parks[b],x.copies[b],j.replies,x.resets);
        assert!(j.collected&&j.freed);
        assert_eq!((x.depth,x.who,x.holds,x.step),(0,CONSOLE,x.returns,NONE));
        assert_eq!((x.first_read_end,x.receipt_end,j.receipt_calls),(200,510,1));
        assert_eq!(x.parts,vol*x.samples.iter().sum::<u32>());
        assert_eq!(x.samples[BIND_PHASE as usize],1);
        assert_eq!(x.samples[r],1);
        assert_eq!(x.parks[r],1);
        assert_eq!(x.copies[r],u32::from(id!=5));
        assert_eq!((x.parks[b],x.copies[b]),match id {39=>(1,1),5|7|8|9|13|28|38=>(1,0),37=>(2,0),45=>(0,0),_=>(2,1)});
        // expected: init, worker, next-SPAWN attempt, live polls, READY
        // ledger, READ/SEND/RECV wire status, SEND/RECV samples, replies.
        let expected:[u64;11]=match id {
            0|10|39|40|46=>[8,0,1,2,1,0,0,0,1,1,7],
            5=>[9,6,0,0,0,11,999,6,0,0,0],
            7=>[9,6,0,0,0,0,999,6,0,0,1],
            8=>[9,11,0,0,0,0,11,6,0,0,1],
            9=>[9,11,0,0,0,0,11,6,1,0,1],
            13=>[13,7,0,0,0,6,999,6,0,0,0],
            28=>[13,11,0,0,0,0,6,6,1,0,1],
            36=>[12,0,0,0,1,0,0,12,1,1,3],
            37=>[9,0,0,0,0,0,0,11,1,1,3],
            38=>[9,8,0,0,0,0,999,6,0,0,1],
            41=>[10,11,0,1,1,0,12,0,1,1,5],
            42=>[13,9,0,0,1,0,0,6,1,1,3],
            43=>[9,0,0,0,1,0,0,0,1,1,7],
            44=>[10,10,0,1,1,0,0,0,1,1,7],
            45=>[9,0,0,0,0,0,0,11,1,0,3],
            _=>panic!()
        };
        assert_eq!([result as u64,j.child.unwrap() as u64,(j.spawns-1) as u64,
            j.polls as u64,ready as u64,x.responses[r],x.responses[a],x.responses[b],
            x.samples[a] as u64,x.samples[b] as u64,j.replies],expected);
        let gone=matches!(id,41|44);
        let revoked=matches!(id,13|28|42);
        assert_eq!(j.stops,u32::from(!gone));
        assert_eq!(j.waits,j.stops);
        assert_eq!(j.drain_status,if gone{None}else{Some(if revoked{6}else{0})});
        assert_eq!(x.resets,u32::from(revoked));
        if matches!(id,37|45|46){assert_eq!(x.now,510);}
        if matches!(id,37|46){assert_eq!(j.after_sample,2);}
    }));
}

#[no_mangle] extern "C" fn os_log(s:*const c_char){
    let t=unsafe{std::ffi::CStr::from_ptr(s)}.to_str().unwrap();
    joint(|j|j.snap=t=="INSTALLED QA: mount replies ");
    std::print!("{t}");
}
#[no_mangle] extern "C" fn os_log_uint(n:u64){
    joint(|j|{if j.snap{assert_eq!(j.replies,0);j.replies=n;j.snap=false;}});
    std::print!("{n}");
}
#[no_mangle] extern "C" fn os_log_char(c:c_char){std::print!("{}",c as u8 as char);}
#[no_mangle] extern "C" fn os_installed_mount_window_v1(_:bool)->u8{0}
}

