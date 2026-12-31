
// Test-only scheduling shim. Calls production dispatch, poll, issuance,
// actual private IPC and C/Rust VFS loan. Synthetic non-deployable owner and account.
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
    static mut COMMAND:[u8;8]=*b"ready-v1";
    static mut OPEN_COUNT:u32=0;
    static mut OPEN_OK:u32=0;
    static mut IN_OPEN:bool=false;
    static mut SEEN_PROBE:u32=0;
    static mut SEEN_ACK:u32=0;
    static mut PHASE:u32=0;
    #[no_mangle] unsafe extern "C" fn approval_hook(){
        if IN_OPEN {assert_eq!({DEPTH},1);}
        match (PHASE,SCENARIO) {
            (1,93)|(2,96)=>NOW=PARENT_END,
            (1,89)|(2,97)=>login_owner::revoke(),
            _=>()
        }
    }
    extern "C" {
        fn __real_os_installed_login_probe_v1(p:&LoginOpen)->bool;
        fn __real_os_installed_login_ack_v1(p:&LoginOpen)->bool;
    }
    #[no_mangle] unsafe extern "C" fn __wrap_os_installed_login_probe_v1(p:&LoginOpen)->bool{
        assert!(IN_OPEN && SEEN_PROBE==0 && os_scheduler_service_context_v1());
        SEEN_PROBE+=1;
        let expected=job(2);
        assert!(p.init==expected.init && p.worker==expected.worker && p.deadline==PARENT_END && p.serial!=0);
        assert_eq!((p.input,p.output,p.error),(expected.objects.input,expected.objects.output,expected.objects.error));
        assert!(p.output!=expected.local.output && p.terminal!=p.alias && p.key!=p.alias);
        let mut fake=*p;
        match SCENARIO {
            80=>fake.key+=1,
            81=>fake.terminal+=1,
            82=>fake.input+=1,
            83=>fake.output+=1,
            84=>fake.error+=1,
            85=>fake.root+=1,
            86=>fake.home+=1,
            87=>fake.init.owner.principal+=1,
            88=>fake.worker.generation+=1,
            95=>fake.worker.digest.0[1]^=2,
            102=>fake.serial=0,
            103=>fake.alias=p.terminal,
            104=>fake.alias=p.key,
            105=>fake.alias=p.worker.generation,
            106=>fake.alias=p.error,
            _=>()
        }
        PHASE=1;let result=__real_os_installed_login_probe_v1(&fake);PHASE=0;
        assert!(os_scheduler_service_context_v1());
        {let _guard=Guard::enter().unwrap();assert!(crate::specimen::inspect().is_none());}
        match SCENARIO{
            90=>change_wait(40,false),91=>stop(),92=>NOW=PARENT_END,
            94=>ACTIVE=8,98=>ACTIVE=7,_=>()
        }
        result
    }
    #[no_mangle] unsafe extern "C" fn __wrap_os_installed_login_ack_v1(p:&LoginOpen)->bool{
        assert!(IN_OPEN && SEEN_PROBE==1 && SEEN_ACK==0 && CURRENT==TASK+3 && DEPTH==1);
        assert!(p.deadline==PARENT_END && p.serial!=0);
        assert!(crate::specimen::inspect().is_none());
        SEEN_ACK+=1;
        PHASE=2;let result=__real_os_installed_login_ack_v1(p);PHASE=0;
        assert_eq!(result,crate::specimen::inspect().is_some());result
    }
    #[no_mangle] static os_process_tick_hz_v1:u32=100;
    extern "C" {
        fn sources(session:i32);
        fn device();
        fn os_process_boot_authority_v1()->bool;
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
        assert!(!IN_OPEN || r==4);assert!(addr==0x3ff8 && n<=cap && cap<=184 && (n==0)==p.is_null());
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
        if IN_OPEN && SCENARIO==107 { return Read{status:1,bytes:0,buffer:Buffer{data:[0;256]}}; }
        let cmd=COMMAND;let mut data=[0;256];data[..8].copy_from_slice(&cmd);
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
        let mut rc=if WOKEN[i]{crate::PARK_WAKE}else{crate::PARK_CANCEL};
        if i==3 && DELIVERED==1 && SCENARIO==78 && RECVS==1 {rc=crate::PARK_CANCEL;}
        if i==3 && IN_OPEN {
            match SCENARIO {
                79=>rc=crate::PARK_CANCEL,
                99=>NOW=PARENT_END,
                100=>Guard::enter().unwrap().store().first.workers.io.slots[3].as_mut().unwrap().reply=Some(ok(7)),
                108=>stop(),
                _=>()
            }
        }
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
        if ACTIVE==48 {assert_eq!(at(24),if TWO{41}else{40});}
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
            wire::WRITE if r.a==handles.output => {
                assert!(r.d==WORKER_END && r.c==8 && r.b!=0);
                assert_eq!(core::slice::from_raw_parts(r.b as *const u8,8),b"auth-v1\0");
                OPEN_COUNT+=1;assert!(OPEN_COUNT==1);
                COMMAND=*b"auth-v1\0";IN_OPEN=true;
                let (mut handle,mut deadline)=(r.a,r.d);
                match SCENARIO {
                    71=>COMMAND[7]=1,
                    72=>handle=handles.input,
                    73=>deadline+=1,
                    74=>deadline-=1,
                    76=>NOW=PARENT_END,
                    77=>stop(),
                    101=>{IN_OPEN=false;COMMAND=*b"ready-v1";assert_ne!(ready(2).status,0);
                          IN_OPEN=true;COMMAND=*b"auth-v1\0";},
                    _=>()
                }
                let v=op(TASK+3,2,code,handle,r.c,deadline);
                if SCENARIO==90 {change_wait(40,true);}
                IN_OPEN=false;COMMAND=*b"ready-v1";
                if v.status==0 {assert!(v.value==8);OPEN_OK+=1;}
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
        let ack=matches!(id,0|12|45|48|101);
        if id==78 {
            // A copied frame with a lost receipt must not arm AUTH.
            COMMAND=*b"auth-v1\0";
            assert_ne!(op(TASK+3,2,wire::WRITE,g.local.output,8,WORKER_END).status,0);
            COMMAND=*b"ready-v1";
        }
        assert_eq!({OPEN_OK},u32::from(ack));
        assert_eq!({OPEN_COUNT},u32::from(ack || (id>=71 && id!=78)));
        assert_eq!({SEEN_PROBE},u32::from(ack || matches!(id,75|79..=106|108)));
        assert_eq!({SEEN_ACK},u32::from(ack || matches!(id,96|97)));
        let current={
            let _hold=Guard::enter().unwrap();
            crate::specimen::inspect()
        };
        if ack {
            let bytes=OUT;
            let alias=u64::from_le_bytes(bytes[24..32].try_into().unwrap());
            assert_eq!(current,Some((g.worker.generation,alias)));
            // Even a genuine enrollment cannot replace a broker or proof of READY.
            assert_ne!(ready(2).status,0);
            COMMAND=*b"auth-v1\0";
            assert_ne!(op(TASK+3,2,wire::WRITE,g.local.output,8,WORKER_END).status,0);
            COMMAND=*b"ready-v1";
        }else{assert!(current.is_none());}
        std::println!("case={id} open={} ack={} probe={} received={} exit={rc} read={} recv={} samples={} copied={} native-ready=0",
            {OPEN_COUNT},{OPEN_OK},{SEEN_PROBE},{SEEN_ACK},{READS},{RECVS},{SAMPLE},{DELIVERED});
        assert_eq!(rc,match id {26|36|78|79=>10,23|24|34|39|76|92|93|99=>6,_=>5});
        let got=matches!(id,0|12|34|36|45|48|70..=108);
        assert_eq!({DELIVERED},u32::from(got));
        assert_eq!({READS},match id {1|26=>0,12=>2,_=>1});
        if got {
            assert_eq!({SAMPLE},if TWO{2}else{1});
            assert_eq!({RECVS},match id{12=>3,70|78=>1,_=>2});
            if !matches!(id,89|94|97|98){assert_eq!(op(TASK+3,2,wire::INFO,0,0,0).value & (1<<wire::READ),0);}
        }
    }
    pub(crate) fn host(){unsafe{
        let id:i32=std::env::args().nth(1).unwrap().parse().unwrap();
        ACTIVE=if id==48 {48}else{-1};
        let real=!matches!(id,1|75);
        if real {device();crate::specimen::register();assert!(os_process_boot_authority_v1());}
        else {sources(i32::from(id!=1));}
        host_mount();
        if real {crate::specimen::review();}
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
        s.first.workers.detach(&s.slots[3]);
        assert!(crate::specimen::inspect().is_none());
        if real {crate::specimen::detached();}
    }}
}
