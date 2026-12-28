use crate::{change,fx,counts,Fx};
pub(crate) fn console_step(){launch()}
// Move the local test ledger into the fixture BSP only for the guarded
// park/console/wake. No Rust borrow of that store spans a console step.
fn round_trip(s:&mut Store,n:usize)->Result<u64,u32>{
    let member=s.first.member.unwrap();
    let mut caller=Guard{task:101,supervisor:false};
    core::mem::swap(s,caller.store());
    let out=spawn(&mut caller,&member,n);
    core::mem::swap(s,caller.store());
    let w=&s.first.workers;
    assert!(w.ticket.is_none() && w.result.is_none() && w.staged==0);
    assert_eq!(w.seq,n as u64+1);
    assert_eq!((fx().loans,fx().wakes),(1,1));
    assert_eq!(s.first.member.unwrap().ready,(1<<n)-1);
    assert!(ready_login(s).is_none());
    if out.status==0 {Ok(out.value)} else {assert_eq!(out.value,0);Err(out.status.try_into().unwrap())}
}
fn scenario(external:bool,fault:u32,trip:bool)->(usize,usize){once(external,fault,trip,0)}
fn once(external:bool,fault:u32,trip:bool,after:u32)->(usize,usize){
    assert_eq!(counts(),0);
    change(|x|*x=Fx{pending:101,role:4,fault,..Fx::default()});
    let mut s=Store::EMPTY;
    let p=unsafe{crate::os_ipc_register_v1()};assert_eq!(p.status,0);
    let o=Owner{pid:1,task:101,space:201,principal:p.token};
    let data=authority::init(o,external);
    if fault>=100{
        assert!(data.is_none());
        assert_eq!(fx().tty_released,u32::from(fault==101));assert_eq!(fx().cred_released,0);
        retire(o.principal);assert_eq!(counts(),0);return (0,0);
    }
    let (source,workers,member)=data.unwrap();
    s.first.source=Some(source);s.first.workers.source=Some(workers);
    s.first.member=Some(member);s.first.returned=true;s.issued=1;
    s.slots[0]=Record{pid:1,task:101,space:201,principal:o.principal,initial:true,
        parent:SUPERVISOR,reason:NO_RETURN,..EMPTY};
    change(|x|{x.live[1]=true;x.pending=0;});
    assert_eq!(counts(),302);
    for n in 0..3{
        let before=counts();
        let t=Ticket{serial:n as u64+1,init:member.identity,n};
        // Prior storage prerequisites are a fixed input to this value
        // model. No IPC ready or stop is sent, including for logind.
        s.first.member.as_mut().unwrap().ready=(1<<n)-1;
        if !trip {s.first.workers.ticket=Some(t);}
        change(|x|*x=Fx{fault:if n==2{fault}else{0},live:x.live,..Fx::default()});
        let start=s.issued;
        let res=if trip {round_trip(&mut s,n)}else{unsafe{publish(&mut s,t,202+n as u64)}};
        let f=fx();
        if n==2 && (80..=83).contains(&fault){
            assert!(trip);assert_eq!(res,Err(wire::IMAGE));
            assert_eq!((f.finishes,f.published,f.commits,f.releases,f.attempts),(0,0,0,0,0));
            assert_eq!((f.created,f.destroyed),(u32::from(fault==81),u32::from(fault==81)));
            assert_eq!((s.issued,s.slots[n+1].pid,s.first.member.unwrap().children[n]),(start,0,0));
            assert!(s.first.workers.jobs[n].is_none() && s.first.workers.io.host_empty());
            assert_eq!(counts(),before);
            continue;
        }
        let early=n==2 && !external && !cfg!(reference);
        let abort=n==2 && ((1..=5).contains(&fault) || (early && fault>=10));
        if trip {assert_eq!((f.created,f.destroyed),(1,u32::from(abort)));}
        assert_eq!((f.finishes,f.pending),(1,0));
        assert_eq!(f.commits,u32::from(n!=2||fault==0||fault>=10||fault==5&&early));
        assert_eq!(f.early,f.commits==1&&early);
        assert_eq!(f.published,u32::from(!abort));
        assert_eq!(f.attempts,u32::from(!abort||fault==5));
        if abort{
            let status=if fault==4 || fault==5 {wire::IMAGE}else{wire::DENIED};
            assert_eq!(res,Err(status));
            assert_eq!((s.issued,s.slots[n+1].pid,s.first.member.unwrap().children[n]),(start,0,0));
            assert!(s.first.workers.jobs[n].is_none() && s.first.workers.io.host_empty());
            assert_eq!(f.releases,1);assert!(!f.sealed);
            assert_eq!((f.tty_detach,f.cred_detach),(u32::from(fault!=1),u32::from(fault>2)));
            assert_eq!(counts(),before);
            authority::cleared(n,member.identity);
        }else{
            assert_eq!(res,Ok(start+1));assert_eq!(s.issued,start+1);
            assert!(f.sealed && f.releases==0);
            let j=s.first.workers.jobs[n].unwrap();
            assert!(Some(j.worker.owner)==f.owner);
            assert_eq!((s.first.member.unwrap().children[n],s.slots[n+1].pid),(start+1,start+1));
            assert_eq!(counts(),before+if n==2{202}else{100});
            assert_eq!(s.first.workers.io.host_empty(),n!=2);
            if early {assert!(f.tty_checks>0 && f.cred_checks>0);}
        }
    }
    let published=if after!=0 {usize::from(authority::stale(&mut s,after))} else {fx().published as usize};
    let rolled=fx().destroyed as usize;
    for n in (0..3).rev(){
        let r=&s.slots[n+1];
        if r.pid!=0{s.first.workers.detach(r);retire(r.principal);}
    }
    assert_eq!(counts(),302);
    s.first.detach(&s.slots[0]);retire(o.principal);
    assert_eq!(counts(),0);
    assert_eq!((fx().tty_released,fx().cred_released),(1,1));
    let acquired=fault<80;
    assert_eq!((fx().tty_detach,fx().cred_detach),(u32::from(acquired&&fault!=1),u32::from(acquired&&(fault>2||fault==0))));
    (published,rolled)
}
pub(crate) fn tests(){
    for f in [100,101] {scenario(false,f,false);}
    for external in [false,true] {
        for f in 0..=5 {scenario(external,f,false);}
    }
    let mut changes=0;
    let mut published=0;
    for f in (10..=18).chain(20..=59) {
        published+=scenario(false,f,false).0;changes+=1;
    }
    println!("reference={} post_commit_changes={changes} published_after_change={published} missing=2 resident_and_other=12 storage_in_order={} ipc_after_cleanup={}",cfg!(reference),2*(changes+12),counts());

    // Exclude loss of the scheduler's own held task/park condition from
    // the round trip: the simulated finalizer cannot prove that contract.
    let mut cases=0;
    let mut seen=0;
    let mut dropped=0;
    for (external,fault) in [false,true].into_iter().flat_map(|x|(0..=5).map(move|f|(x,f)))
        .chain((15..=18).chain(20..=59).chain(80..=83).map(|f|(false,f))){
        let (p,d)=scenario(external,fault,true);
        cases+=1;seen+=p;dropped+=d;
    }
    println!("round_trip={cases} storage_sequence={} login_published={seen} aborted_staging={dropped} park_wake={} ipc_after_cleanup={}",cases*2,cases*3,counts());
    let mut kept=0;
    let mut total=0;
    for field in (20..=43).chain([59]){
        kept+=once(false,0,true,field).0;total+=1;
    }
    println!("published_before_ready={total} stale_accepted={kept} eligible=0 ipc_after_cleanup={}",counts());
}
