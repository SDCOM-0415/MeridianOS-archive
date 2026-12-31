
// Linux-host scheduling boundary only. Actual native.o, process registry,
// child and supervisor FIFO, mounted VFS loans and login controller.
pub(crate) use model::host;
mod model {
    use super::*;
    use crate::user_copy::{Read,Buffer,Placement};
    use core::ffi::c_char;
    const CONSOLE:u64=77;
    const TASK:u64=100;
    const PARENT_END:u64=500;
    const WORKER_END:u64=510;
    static mut CURRENT:u64=CONSOLE;
    static mut DEPTH:u32=0;
    static mut RESERVED:u64=0;
    static mut NOW:u64=10;
    static mut QUEUE:[*const c_void;4]=[ptr::null();4];
    static mut WOKEN:[bool;4]=[false;4];
    static mut NEST:bool=false;
    static mut OUT:[u8;184]=[0;184];
    static mut EVENT:[u8;8]=[0;8];
    static mut STOP_BYTES:[u8;7]=[0;7];
    static mut CALLS:u32=0;
    static mut READS:u32=0;
    static mut STEP:u32=0;
    static mut CLOSES:u32=0;
    static mut AUTH_END:u64=0;
    static mut SUPERVISED:bool=false;
    static mut WAITING:u32=0;
    static mut STOP:bool=false;
    static mut MODE:i32=-1;
    static mut CODE:u32=99;
    static mut COMMAND:[u8;8]=*b"ready-v1";
    static mut V_STATE:u32=0;
    static mut V_QUEUE:*const c_void=ptr::null();
    static mut V_WAKE:bool=false;
    static mut SHELL:Option<Space>=None;
    static mut PUBLISHED:u64=0;
    static mut EXITED:bool=false;
    static mut CHECKS:u32=0;
    #[no_mangle] static os_process_tick_hz_v1:u32=100;
    extern "C" {
        fn device();
        fn count_prompts()->u32;
        fn console_mode()->u32;
        fn verify_io(mode:i32);
        fn os_process_boot_authority_v1()->bool;
        fn os_process_boot_supervise_v1()->u32;
        fn os_process_boot_stop_v1()->bool;
        fn os_process_login_observe_v1(id:u64)->bool;
        fn os_console_poll_protected_v1()->bool;
        fn host_mount();
        fn os_native_decode_v1(call:wire::Call)->Plan;
        fn os_installed_verifier_poll_v1(ready:bool)->bool;
        fn os_installed_verifier_entry_v1();
        fn boot_child();
        fn resume_child();
        fn yield_child();
    }
    #[no_mangle] extern "C" fn supervisor_fired()->bool{unsafe{SUPERVISED && !STOP}}
    #[no_mangle] extern "C" fn host_depth()->u32{unsafe{DEPTH}}
    #[no_mangle] extern "C" fn os_ticks()->u64{unsafe{NOW}}
    #[no_mangle] extern "C" fn os_thread_current_v1()->u64{unsafe{CURRENT}}
    #[no_mangle] extern "C" fn os_scheduler_service_context_v1()->bool{unsafe{CURRENT==CONSOLE && DEPTH==0}}
    #[no_mangle] extern "C" fn os_thread_can_park_v1()->bool{unsafe{DEPTH==1}}
    #[no_mangle] extern "C" fn os_scheduler_installed_console_v1()->bool{unsafe{CURRENT==CONSOLE && DEPTH==1}}
    #[no_mangle] extern "C" fn os_preempt_disable_v1()->bool{unsafe{DEPTH+=1;true}}
    #[no_mangle] extern "C" fn os_preempt_enable_v1()->bool{unsafe{assert!(DEPTH>0);DEPTH-=1;true}}
    #[no_mangle] unsafe extern "C" fn os_panic(msg:*const c_char)->! {
        panic!("kernel panic: {:?}",core::ffi::CStr::from_ptr(msg))
    }
    #[no_mangle] unsafe extern "C" fn sampled_volume(){assert!(os_scheduler_service_context_v1());}
    fn correct(task:u64,space:Space)->bool {
        if !(TASK..TASK+4).contains(&task) {return false;}
        let i=(task-TASK) as usize;
        space.token==task+100 && sealed(i,space.token).owner==space.owner
    }
    fn kind(task:u64)->u32{[4,6,3,5][(task-TASK) as usize]}
    #[no_mangle] unsafe extern "C" fn os_scheduler_installed_reserved_v1(t:u64,s:Space,r:u32)->bool {
        if r==1{return t==500 && PUBLISHED==0 && SHELL.is_some_and(|b|s.owner==b.owner&&s.token==b.token) && os_scheduler_installed_console_v1();}
        t==RESERVED && correct(t,s) && kind(t)==r && os_scheduler_installed_console_v1()
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_native_current_v1(t:u64,s:Space)->bool {
        CURRENT==t && correct(t,s) && DEPTH==1
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_process_live_v1(t:u64)->bool {
        ((TASK..TASK+4).contains(&t) && t!=RESERVED || t==500 && PUBLISHED!=0 && !EXITED) && DEPTH==1
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_installed_reserve_v1(s:Space,r:u32)->u64 {
        assert!(r==1 && SUPERVISED && DEPTH==1 && CURRENT==CONSOLE && PUBLISHED==0);
        SHELL=Some(s);500
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_shell_reserved_v1(t:u64,k:u64)->bool{
        t==500 && PUBLISHED==0 && DEPTH==1 && SHELL.is_some_and(|s|s.token==k)
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_shell_tick_v1(t:u64,k:u64)->u64{
        if t==500 && PUBLISHED!=0 && DEPTH==1 && SHELL.is_some_and(|s|s.token==k) {PUBLISHED}else{u64::MAX}
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_init_finish_v1(t:u64,s:Space,commit:bool){
        assert!(os_scheduler_installed_reserved_v1(t,s,1)&&commit);
        PUBLISHED=NOW;
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_process_collect_v1()->u64{
        if EXITED && PUBLISHED!=0 { PUBLISHED=0;500 }else{0}
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_native_detached_v1(t:u64)->bool{
        t==500 && EXITED && PUBLISHED==0
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_verifier_start_v1()->u64{
        assert!(os_scheduler_installed_console_v1() && SUPERVISED && V_STATE==0 && !STOP);
        AUTH_END=NOW+3000;V_STATE=1;400
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_verifier_current_v1()->u64{
        if CURRENT==400 && DEPTH==0 && V_STATE==3 {400}else{0}
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_verifier_collect_v1(t:u64)->bool{
        assert!(os_scheduler_installed_console_v1() && t==400);
        if V_STATE==4 {V_STATE=0;true}else{false}
    }
    #[no_mangle] unsafe extern "C" fn __wrap_os_user_space_installed_live_v1(s:Space,t:u64,r:u32)->bool {
        correct(t,s) && kind(t)==r && t!=RESERVED && DEPTH==1
    }
    #[no_mangle] unsafe extern "C" fn __wrap_os_user_space_native_current_v1(s:Space,t:u64)->Placement {
        assert!(t==CURRENT && correct(t,s) && DEPTH==1);
        Placement { entry:4096,top:16*4096,pages:4,reserved:0 }
    }
    #[no_mangle] unsafe extern "C" fn os_scheduler_installed_parked_v1(t:u64,s:Space,q:*const c_void)->bool {
        correct(t,s) && os_scheduler_installed_console_v1() && !q.is_null() &&
        QUEUE[(t-TASK) as usize]==q && !WOKEN[(t-TASK) as usize]
    }
    #[no_mangle] unsafe extern "C" fn __wrap_os_user_space_init_receive_v1(
        s:Space,addr:u64,r:*const Request,take:Perform)->crate::process_init::values::Answer {
        assert!(addr==0x3ff8 && CURRENT==TASK && correct(TASK,s) && DEPTH==1);
        take(r)
    }
    #[no_mangle] unsafe extern "C" fn __wrap_os_user_space_installed_output_v1(
        s:Space,t:u64,r:u32,q:*const c_void,addr:u64,cap:u32,n:u32,p:*const u8,
    )->bool {
        assert!(addr==0x3ff8 && n<=cap && cap<=184 && (n==0)==p.is_null());
        assert!(os_scheduler_installed_parked_v1(t,s,q) && __wrap_os_user_space_installed_live_v1(s,t,r));
        if r==5 && n!=0 {
            match cap {
                184=>{assert!(n==184);ptr::copy_nonoverlapping(p,ptr::addr_of_mut!(OUT).cast(),184);},
                64=>{assert!(n==7);ptr::copy_nonoverlapping(p,ptr::addr_of_mut!(STOP_BYTES).cast(),7);},
                8=>{assert!(n==8 && SUPERVISED);ptr::copy_nonoverlapping(p,ptr::addr_of_mut!(EVENT).cast(),8);},
                _=>panic!(),
            }
        }
        if r==4 && n!=0 {assert_eq!(core::slice::from_raw_parts(p,n as usize),b"ready-v1");}
        true
    }
    #[no_mangle] unsafe extern "C" fn __wrap_os_user_copy_from_v1(s:Space,addr:u64,len:usize)->Read {
        assert!(correct(CURRENT,s) && addr==0x3ff8 && matches!(len,7|8) && DEPTH==1);
        let cmd=COMMAND;let mut data=[0;256];data[..len].copy_from_slice(&cmd[..len]);
        Read {status:0,bytes:len as u32,buffer:Buffer{data}}
    }
    #[no_mangle] unsafe extern "C" fn os_thread_wake_v1(t:u64,q:*const c_void,cancel:bool)->bool {
        if t==500 {assert!(DEPTH==1);return false;}
        if t==400 {
            if V_STATE==1 {V_STATE=2;return false;}
            if V_QUEUE.is_null() {return false;}
            assert!(q==V_QUEUE && !V_WAKE && !cancel);V_WAKE=true;return true;
        }
        let i=(t-TASK) as usize;
        assert!(os_scheduler_installed_console_v1() && !cancel && QUEUE[i]==q && !WOKEN[i]);
        WOKEN[i]=true;
        true
    }
    #[no_mangle] unsafe extern "C" fn os_thread_park_v1(q:*const c_void,end:u64)->u32 {
        let task=CURRENT;
        if task==400 {
            assert!(DEPTH==1 && end>NOW && end==AUTH_END && V_QUEUE.is_null());
            V_QUEUE=q;V_WAKE=false;CURRENT=CONSOLE;DEPTH=0;
            assert!(!os_installed_verifier_poll_v1(true));
            assert!(V_WAKE && DEPTH==0 && CURRENT==CONSOLE);V_QUEUE=ptr::null();
            CURRENT=task;DEPTH=1;return crate::PARK_WAKE;
        }
        let i=(task-TASK) as usize;
        assert!(q==wait_key(i) && QUEUE[i].is_null() && DEPTH==1 && end==u64::MAX);
        QUEUE[i]=q; WOKEN[i]=false; CURRENT=CONSOLE;DEPTH=0;
        poll();
        if i==3 && !WOKEN[i] { NOW+=1; poll(); }
        if i==0 && NEST && !WOKEN[i] {NEST=false;boot_child();}
        assert!(DEPTH==0 && CURRENT==CONSOLE && (WOKEN[i] || i==0));
        let rc=if WOKEN[i]{crate::PARK_WAKE}else{crate::PARK_CANCEL};
        CURRENT=task;DEPTH=1;QUEUE[i]=ptr::null();WOKEN[i]=false;
        rc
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
        let address=if matches!(code,wire::INFO|wire::PID|wire::TICKS){0}else{0x3ff8};
        let call=wire::Call::new(code,h,address,len,deadline);
        let plan=os_native_decode_v1(call);assert_eq!(plan.status,0);
        if task!=TASK {assert_eq!(n,(task-TASK-1)as usize);}
        let reply=crate::process_native::host_dispatch(call);
        assert!(os_native_reply_valid_v1(call,reply));
        CURRENT=saved;reply
    }
    unsafe fn receive(n:usize)->wire::Reply {
        op(TASK,n,wire::RECV,job(n).ready_recv,64,PARENT_END)
    }
    unsafe fn ready(n:usize)->wire::Reply {
        op(TASK+1+n as u64,n,wire::SEND,job(n).local.send,8,0)
    }
    unsafe fn supervisor_stop(){
        assert!(SUPERVISED && !STOP);
        assert!(os_process_boot_stop_v1()); STOP=true;
        let h=Guard::enter().unwrap().store().first.member.unwrap().local;
        let recv=op(TASK,2,wire::RECV,h[4],64,0);
        assert_eq!((recv.status,recv.value),(0,7));
        COMMAND=*b"stop-v1\0";
        let send=op(TASK,2,wire::SEND,h[18],7,0);
        assert_eq!((send.status,send.value),(0,7));
        COMMAND=*b"ready-v1";
    }
    unsafe fn exit_shell(){
        EXITED=true;
        assert!(crate::os_process_poll_v1());
        assert_eq!(crate::os_process_wait_v1(5,0).status,0);
        assert!(os_process_login_observe_v1(0));
    }
    unsafe fn progress(){
        if !supervisor_fired(){return;}
        if V_STATE==2 {
            V_STATE=3;CURRENT=400;
            os_installed_verifier_entry_v1();
            CURRENT=CONSOLE;V_STATE=4;
        }
        os_installed_verifier_poll_v1(true);
        let _=os_console_poll_protected_v1();
        if MODE==1 && STEP==5 {supervisor_stop();}
        if MODE==11 {
            if STEP<=3 {assert_eq!(count_prompts(),0);}
            if STEP==8 {supervisor_stop();}
        }
        if V_STATE==1 && matches!(MODE,9|10) {
            // Expire the original editor, or the entire reservation,
            // before the next authorized worker call. No renewed timer.
            NOW=if MODE==9 {AUTH_END-10} else {AUTH_END};
        }
        if MODE>=2 && count_prompts()==2 {supervisor_stop();}
        if MODE==7 && V_STATE==1 {supervisor_stop();}
        if matches!(MODE,3|5|6) && PUBLISHED!=0 {
            assert!(os_process_login_observe_v1(701) && console_mode()==3);
            CHECKS+=1;
            if MODE==6 {supervisor_stop();return;}
            if MODE==5 && CHECKS==1 {
                assert!(PUBLISHED>WORKER_END && PUBLISHED<AUTH_END);
                NOW=AUTH_END+100;
            }
            if CHECKS==3 {
                // Model only departure of the role-1 CPU task. The real
                // process poll/reaper retires mappings and the terminal.
                if MODE==5 {assert!(NOW>AUTH_END);}
                exit_shell();
            }
        }
    }
    #[no_mangle]
    unsafe extern "C" fn mrd_logind_call_v1(r:&wire::Call)->wire::Reply {
        CALLS+=1;
        assert!(CALLS<=700 && DEPTH==0 && CURRENT==CONSOLE);
        let code=r.selector as u32;
        assert!(r.selector==wire::TAG|u64::from(code));
        let grant=job(2);
        let handles=grant.local;
        match code {
            wire::INFO => op(TASK+3,2,code,0,0,0),
            wire::PID|wire::TICKS => op(TASK+3,2,code,0,0,0),
            wire::RECV => {
                assert!(r.a==handles.recv && r.c==64 && r.b!=0);
                if r.d>0 {progress();}
                let v=op(TASK+3,2,code,r.a,r.c,r.d);
                if v.status==0 {
                    assert!(v.value==7 && STOP_BYTES==*b"stop-v1");
                    ptr::copy_nonoverlapping(ptr::addr_of!(STOP_BYTES).cast::<u8>(),r.b as *mut u8,7);
                }
                v
            }
            wire::READ => {
                assert!(r.a==handles.input && r.b!=0);
                let v=op(TASK+3,2,code,r.a,r.c,r.d);
                if r.c==184 {
                    assert!(READS==0 && r.d==WORKER_END && v.status==0 && v.value==184);
                    READS+=1;
                    ptr::copy_nonoverlapping(ptr::addr_of!(OUT).cast::<u8>(),r.b as *mut u8,184);
                } else {
                    assert!(r.c==8 && r.d==NOW+3000);
                    if !SUPERVISED {
                        assert!(v.status==wire::AGAIN as u64 && count_prompts()==0);
                        WAITING+=1;yield_child();
                    } else {
                        assert_eq!((v.status,v.value),(0,8),"phase step {}",{STEP});
                        STEP+=1;
                        ptr::copy_nonoverlapping(ptr::addr_of!(EVENT).cast::<u8>(),r.b as *mut u8,8);
                    }
                }
                v
            }
            wire::SEND => {
                assert!(r.a==handles.send && r.c==8 && r.d==0 && MODE!=0);
                assert_eq!(core::slice::from_raw_parts(r.b as *const u8,8),b"ready-v1");
                let reply=ready(2);
                assert_eq!((reply.status,reply.value),(0,8));
                reply
            }
            wire::WRITE if r.a==handles.output => {
                assert!(r.c==8 && r.b!=0);
                COMMAND=core::slice::from_raw_parts(r.b as *const u8,8).try_into().unwrap();
                match &{COMMAND} {
                    b"auth-v1\0"=>assert!(r.d==WORKER_END),
                    b"drop-v1\0"=>assert!(MODE==0 && r.d==WORKER_END),
                    b"join-v1\0"=>assert!(SUPERVISED && matches!(MODE,3..=6)),
                    b"quit-v1\0"=>{assert!(STOP && r.d==NOW+500);CLOSES+=1;},
                    _=>panic!(),
                }
                let reply=op(TASK+3,2,code,r.a,r.c,r.d);
                COMMAND=*b"ready-v1";
                if STOP && matches!(MODE,6|7) && CLOSES==1 {
                    assert_eq!((reply.status,reply.value),(wire::AGAIN as u64,0));
                    if MODE==6 { exit_shell(); }
                    else {
                        assert_eq!({V_STATE},2);
                        V_STATE=3;CURRENT=400;
                        os_installed_verifier_entry_v1();
                        CURRENT=CONSOLE;V_STATE=4;
                        assert!(os_installed_verifier_poll_v1(false));
                    }
                    return reply;
                }
                assert_eq!((reply.status,reply.value),(0,8));
                reply
            }
            wire::WRITE => {
                assert!(r.a==handles.error && r.d==0 && r.c<=256 && r.b!=0);
                let diag=core::slice::from_raw_parts(r.b as *const u8,r.c as usize);
                std::println!("diagnostic: {}",core::str::from_utf8(diag).unwrap());
                ok(r.c)
            }
            _=>panic!("unexpected operation"),
        }
    }
    #[no_mangle]
    unsafe extern "C" fn host_logind() {
        #[repr(C,align(16))]
        struct Start { entry:wire::Entry, argv:[u8;22] }
        extern "C" {fn mrd_logind_v1(entry:*const wire::Entry,n:u32,reserved:usize)->u32;}
        let g=job(2);
        let record=Start {entry:wire::Entry {tag:wire::TAG,bytes:86,tick_hz:100,pid:g.worker.owner.pid,
                         handles:g.local.handles()},argv:super::super::arguments(2).try_into().unwrap()};
        CODE=mrd_logind_v1(&record.entry,86,0);
    }
    pub(crate) fn host(){unsafe{
        let mode:i32=std::env::args().nth(1).unwrap().parse().unwrap();
        MODE=mode;
        device();crate::specimen::register(mode);assert!(os_process_boot_authority_v1());
        host_mount();crate::specimen::review();
        create(0);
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
        NEST=true;
        let received=receive(2);
        assert!(!NEST && DEPTH==0 && CURRENT==CONSOLE);
        assert_eq!(received.status==0,mode!=0);
        if mode!=0 {
            assert_eq!({WAITING},1);
            let h=Guard::enter().unwrap().store().first.member.unwrap().local;
            let r=op(TASK,2,wire::SEND,h[3],8,0);
            assert_eq!((r.status,r.value),(0,8));
            // Group notice is queued but the supervisor has not consumed it yet.
            resume_child();assert_eq!({WAITING},2);assert_eq!(count_prompts(),0);
            assert_eq!(os_process_boot_supervise_v1(),4);
            SUPERVISED=true;
            if mode==5 { NOW=WORKER_END+100; }
            resume_child();
            assert_eq!({CLOSES},if matches!(mode,6|7) {2}else{1});
            assert!(STOP && V_STATE==0 && os_process_login_observe_v1(0));
        }
        assert_eq!({CODE},if mode==0{5}else{0});
        let counts=crate::specimen::counts();
        assert_eq!(counts,match mode {0|1|11=>(0,0,0,1),2=>(1,1,0,4),3..=6=>(1,1,1,4),7..=10=>(1,1,0,1),_=>panic!()});
        verify_io(mode);
        std::println!("case={mode} supervisor={} before-receipt={} prompt={} step={} reserve/withdraw/check/record={counts:?} ledger-check={} quit={} tick={} exit={} drained",
            {SUPERVISED},{WAITING},count_prompts(),{STEP},{CHECKS},{CLOSES},{NOW},{CODE});
        let mut g=Guard::enter().unwrap();let s=g.store();
        assert!(ready_login(s).is_none() && crate::specimen::inspect().is_none());
        s.first.workers.detach(&s.slots[3]);
        assert!(crate::specimen::inspect().is_none());
        crate::specimen::detached();
    }}
}
