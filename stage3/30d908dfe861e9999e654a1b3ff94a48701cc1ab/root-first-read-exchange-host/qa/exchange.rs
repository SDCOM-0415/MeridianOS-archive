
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
#[no_mangle] extern "C" fn os_user_space_native_release_v1(_:Space,_:*const c_void)->bool{panic!("unexpected release")}
#[no_mangle] extern "C" fn os_user_space_init_receive_v1(_:Space,_:u64,_:*const Request,_:Perform)->crate::process_init::values::Answer{
    panic!("not using shell or supervisor channels")
}
#[no_mangle] extern "C" fn os_thread_current_v1()->u64{sim(|x|x.who)}
#[no_mangle] extern "C" fn os_preempt_disable_v1()->bool{sim(|x|{x.depth+=1;true})}
#[no_mangle] extern "C" fn os_preempt_enable_v1()->bool{sim(|x|{assert!(x.depth>0);x.depth-=1;true})}
#[no_mangle] extern "C" fn os_thread_can_park_v1()->bool{sim(|x|x.depth==1)}
#[no_mangle] extern "C" fn os_scheduler_service_context_v1()->bool{sim(|x|x.who==CONSOLE&&x.depth==0)}
#[no_mangle] extern "C" fn os_scheduler_installed_console_v1()->bool{sim(|x|x.who==CONSOLE&&x.depth==1)}
#[no_mangle] extern "C" fn os_scheduler_process_live_v1(t:u64)->bool{matches!(t,INIT|MOUNT)&&sim(|x|!x.reserving)}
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
            assert!(x.case==23 && x.calls[0].parked && x.now==500 && x.step==NONE);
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
            if (x.case==13&&f.phase==FIRST)||(x.case==28&&f.phase==READY){return 1;}
        }
        0
    })
}

