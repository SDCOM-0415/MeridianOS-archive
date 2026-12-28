// Test accessors appended only in a temporary host build. No broker,
// password, protected input, disk or actual deployment registration.
use crate::{change,fx};
fn alter_id(w:&mut Identity,field:u32){
    match field {
        0=>w.owner.pid+=1,1=>w.owner.task+=1,2=>w.owner.space+=1,3=>w.owner.principal+=1,
        4=>w.epoch.view+=1,5=>w.epoch.inventory+=1,6=>w.uid+=1,7=>w.gid+=1,
        8=>w.digest.0[31]^=1,9=>w.generation+=1,_=>unreachable!()
    }
}
pub(super) fn init(owner:Owner,external:bool)->Option<(Source,Authority,Member)>{
    let e=Epoch{view:1,inventory:2};
    access((),|b|{*b=Book::EMPTY;providers::fixture(b);b.installed=true;});
    if !unsafe{reserve(owner,e)} {
        assert!(access(false,|b|b.status==if fx().fault==100{NO_CONSOLE}else{NO_CREDENTIALS}));
        return None;
    }
    // Use identical record producers to isolate the provenance branch.
    // An alternate issuer has no resident registration marker.
    access((),|b|b.installed=!external);
    let source=Source{version:1,size:56,reserve:Some(reserve),current:Some(current),
        slot:Some(slot),release:Some(release),perform:None,poll:None};
    let workers=Authority{version:1,size:48,reserve:Some(reserve_child),current:Some(current_child),
        commit:Some(observe),release:Some(clean),write:None};
    Some((source,workers,source.inspect(owner,e).unwrap()))
}
unsafe extern "C" fn observe(owner:Owner){
    commit_child(owner);
    change(|x|{x.commits+=1;x.early=!x.sealed;x.post=true;x.owner=Some(owner)});
    let fault=fx().fault;
    if fault>=20{
        access((),|b|{
            let j=b.jobs[2].as_mut().unwrap();
            let g=b.group.as_mut().unwrap();
            match fault {
                20..=43=>providers::alter(&mut g.security,fault),
                44=>j.committed=false,45=>j.task.role=3,46=>j.task.id.generation+=1,
                47=>j.grant.local.send+=1,48=>j.grant.objects.recv+=1,49=>j.grant.image+=1,
                50=>j.grant.role=3,51=>j.grant.worker.generation+=1,
                52=>b.status=STOPPING,53=>b.status=REVOKED,54=>j.grant.reserved=1,
                55=>j.grant.ready_recv+=1,56=>j.grant.stop_send+=1,
                57=>j.grant.reader=1,58=>j.grant.query=1,
                59=>g.security.detach(),_=>unreachable!()
            }
        });
    }
}
unsafe extern "C" fn clean(owner:Owner){
    release_child(owner);change(|x|{x.releases+=1;x.owner=Some(owner)});
}
pub(super) fn cleared(n:usize,init:Identity){
    assert!(access(false,|b|b.jobs[n].is_none() && b.group.as_ref().unwrap().issued>=n+1));
    if let Some(o)=fx().owner {
        let before=fx();
        unsafe{release_child(o);}
        assert_eq!((before.cred_detach,before.tty_detach),(fx().cred_detach,fx().tty_detach));
        assert!(!unsafe{reserve_child(init,o,role(n))});
    }
}

pub(super) fn stale(s:&mut Store,n:u32)->bool{
    let epoch=s.first.member.unwrap().identity.epoch;
    let eligible=|s:&mut Store|{
        let mut console=Guard::enter().unwrap();
        core::mem::swap(s,console.store());
        let result=os_process_boot_login_eligible_v1(epoch);
        core::mem::swap(s,console.store());
        result
    };
    assert!(!eligible(s) && ready_login(s).is_none() && live(s,2).is_some());
    assert!(access(false,|b|b.status==STARTING));
    let saved=access(None,|b|{
        let sec=&mut b.group.as_mut().unwrap().security;
        let saved=providers::save(sec);
        if n==59 {sec.detach()} else {providers::alter(sec,n)};
        Some(saved)
    }).unwrap();
    let accepted=live(s,2).is_some();
    assert_eq!(accepted,cfg!(reference));
    assert_eq!(s.first.workers.revoked[2],!accepted);
    if n!=59{
        access((),|b|providers::restore(&mut b.group.as_mut().unwrap().security,saved));
    }
    // Neither an idle lease nor restoration of the same values can
    // revive a dependency after the observed mismatch.
    assert_eq!(live(s,2).is_some(),accepted);
    assert_eq!(access(false,|b|b.status==REVOKED),!accepted);
    assert!(!eligible(s) && ready_login(s).is_none());
    accepted
}
