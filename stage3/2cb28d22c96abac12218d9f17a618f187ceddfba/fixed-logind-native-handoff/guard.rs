
// Test-only scheduling shim. Calls production dispatch, poll, issuance,
// actual private IPC and C/Rust VFS loan. No account or deployment.
pub(crate) use model::host;
mod model {
    use super::*;
    use crate::user_copy::{Read,Buffer,Placement};
    use core::ffi::c_char;
    const TWO:bool=cfg!(host_b);
    const CONSOLE:u64=77;
    const TASK:u64=100;
    const PARENT_END:u64=500;
    const WORKER_END:u64=510;
    static mut CURRENT:u64=CONSOLE;
    static mut DEPTH:u32=0;
    static mut RESERVED:u64=0;
    static mut NOW:u64=10;
    static mut ACTIVE:i32=-1;
    static mut SAMPLE:u32=0;
    static mut DELIVERED:u32=0;
    static mut QUEUE:[*const c_void;4]=[ptr::null();4];
    static mut WOKEN:[bool;4]=[false;4];
    static mut NEST:i32=-1;
    static mut OUT:[u8;184]=[0;184];
    static mut STOP_BYTES:[u8;7]=[0;7];
    static mut CALLS:u32=0;
    static mut READS:u32=0;
    static mut RECVS:u32=0;
    static mut SCENARIO:i32=-1;
    #[no_mangle] static os_process_tick_hz_v1:u32=100;
    extern "C" {
        fn sources(session:i32);
        fn host_mount();
        fn tamper(scenario:i32);
        fn os_native_decode_v1(call:wire::Call)->Plan;
    }
    #[no_mangle] extern "C" fn fault()->i32{unsafe{ACTIVE}}
    #[no_mangle] extern "C" fn os_ticks()->u64{unsafe{NOW}}
    #[no_mangle] extern "C" fn os_thread_current_v1()->u64{unsafe{CURRENT}}
    #[no_mangle] extern "C" fn os_scheduler_service_context_v1()->bool{unsafe{CURRENT==CONSOLE && DEPTH==0}}
    #[no_mangle] extern "C" fn os_thread_can_park_v1()->bool{unsafe{DEPTH==1}}
    #[no_mangle] extern "C" fn os_scheduler_installed_console_v1()->bool{unsafe{CURRENT==CONSOLE && DEPTH==1}}
    #[no_mangle] extern "C" fn os_preempt_disable_v1()->bool{unsafe{DEPTH+=1;true}}
    #[no_mangle] extern "C" fn os_preempt_enable_v1()->bool{unsafe{assert!(DEPTH>0);DEPTH-=1;if DEPTH==0 && ACTIVE==149 { NOW=WORKER_END;ACTIVE=49; } true}}
    #[no_mangle] unsafe extern "C" fn os_panic(msg:*const c_char)->! {
        panic!("kernel panic: {:?}",core::ffi::CStr::from_ptr(msg))
    }
    fn correct(task:u64,space:Space)->bool {
        if !(TASK..TASK+4).contains(&task) {return false;}
        let i=(task-TASK) as usize;
        space.token==task+100 && sealed(i,space.token).owner==space.owner
    }
    fn kind(task:u64)->u32{[4,6,3,5][(task-TASK) as usize]}
    #[no_mangle] unsafe extern "C" fn os_scheduler_installed_reserved_v1(t:u64,s:Space,r:u32)->bool {
        t==RESERVED && correct(t,s) && kind(t)==r && os_scheduler_installed_console_v1()
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_native_current_v1(t:u64,s:Space)->bool {
        CURRENT==t && correct(t,s) && DEPTH==1 && ACTIVE!=9
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_process_live_v1(t:u64)->bool {
        (TASK..TASK+4).contains(&t) && t!=RESERVED && DEPTH==1 && !(ACTIVE==30 && t==TASK+1)
    }
    #[no_mangle] unsafe extern "C" fn os_user_space_installed_live_v1(s:Space,t:u64,r:u32)->bool {
        correct(t,s) && kind(t)==r && t!=RESERVED && DEPTH==1 && !(ACTIVE==28 && t==TASK+3)
    }
    #[no_mangle] unsafe extern "C" fn os_user_space_native_current_v1(s:Space,t:u64)->Placement {
        assert!(t==CURRENT && correct(t,s) && DEPTH==1);
        Placement { entry:4096,top:16*4096,pages:4,reserved:0 }
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_installed_parked_v1(t:u64,s:Space,q:*const c_void)->bool {
        correct(t,s) && os_scheduler_installed_console_v1() && !q.is_null() &&
        QUEUE[(t-TASK) as usize]==q && !WOKEN[(t-TASK) as usize] && !(ACTIVE==27 && t==TASK+3)
    }
    #[no_mangle] unsafe extern "C" fn os_user_space_installed_output_v1(
        s:Space,t:u64,r:u32,q:*const c_void,addr:u64,cap:u32,n:u32,p:*const u8,
    )->bool {
        assert!(addr==0x3ff8 && n<=cap && cap<=184 && (n==0)==p.is_null());
        assert!(os_scheduler_installed_parked_v1(t,s,q) && os_user_space_installed_live_v1(s,t,r));
        if r==5 && cap==184 {
            if ACTIVE==10 || (ACTIVE==11 && n>0) {return false;}
            if n>0 {
                assert!(n==184 && DELIVERED==0);
                ptr::copy_nonoverlapping(p,ptr::addr_of_mut!(OUT).cast(),184);
                DELIVERED+=1;
            }
        }
        if r==5 && cap==64 && n!=0 {
            assert!(n==7);
            ptr::copy_nonoverlapping(p,ptr::addr_of_mut!(STOP_BYTES).cast(),7);
        }
        if r==4 && n!=0 {assert_eq!(core::slice::from_raw_parts(p,n as usize),b"ready-v1");}
        true
    }
    #[no_mangle] unsafe extern "C" fn os_user_copy_from_v1(s:Space,addr:u64,len:usize)->Read {
        assert!(correct(CURRENT,s) && addr==0x3ff8 && len==8 && DEPTH==1);
        let mut data=[0;256];data[..8].copy_from_slice(b"ready-v1");
        Read {status:0,bytes:8,buffer:Buffer{data}}
    }
    #[no_mangle] unsafe extern "C" fn os_thread_wake_v1(t:u64,q:*const c_void,cancel:bool)->bool {
        let i=(t-TASK) as usize;
        assert!(os_scheduler_installed_console_v1() && !cancel && QUEUE[i]==q && !WOKEN[i]);
        WOKEN[i]=true;
        true
    }
    #[no_mangle] unsafe extern "C" fn os_thread_park_v1(q:*const c_void,end:u64)->u32 {
        let task=CURRENT;
        let i=(task-TASK) as usize;
        assert!(q==wait_key(i) && QUEUE[i].is_null() && DEPTH==1 && end==u64::MAX);
        QUEUE[i]=q; WOKEN[i]=false; CURRENT=CONSOLE;DEPTH=0;
        poll();
        if i==3 && !WOKEN[i] && SCENARIO==12 {
            // The original finite STOP receiver is resumed by an actual
            // clock expiry in revisit(). No synthetic AGAIN returned to the program.
            NOW+=1; poll();
        }
        if i==0 && NEST>=0 && !WOKEN[i] {
            let id=NEST; NEST=-1;
            exercise(id);
        }
        assert!(DEPTH==0 && CURRENT==CONSOLE && (WOKEN[i] || i==0));
        let rc=if WOKEN[i]{crate::PARK_WAKE}else{crate::PARK_CANCEL};
        CURRENT=task;DEPTH=1;QUEUE[i]=ptr::null();WOKEN[i]=false;
        rc
    }
    unsafe fn stop(){
        let mut g=Guard::enter().unwrap();
        let w=&mut g.store().first.workers;
        w.io.login_signal(true).unwrap().send(7,*b"stop-v1\0").unwrap();
    }
    unsafe fn change_wait(id:i32,restore:bool){
        let mut g=Guard::enter().unwrap();
        let v=g.store().first.workers.io.slots[0].as_mut().unwrap();
        if id==40 || id==42 {
            v.offer.serial^=0x100;
        }else{
            v.deadline=PARENT_END+u64::from(!restore);
            v.offer.deadline=v.deadline;
        }
    }
    #[no_mangle] unsafe extern "C" fn acquired(){
        if ACTIVE==38 {NOW=WORKER_END;}
        if ACTIVE==49 {ACTIVE=149;}
    }
    #[no_mangle] unsafe extern "C" fn release_hook(){
        match ACTIVE {
            25=>stop(),
            39=>NOW=WORKER_END,
            40|41=>change_wait(ACTIVE,false),
            45=>NOW=PARENT_END-1,
            47=>{let mut g=Guard::enter().unwrap();g.store().first.workers.jobs[2].as_mut().unwrap().worker.generation+=1;},
            27|28=>(),
            29=>{let mut g=Guard::enter().unwrap(); g.store().first.member.as_mut().unwrap().objects[0]+=1;},
            35=>ACTIVE=8,
            37=>{let mut g=Guard::enter().unwrap();g.store().first.workers.jobs[2].as_mut().unwrap().local.error+=1;},
            _=>()
        }
    }
    #[no_mangle] unsafe extern "C" fn sampled_volume(){
        assert!(os_scheduler_service_context_v1());
        SAMPLE+=1;
        match ACTIVE {
            23=>NOW=WORKER_END,
            44=>if SAMPLE==1 {stop();},
            24=>NOW=PARENT_END,
            127=>ACTIVE=27,128=>ACTIVE=28,
            _=>()
        }
    }
    unsafe fn create(i:usize) {
        let mut g=Guard::enter().unwrap(); assert!(g.supervisor);
        let s=g.store();
        let peer=crate::os_ipc_register_v1(); assert_eq!(peer.status,0);
        let owner=Owner {pid:1+i as u64, task:TASK+i as u64, space:TASK+100+i as u64, principal:peer.token};
        RESERVED=owner.task;
        if i==0 {
            let src=s.first.source.unwrap();
            let epoch=Epoch{view:1,inventory:2};
            assert!(src.reserve.unwrap()(owner,epoch));
            s.first.member=Some(src.inspect(owner,epoch).unwrap());
            s.first.returned=true;
        } else {
            let n=i-1;
            let src=s.first.workers.source.unwrap();
            let m=s.first.member.as_mut().unwrap();
            assert!(src.reserve.unwrap()(m.identity,owner,role(n)));
            let grant=src.current.unwrap()(role(n));
            assert!(grant.valid(m,n,owner,&s.first.workers));
            s.first.workers.io.reserve(n,&grant).unwrap();
            src.commit.unwrap()(owner);
            if n==2 {assert!(authority::committed_login(&grant));}
            s.first.workers.jobs[n]=Some(grant);
            m.children[n]=owner.pid;
        }
        s.slots[i]=Record{pid:owner.pid,parent:if i==0{0}else{1},task:owner.task,principal:owner.principal,
            space:owner.space,reason:NO_RETURN,initial:i==0,worker:if i==0{0}else{role(i-1)},native_bytes:128,..EMPTY};
        s.issued=owner.pid;
        RESERVED=0;
    }
    fn job(n:usize)->Grant{Guard::enter().unwrap().store().first.workers.jobs[n].unwrap()}
    unsafe fn op(task:u64,n:usize,code:u32,h:u64,len:u64,deadline:u64)->wire::Reply {
        let saved=CURRENT;CURRENT=task;
        let mut g=Guard::enter().unwrap();
        let call=wire::Call::new(code,h,if code==wire::INFO{0}else{0x3ff8},len,deadline);
        let plan=os_native_decode_v1(call);assert_eq!(plan.status,0);
        let reply=if task==TASK {
            parent_io(&mut g,n,&plan,&[0;256])
        }else if !super::super::active(&mut g){err(DENIED)}
        else{dispatch(&mut g,call,plan)};
        assert!(os_native_reply_valid_v1(call,reply));
        drop(g);CURRENT=saved;reply
    }
    unsafe fn receive(n:usize)->wire::Reply {
        op(TASK,n,wire::RECV,job(n).ready_recv,64,PARENT_END)
    }
    unsafe fn ready(n:usize)->wire::Reply {
        op(TASK+1+n as u64,n,wire::SEND,job(n).local.send,8,0)
    }
    unsafe fn review() {
        let buf=OUT;
        assert!(DELIVERED==1 && buf[..8]==[1,0,184,0,5,0,if TWO{2}else{1},0]);
        let at=|i:usize|u64::from_le_bytes(buf[i..i+8].try_into().unwrap());
        assert_eq!(at(8),100);assert_eq!(at(16),job(2).worker.generation);
        assert!(at(24)>at(40).max(at(48)) && at(24)<at(16) && ![0x530123,0x530124].contains(&at(24)));
        if ACTIVE==48 {assert_eq!(at(24),if TWO{42}else{41});}
        assert_eq!((at(32),at(40),at(48)),(1,3,if TWO{4}else{0}));
        assert_eq!(&buf[56..120],&buf[120..]);
        for (i,b) in buf[56..120].iter().enumerate(){assert_eq!(*b,if TWO||i<32{12+i as u8/16}else{0});}
    }
    // Only translate the hosted SysV boundary, addresses and basic clock.
    // READ, INFO and RECV use production child IO + the actual IPC pair.
    // The synthetic kernel's stderr sink accepts fixed diagnostics only.
    #[no_mangle]
    unsafe extern "C" fn mrd_logind_call_v1(r:&wire::Call)->wire::Reply {
        CALLS+=1;
        assert!(CALLS<=15 && DEPTH==0 && CURRENT==CONSOLE);
        let code=r.selector as u32;
        assert!(r.selector==wire::TAG|u64::from(code));
        let grant=job(2);
        let handles=grant.local;
        match code {
            wire::INFO => {
                assert!(CALLS==1);
                op(TASK+3,2,code,0,0,0)
            }
            wire::PID => ok(grant.worker.owner.pid),
            wire::TICKS => ok(NOW),
            wire::RECV => {
                RECVS+=1;
                assert!(r.a==handles.recv && r.c==64 && r.b!=0);
                assert!(r.d==0 || (SCENARIO==12 && r.d==11));
                let v=op(TASK+3,2,code,r.a,r.c,r.d);
                if v.status==0 {
                    assert!(v.value==7 && STOP_BYTES==*b"stop-v1");
                    ptr::copy_nonoverlapping(ptr::addr_of!(STOP_BYTES).cast::<u8>(),r.b as *mut u8,7);
                }
                v
            }
            wire::READ => {
                READS+=1;
                ACTIVE=SCENARIO;
                assert!(r.a==handles.input && r.b!=0 && r.c==184 && r.d==WORKER_END);
                // The outer init wait is temporarily absent in case 12 to
                // model a child turn before the parent reaches its wait.
                let before=if SCENARIO==12 && READS==1 {
                    Guard::enter().unwrap().store().first.workers.io.slots[0].take()
                } else {None};
                let v=op(TASK+3,2,code,r.a,r.c,r.d);
                if SCENARIO==40 || SCENARIO==41 {change_wait(SCENARIO,true);}
                if let Some(wait)=before {
                    assert!(v.status==10 && v.value==0 && DELIVERED==0);
                    Guard::enter().unwrap().store().first.workers.io.slots[0]=Some(wait);
                }
                if v.status==0 {
                    assert!(v.value==184 && DELIVERED==1);
                    review();
                    ptr::copy_nonoverlapping(ptr::addr_of!(OUT).cast::<u8>(),r.b as *mut u8,184);
                    if SCENARIO==36 {stop();}
                    if SCENARIO==34 {NOW=WORKER_END;}
                    if SCENARIO==70 {return err(wire::IO);}
                }
                v
            }
            wire::WRITE => {
                assert!(r.a==handles.error && r.d==0 && r.c<=256 && r.b!=0);
                let diag=core::slice::from_raw_parts(r.b as *const u8,r.c as usize);
                assert!(diag.starts_with(b"logind: ") && diag.ends_with(b"\n"));
                ok(r.c)
            }
            _=>panic!("unexpected operation, including any role-5 SEND"),
        }
    }
    unsafe fn exercise(id:i32) {
        #[repr(C,align(16))]
        struct Start { entry:wire::Entry, argv:[u8;22] }
        extern "C" {fn mrd_logind_v1(entry:*const wire::Entry,n:u32,reserved:usize)->u32;}
        SCENARIO=id;
        let g=job(2);
        let record=Start {entry:wire::Entry {tag:wire::TAG,bytes:86,tick_hz:100,pid:g.worker.owner.pid,
                         handles:g.local.handles()},argv:super::super::arguments(2).try_into().unwrap()};
        SAMPLE=0;
        if id==26 {stop();}
        tamper(id);
        let rc=mrd_logind_v1(&record.entry,86,0);
        std::println!("case={id} exit={rc} read={} recv={} samples={} copied={} role5-send=0",
            {READS},{RECVS},{SAMPLE},{DELIVERED});
        assert_eq!(rc,match id {26|36=>10,23|24|34|39=>6,_=>5});
        let got=matches!(id,0|12|34|36|45|48|70);
        assert_eq!({DELIVERED},u32::from(got));
        assert_eq!({READS},match id {1|26=>0,12=>2,_=>1});
        if got {
            assert_eq!({SAMPLE},if TWO{2}else{1});
            assert_eq!({RECVS},match id{12=>3,70=>1,_=>2});
            assert_eq!(op(TASK+3,2,wire::INFO,0,0,0).value & (1<<wire::READ),0);
        }
    }
    pub(crate) fn host(){unsafe{
        let id:i32=std::env::args().nth(1).unwrap().parse().unwrap();
        ACTIVE=if id==48 {48}else{-1};sources(i32::from(id!=1));host_mount();create(0);
        for n in 0..2 {
            create(n+1);
            let task=TASK+1+n as u64;
            for len in [160,if n==0{184}else{120}] {
                let got=op(task,n,wire::READ,job(n).reader,len,100);
                assert_eq!((got.status,got.value),(0,len));
            }
            assert_eq!(ready(n).status,0);assert_eq!(receive(n).status,0);
        }
        create(3);
        let info=op(TASK+3,2,wire::INFO,0,0,0);
        assert_eq!((info.value&(1<<wire::READ))!=0,id!=1);
        NEST=id;
        let received=receive(2);
        assert!(NEST==-1 && DEPTH==0 && CURRENT==CONSOLE);
        let mut g=Guard::enter().unwrap();let s=g.store();
        let yes=false;
        assert_eq!(received.status==0,yes);
        assert_eq!(s.first.member.unwrap().ready,if yes{7}else{3});
        assert!(ready_login(s).is_none());
    }}
}
