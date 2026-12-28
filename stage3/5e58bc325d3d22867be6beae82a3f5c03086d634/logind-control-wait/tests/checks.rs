// Attached only to a temporary copy of the exact installed_child_io module.
#[repr(C)]
struct Id { value:u64,status:u32,reserved:u32 }
extern "C" {
    fn os_ipc_register_v1()->Id;
    fn os_ipc_retire_v1(principal:u64)->u32;
    fn mrd_logind_v1(header:*const wire::Entry,bytes:u32,reserved:usize)->u32;
}
pub(crate) fn key(i:usize)->*const c_void {wait_key(i)}
fn within<T>(f:impl FnOnce(&mut State)->T)->T {ledger(|s|f(&mut s.first.workers.io))}
fn slot(i:usize)->Exchange {within(|w|w.slots[i].unwrap())}
fn seq()->u64 {within(|w|w.seq)}
fn ready()->u32 {ledger(|s|s.first.member.unwrap().ready)}
fn queued(i:usize)->bool {
    within(|w|{
        let p=w.login.as_ref().unwrap();
        if i==0 {p.ready.queued()} else {p.stop.queued()}
    })
}
fn begin(i:usize,case:u32,end:u64,storage:bool) {
    let issued=std::array::from_fn(|_|{
        let p=unsafe{os_ipc_register_v1()};
        assert_eq!((p.status,p.reserved),(0,0));
        p.value
    });
    FX.with(|v|v.set(Fx{tick:START,issued,receiver:i,case,original:end,storage,..Fx::default()}));
    workers::setup();
    within(|w|w.bound=[true,true]);
    assert!(!within(|w|w.login_open()));
}
fn finish_case() {
    assert_eq!(state().parked,[false;4]);
    within(|w|{assert!(w.selected.is_none() && w.slots.iter().all(Option::is_none))});
    ledger(|s|{s.first.member=None; s.first.workers=workers::EMPTY;});
    for (i,id) in state().issued.into_iter().enumerate() {
        if i!=3 || !state().retired {assert_eq!(unsafe{os_ipc_retire_v1(id)},0);}
    }
}
fn run_call(i:usize,op:u32,handle:u64,n:u64,end:u64,role:usize)->wire::Reply {
    let mut g=Guard{supervisor:false,task:(i+1) as u64};
    let c=wire::Call::new(op,handle,ADDR,n,end);
    let p=os_native_decode_v1(c);
    assert_eq!(p.status,0);
    let r=if role==0 {
        let mut data=[0;256];data[..7].copy_from_slice(b"stop-v1");
        if state().invalid_text {data[1]=0;}
        parent_io(&mut g,2,&p,&data)
    } else {dispatch(&mut g,c,p)};
    assert!(native_abi::os_native_reply_valid_v1(c,r));
    r
}
fn send(i:usize)->wire::Reply {
    if i==0 {run_call(i,wire::SEND,131,7,0,i)}
    else {run_call(i,wire::SEND,34,8,0,i)}
}
fn recv(i:usize,end:u64)->wire::Reply {
    run_call(i,wire::RECV,if i==0 {130}else{35},64,end,i)
}
fn expect(r:wire::Reply,status:u32,value:u64) {
    assert_eq!((r.status,r.value),(status.into(),value),"case {} recv {}",state().case,state().receiver);
}
fn sent(i:usize){expect(send(3-i),0,if i==0 {8}else{7})}
fn check_wait(i:usize) {
    let x=slot(i);
    assert!(state().parked[i] && x.sleeping);
    expect(x.reply.unwrap(),wire::AGAIN,0);
    assert_eq!((x.n,x.caller,x.deadline,x.offer.deadline),(2,i,state().original,state().original));
    assert_eq!(x.offer.serial,1);
    assert_eq!((ready(),state().copies),(3,0));
}
fn no_progress(i:usize) {
    check_wait(i);
    let before=state().checks;
    poll(); check_wait(i);
    assert_eq!((seq(),state().checks),(1,before+1));
}
pub(crate) fn park(i:usize)->u32 {
    let x=slot(i);
    assert_eq!(x.caller,i);
    if x.offer.op==wire::SEND || x.deadline==0 || state().case==0 {
        poll();
        return PARK_WAKE;
    }
    let f=state();
    if f.case==26 && i!=f.receiver {
        poll();
        assert_eq!(seq(),2);
        assert!(slot(i).sleeping && slot(3-i).sleeping);
        update(|f|f.tick=f.original);
        poll();
        assert!(!state().parked[3-i]);
        return PARK_WAKE;
    }
    assert_eq!((f.receiver,x.deadline),(i,f.original));
    if f.case==99 {
        // Apples-to-apples old/new: one empty console pass per simulated tick.
        poll();
        while state().parked[i] {
            update(|f|{assert!(f.tick<f.original);f.tick+=1;});
            poll();
        }
        if state().tick<f.original {update(|f|f.tick+=1);}
        return PARK_WAKE;
    }
    if f.parks[i]==2 {
        assert_eq!(x.offer.serial,3);
        assert!(queued(i));
        if f.case==6 {update(|f|f.tick=f.original);}
        if f.case==7 {update(|f|f.end_on_pass=f.passes+1);}
        if f.case==19 {update(|f|f.mismatch=5);}
        poll();return PARK_WAKE;
    }
    assert_eq!(f.parks[i],1);
    match f.case {
        2=>update(|f|f.end_on_pass=1),
        8=>update(|f|f.lose_on_pass=1),
        10=>update(|f|f.fail_on_pass=1),
        _=>(),
    }
    poll();
    if matches!(f.case,2|8|10) {return PARK_WAKE;}
    for _ in 0..4 {no_progress(i);}
    match f.case {
        3=>update(|f|f.tick=f.original),
        9=>update(|f|f.bad_map=true),
        11=>update(|f|f.bad_output=true),
        12=>within(|w|w.rollback(2)),
        13..=15=>update(|f|f.mismatch=ROLES[(f.case-12) as usize]),
        16=>{
            assert_eq!(unsafe{os_ipc_retire_v1(f.issued[3])},0);
            update(|f|f.retired=true);
        }
        17=>{update(|f|f.parked[i]=false);return PARK_CANCEL;}
        18=>update(|f|f.lost=true),
        20=>ledger(|s|{s.first.workers.jobs[2]=None;}),
        21=>ledger(|s|{s.first.member.as_mut().unwrap().ready=1;}),
        22=>update(|f|f.missing=true),
        25=>{
            // Two real (non-login) offers. The synthetic storage step
            // never finishes a request. Neither attempt is a login SEND.
            for other in [1,2] {
                expect(run_call(other,wire::SEND,10*other as u64+4,8,0,other),DENIED,0);
                check_wait(i);
                assert_eq!(state().wakes[i],0);
            }
            assert_eq!(seq(),3);
            update(|f|f.tick=f.original);
        }
        26=>{
            expect(recv(3-i,f.original),wire::TIMEOUT,0);
            assert_eq!(state().wakes[3-i],1);
            return PARK_WAKE;
        }
        27=>{
            // Withdrawal during the idle storage step which followed
            // the local enqueue. No release or retry can publish READY.
            update(|f|f.lose_on_pass=f.passes+1);
            expect(send(3-i),DENIED,0);
            assert!(queued(i));
            return PARK_WAKE;
        }
        28=>{
            // Exit detaches a worker with no pending worker slot.
            // A parked init cannot continue using the old login pair.
            ledger(|s|s.first.workers.io.detach(2));
        }
        29=>{
            // Never re-use an old deadline to wrap to MAX.
            update(|f|f.tick=u64::MAX);
        }
        30=>{
            // A same-generation attempt by the real peer cannot wake
            // this receiver if IPC never accepted it.
            let peer=3-i;
            let mut bad=x;
            bad.offer.op=wire::SEND;
            bad.caller=peer;
            ledger(|s|revisit(s,Some(&bad)));
            check_wait(i);
            update(|f|f.tick=f.original);
        }
        _=>{
            // Wrong role, wrong local handle and invalid payload: no
            // grant, no parked sender and no wake on a proposed SEND.
            for other in [1,2] {
                expect(run_call(other,wire::SEND,34,8,0,other),DENIED,0);
                expect(run_call(other,wire::SEND,131,7,0,0),DENIED,0);
            }
            update(|f|f.invalid_text=true);
            expect(send(3-i),DENIED,0);
            update(|f|f.invalid_text=false);
            no_progress(i);
            update(|f|f.tick=f.original-1);
            if f.case==4 {update(|f|f.end_on_pass=f.passes+1);}
            if f.case==23 {update(|f|f.tick=f.original);}
            sent(i);
            assert_eq!((seq(),state().wakes[i]),(2,1));
            assert_eq!((ready(),state().copies),(3,0));
            assert!(queued(i));
            if f.case==5 {update(|f|f.tick=f.original);}
            if f.case==24 {update(|f|f.mismatch=5);}
            return PARK_WAKE;
        }
    }
    poll();
    PARK_WAKE
}
fn trial(i:usize,case:u32,end:u64,storage:bool) {
    begin(i,case,end,storage);
    let r=recv(i,end);
    let f=state();
    assert_eq!(f.wakes[i],f.parks[i]-usize::from(case==17));
    let status=match case {
        1|7=>0, 2..=6|23|25|26|29|30=>wire::TIMEOUT, 10|11=>wire::RANGE, 17=>wire::CANCELLED, _=>DENIED
    };
    if status==0 {
        expect(r,0,if i==0 {8}else{7});
        assert_eq!(f.bytes,if i==0 {*b"ready-v1"}else{*b"stop-v1\0"});
        assert_eq!(f.copies,1);
        assert_eq!(ready(),if i==0 {7}else{3});
        assert_eq!(within(|w|w.login_open()),i==0);
        assert_eq!(f.parks[i],2);
        assert_eq!(seq(),3);
        expect(recv(i,0),CLOSED,0);
        expect(send(3-i),DENIED,0);
        assert_eq!(state().copies,1);
    } else {
        expect(r,status,0);
        assert_eq!(f.copies,0);
        assert_eq!(ready(),if case==21 {1}else{3});
        assert_eq!(f.parks[i],if matches!(case,6|19) {2}else{1});
        assert!(!within(|w|w.login_open()));
        if matches!(case,4..=6|19|23|24) {assert!(queued(i));}
        if matches!(case,13..=15|19|21|24) {
            update(|f|f.mismatch=0);
            ledger(|s|s.first.member.as_mut().unwrap().ready=3);
            expect(recv(i,0),DENIED,0);
        }
        if case==17 {
            let before=seq();
            poll();assert_eq!(seq(),before);
            assert_eq!(state().wakes[i],0);
            sent(i); // no late completion may touch the cancelled slot
            assert_eq!((state().copies,state().wakes[i]),(0,0));
        }
    }
    finish_case();
}
#[no_mangle]
extern "C" fn mrd_logind_call_v1(p:*const wire::Call)->wire::Reply {
    let c=unsafe{*p};
    let mut plan=os_native_decode_v1(c);
    assert_eq!(plan.status,0);
    update(|f|{assert_eq!(f.calls&(1<<plan.operation),0);f.calls|=1<<plan.operation;});
    let mut g=Guard{task:4,supervisor:false};
    match plan.operation {
        wire::PID=>ok(104),
        wire::TICKS=>ok(state().tick),
        wire::INFO=>dispatch(&mut g,c,plan),
        wire::RECV=>{
            assert_eq!((plan.subject,plan.bytes,plan.deadline),(35,64,0));
            plan.address=ADDR; // use an opaque span, no guest memory
            dispatch(&mut g,c,plan)
        }
        wire::WRITE=>{
            assert_eq!((c.a,c.d),(33,0));
            assert!(c.c>0 && c.c<=256);
            assert!(unsafe{std::slice::from_raw_parts(c.b as *const u8,c.c as usize)}
                    .starts_with(b"logind: trusted installed login"));
            ok(c.c)
        }
        _=>panic!("unexpected logind operation"),
    }
}
fn storage_unchanged(){
    // Replay only the console-side state after a storage AGAIN: no
    // device, BIND or VFS access. Check both disciplines explicitly.
    for n in 0..2 {
        for i in [0,n+1] {
            for bound in [false,true] {
                if !bound && i!=0 {continue;}
                for delivered in [false,true] {
                    begin(i,0,END,delivered);
                    let g=ledger(|s|s.first.workers.jobs[n].unwrap());
                    let a=if i==0 {g.init}else{g.worker};
                    let offer=Offer{serial:1,generation:g.worker.generation,
                        handle:if i==0 {g.ready_recv}else{g.local.recv},deadline:END,current:a.into(),
                        role:n as u32+1,op:wire::RECV,bytes:64,reserved:0,data:[0;8]};
                    let x=Exchange{caller:i,n,address:ADDR,capacity:64,deadline:END,
                        offer,reply:Some(err(wire::AGAIN)),sleeping:false};
                    update(|f|f.parked[i]=true);
                    within(|w|{w.bound[n]=bound;w.selected=Some(i);w.slots[i]=Some(x)});
                    ledger(|s|complete_poll(s,x,delivered));
                    if bound && !delivered {
                        expect(slot(i).reply.unwrap(),DENIED,0);
                    } else {
                        let mut peer=x;
                        peer.caller=if i==0 {n+1}else{0};
                        peer.offer.op=wire::SEND;
                        peer.offer.generation+=1;
                        ledger(|s|revisit(s,Some(&peer)));
                        assert!(slot(i).sleeping && state().parked[i]);
                        peer.offer.generation-=1;
                        ledger(|s|revisit(s,Some(&peer)));
                        expect(slot(i).reply.unwrap(),wire::AGAIN,0);
                    }
                    assert!(!slot(i).sleeping && !state().parked[i]);
                    assert_eq!((state().wakes[i],state().copies),(1,0));
                    within(|w|w.slots[i]=None);
                    finish_case();
                }
            }
        }
    }
}
fn entry_refusal(){
    begin(3,0,END,false);
    #[repr(C,align(16))]
    struct Input{header:wire::Entry,arg:[u8;22]}
    let input=Input{header:wire::Entry{tag:wire::TAG,bytes:86,tick_hz:100,pid:104,
        handles:wire::Handles{input:31,output:32,error:33,send:34,recv:35}},
        arg:*b"\x01\0\x16\0\x01\0\0\0\x0c\0/sbin/logind"};
    assert_eq!(unsafe{mrd_logind_v1(&input.header,86,0)},5);
    assert_eq!(state().calls,7|(1<<wire::WRITE)|(1<<wire::RECV));
    assert_eq!((ready(),seq(),state().copies),(3,1,0));
    assert!(!queued(0) && !queued(3));
    finish_case();
}
pub(crate) fn test(){
    let mut count=0;
    for i in [0,3]{
        begin(i,99,END,false);
        expect(recv(i,END),wire::TIMEOUT,0);
        let expected=if cfg!(old_code){9}else{1};
        assert_eq!((state().parks[i],seq(),state().copies),(expected,expected as u64,0));
        println!("authority={} receiver={} idle_parks={} seq={} deadline={}",
                 cfg!(os_installed_authority),i,expected,seq(),END);
        finish_case();
        if cfg!(old_code) {continue;}
        for storage in [false,true] {
            for end in [START+1,END,START+500,u64::MAX-1] {
                for case in 1..=30 {
                    if case==28 && i==3 {continue;}
                    if case==16 && !cfg!(os_installed_authority) {continue;}
                    trial(i,case,end,storage);count+=1;
                }
            }
        }
        begin(i,0,END,false);
        expect(recv(i,0),wire::AGAIN,0);
        expect(recv(i,u64::MAX),DENIED,0);
        expect(recv(i,START),wire::TIMEOUT,0);
        assert_eq!(seq(),1);
        sent(i);
        expect(recv(i,END),0,if i==0 {8}else{7});
        assert_eq!(state().copies,1);
        finish_case();
        begin(i,0,END,false);
        within(|w|w.rollback(2));
        expect(recv(i,END),DENIED,0);
        expect(send(3-i),DENIED,0);
        finish_case();
    }
    if cfg!(old_code) {return;}
    begin(0,0,END,false);
    sent(0);expect(recv(0,END),0,8);assert!(within(|w|w.login_open()));
    sent(3);assert!(!within(|w|w.login_open()));expect(recv(3,END),0,7);
    assert_eq!((ready(),state().copies),(7,2)); finish_case();
    storage_unchanged();
    entry_refusal();
    println!("host authority={} timed={} zero/max/prequeued=2 absent_pair=2 paired_order=1 storage_post_again=12 logind_unassigned=5",
             cfg!(os_installed_authority),count);
}