#[no_mangle] extern "C" fn os_thread_wake_v1(t:u64,q:*const c_void,cancel:bool)->bool{
    sim(|x|{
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
        _=>panic!("unsupported service call")
    }
}
fn raw(t:u64,mut c:wire::Call,input:&[u8])->(wire::Reply,Frame){
    let op=c.selector as u32;
    let phase=match (t,op,c.c,c.d){
        (MOUNT,wire::READ,160,_)=>BIND_PHASE,(MOUNT,wire::READ,184,200)=>FIRST,
        (MOUNT,wire::SEND,8,0)=>READY,(INIT,wire::RECV,64,_)=>RECEIPT,
        (INIT,wire::SEND,7,0)=>SEND_STOP,(MOUNT,wire::RECV,64,0)=>EMPTY_POLL,
        (MOUNT,wire::RECV,64,_)=>WAIT_STOP,
        (MOUNT,wire::INFO|wire::PID|wire::TICKS|wire::WRITE,_,_)=>OTHER,
        _=>panic!("wrong call shape")
    };
    let j=actor(t);
    if c.c!=0 {
        assert_eq!(c.a,handle(t,op));assert!(c.c<=256);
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
fn issue(t:u64,op:u32,len:u64,end:u64)->wire::Reply {
    let text=match (t,op){(INIT,wire::SEND)=>b"stop-v1".as_slice(),(MOUNT,wire::SEND)=>b"ready-v1",_=>b""};
    raw(t,wire::Call::new(op,handle(t,op),address(t),len,end),text).0
}
fn expect(r:wire::Reply,status:u32,value:u64){assert_eq!((r.status,r.value),(status as u64,value));}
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
    let caller=actor(t);
    let cancel=matches!((id,phase),(1,FIRST)|(27,RECEIPT))||
        (matches!(id,17|27)&&matches!(phase,WAIT_STOP|EMPTY_POLL)&&sim(|x|x.ready_sent));
    if !cancel{
        match (id,phase,turn){
            (20..=22,RECEIPT,1)=>{
                pass(Some(0));
                assert!(ledger(|s|s.first.workers.io.slots[0].unwrap().sleeping));
                expect(issue(MOUNT,wire::READ,160,200),0,160);
                expect(issue(MOUNT,wire::READ,184,200),0,184);
                assert_eq!(ledger(|s|s.first.member.unwrap().ready),0);
                if id==21 {sim(|x|x.now=180);}
                let send=issue(MOUNT,wire::SEND,8,0);
                if id==22 {expect(send,wire::TIMEOUT,0);}else{expect(send,0,8);}
                assert_eq!(ledger(|s|s.first.member.unwrap().ready),0);
            }
            (23,RECEIPT,1)=>{
                // Earlier init ticket outstanding; the READ parks before the
                // first console pass. No GET or clone of the request slot.
                expect(issue(MOUNT,wire::READ,184,200),wire::TIMEOUT,0);
                sim(|x|x.now=500);pass(None);
            }
            (23,FIRST,1)=>{
                pass(Some(0));assert!(ledger(|s|s.first.workers.io.slots[0].unwrap().sleeping));
                sim(|x|x.now=200);pass(Some(1));
            }
            (24,FIRST,1)=>{expect(issue(INIT,wire::RECV,64,0),wire::AGAIN,0);}
            (24,RECEIPT,1)=>{pass(Some(1));pass(Some(0));}
            _=>pass(Some(caller))
        }
    }
    sim(|x|{
        let f=&mut x.calls[caller];
        assert_eq!((f.parked,f.woken),(cancel,!cancel));f.parked=false;x.who=t;x.depth=1;
    });
    if cancel {crate::PARK_CANCEL}else{crate::PARK_WAKE}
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
    if op==wire::SEND && r.status==0{
        assert_eq!(qa_registry(),4);
        assert_eq!(ledger(|s|s.first.member.unwrap().ready),0);
        let received=issue(INIT,wire::RECV,64,500);
        match sim(|x|x.case){
            17=>expect(received,wire::TIMEOUT,0),
            27=>expect(received,wire::CANCELLED,0),
            _=>{
                expect(received,0,8);assert_eq!(qa_registry(),5);
                expect(issue(INIT,wire::SEND,7,0),0,7);
            }
        }
    }
    r
}
fn direct(id:u32){
    if id>=23 {expect(issue(MOUNT,wire::READ,160,110),0,160);}
    sim(|x|x.now=100);
    if id==24 {
        expect(issue(MOUNT,wire::READ,184,200),0,184);
        expect(issue(MOUNT,wire::SEND,8,0),0,8);
        expect(issue(INIT,wire::RECV,64,500),0,8);
    } else {
        let r=issue(INIT,wire::RECV,64,if id==21{180}else{500});
        if id==20 {expect(r,0,8);} else {expect(r,wire::TIMEOUT,0);}
    }
}
#[repr(C,align(16))]
struct Startup{header:wire::Entry,args:[u8;22]}
#[test]
fn exchange(){
    let id=std::env::var("CASE").unwrap().parse::<u32>().unwrap();
    let vol=std::env::var("VOLS").unwrap().parse::<u32>().unwrap();
    sim(|x|{x.case=id;x.vol=vol;});
    let g=setup(vol);
    let result=if (20..=24).contains(&id){direct(id);999}else{
        let startup=Startup{header:wire::Entry{tag:wire::TAG,bytes:86,tick_hz:100,
            pid:g.worker.owner.pid,handles:g.local.handles()},
            args:arguments(0).try_into().unwrap()};
        unsafe{mrd_storage_entry_v1(ptr::from_ref(&startup).cast(),86)}
    };
    let registry=unsafe{qa_registry()};
    let ready=ledger(|s|{let io=&s.first.workers.io;
        assert!(io.selected.is_none()&&io.slots.iter().all(Option::is_none));
        s.first.member.unwrap().ready
    });
    sim(|x|{
        let r=FIRST as usize;let a=READY as usize;let b=RECEIPT as usize;
        std::println!("EXCHANGE v={} case={} exit={} reg={} ready={} status={}/{}/{} read=park:{} pass:{} clocks:{} sample:{} dest:{} copy:{} ready_sample:{} init_park:{} init_sample:{} reset:{}",
            vol,id,result,registry,ready,x.responses[r],x.responses[a],x.responses[b],
            x.parks[r],x.visits[r],x.clocks[r],x.samples[r],x.dest[r],x.copies[r],x.samples[a],x.parks[b],x.samples[b],x.resets);
        assert_eq!((x.depth,x.who,x.holds,x.step),(0,CONSOLE,x.returns,NONE));
        assert_eq!(ready,u32::from(x.supervised));
        assert_eq!(x.parts,vol*(x.samples.iter().sum::<u32>()-u32::from(id==14)));
        check(x,result,registry,ready);
    });
}
fn check(x:&Sim,result:u32,registry:u64,ready:u32){
    // exit, registry, READ/SEND/parent RECV status, READ clocks/visits,
    // sampled READ/READY/receipt, output probes, copies, parent parks.
    // 999 means no C execution / operation not attempted, not a wire status.
    let id=x.case;
    let expected:[u64;13]=match id{
        0|10|19=>[  0,5,  0,  0,  0,6,1,1,1,1,3,1,1],
        1      =>[ 10,2, 12,999,999,1,0,0,0,0,0,0,0],
        2      =>[  6,2, 11,999,999,1,0,0,0,0,0,0,0],
        3      =>[  6,2, 11,999,999,2,1,0,0,0,0,0,0],
        4      =>[  6,2, 11,999,999,3,1,0,0,0,2,0,0],
        5      =>[  6,2, 11,999,999,5,1,1,0,0,1,0,0],
        6      =>[  6,2, 11,999,999,6,1,1,0,0,3,0,0],
        7|26   =>[  6,3,  0,999,999,6,1,1,0,0,3,1,0],
        8      =>[ 11,3,  0, 11,999,6,1,1,0,0,3,1,0],
        9      =>[ 11,3,  0, 11,999,6,1,1,1,0,3,1,0],
        11     =>[  7,1,  6,999,999,4,1,1,0,0,1,0,0],
        12     =>[  7,2,  6,999,999,1,1,0,0,0,0,0,0],
        13     =>[  7,0,  6,999,999,6,1,1,0,0,3,1,0],
        14     =>[  7,0,  6,999,999,4,1,1,0,0,2,0,0],
        15     =>[  7,2,  4,999,999,2,1,0,0,0,1,0,0],
        16     =>[  7,2,  4,999,999,5,1,1,0,0,2,0,0],
        17     =>[ 10,4,  0,  0, 11,6,1,1,1,1,3,1,1],
        18     =>[ 11,1,  0,  6,999,6,1,1,1,0,3,1,0],
        20|24  =>[999,5,  0,  0,  0,6,1,1,1,1,3,1,2],
        21     =>[999,4,  0,  0, 11,6,1,1,1,0,3,1,1],
        22     =>[999,3,  0, 11, 11,6,1,1,1,0,3,1,2],
        23     =>[999,2, 11,999, 11,2,1,0,0,0,0,0,1],
        25     =>[  6,1,999,999,999,0,0,0,0,0,0,0,0],
        27     =>[ 10,4,  0,  0, 12,6,1,1,1,0,3,1,1],
        28     =>[ 11,0,  0,  6,999,6,1,1,1,0,3,1,0],
        _=>panic!("unknown case")
    };
    let r=FIRST as usize;let a=READY as usize;let b=RECEIPT as usize;
    let got=[result as u64,registry,x.responses[r],x.responses[a],x.responses[b],
        x.clocks[r] as u64,x.visits[r] as u64,x.samples[r] as u64,x.samples[a] as u64,x.samples[b] as u64,
        x.dest[r] as u64,x.copies[r] as u64,x.parks[b] as u64];
    assert_eq!(got,expected);
    assert_eq!(x.resets,u32::from(matches!(id,13|14|28)));
    assert_eq!(x.samples[BIND_PHASE as usize],1);
    assert_eq!(x.copies[BIND_PHASE as usize],u32::from(id!=25));
    assert_eq!(x.parks[r],u32::from(!matches!(id,2|25)));
    assert_eq!(x.wakes[r],u32::from(!matches!(id,1|2|25)));
    assert_eq!(x.first_read_end,if id==25{0}else{200});
    assert_eq!(ready,u32::from(registry==5));
    assert_eq!(x.copies[b],ready);
    assert_eq!(x.ready_sent,matches!(registry,4|5));
    if !(20..=24).contains(&id) {assert_eq!(x.started && x.prepoll,id!=25);}
    if id==23 {
        assert_eq!(x.visits[b],1);
        assert_eq!(x.responses[b],wire::TIMEOUT as u64);
        // Bound init has passed its destination/authorization checks.
        assert!(x.dest[b]>=3);
        assert!(x.copies[b]==0 && x.samples[b]==0);
        assert_eq!(x.serial,3);
    }
    if matches!(id,20|22) {assert_eq!(x.receipt_end,500);assert_eq!(x.wakes[b],2);}
    if matches!(id,8|9|22) {assert_eq!(x.clocks[a],if id==8 {1}else{3});}
    if matches!(id,10|19){assert_eq!(x.now,if id==10{200}else{199});}
}
}
