// All values are individual host fixture inputs, not a registered provider.
use crate::{change,fx,post};
unsafe extern "C" fn hold(_: *const Identity,_:u64,_:u64,_:u64,_:u64,_:u64)->u64{21}
unsafe extern "C" fn reserve_key(_: *const Scope)->u64{22}
unsafe extern "C" fn tb(_: *const Identity,_:u64,_:*const Identity)->bool{fx().fault!=1}
unsafe extern "C" fn cb(_: *const Scope,_:u64,_:*const Identity)->bool{fx().fault!=2}
unsafe extern "C" fn tc(_: *const Identity,key:u64,w:*const Identity)->bool{
    assert_eq!(key,21); if !w.is_null() && fx().post {change(|x|x.tty_checks+=1)} !post(17)
}
unsafe extern "C" fn cc(_: *const Scope,key:u64,w:*const Identity)->bool{
    assert_eq!(key,22); if !w.is_null() && fx().post {change(|x|x.cred_checks+=1)}
    !post(18) && (fx().fault!=3 || w.is_null())
}
unsafe extern "C" fn td(_: *const Identity,_:u64,_:*const Identity){change(|x|x.tty_detach+=1);}
unsafe extern "C" fn cd(_: *const Scope,_:u64,_:*const Identity){change(|x|x.cred_detach+=1);}
unsafe extern "C" fn tr(_: *const Identity,_:u64){change(|x|x.tty_released+=1);}
unsafe extern "C" fn cr(_: *const Scope,_:u64){change(|x|x.cred_released+=1);}
pub(super) fn fixture(b:&mut Book){
    if fx().fault!=100 {
        b.terminal=Some(Terminal{version:1,size:48,hold:Some(hold),
            hooks:Hooks{bind:Some(tb),current:Some(tc),detach:Some(td),release:Some(tr)}});
    }
    if fx().fault!=101 {
        b.credentials=Some(Credentials{version:1,size:48,reserve:Some(reserve_key),
            hooks:Hooks{bind:Some(cb),current:Some(cc),detach:Some(cd),release:Some(cr)}});
    }
}
pub(super) fn alter(s:&mut Security,field:u32){
    match field {
        20..=29=>alter_id(s.bound.as_mut().unwrap(),field-20),
        30..=39=>alter_id(&mut s.scope.init,field-30),
        40=>s.scope.input+=1,41=>s.scope.output+=1,42=>s.scope.error+=1,
        43=>s.scope.logind.0[0]^=1,_=>unreachable!()
    }
}

// Host-only snapshot of the fields altered below. The detached case is
// intentionally never restored or rebound.
pub(super) struct Fields(Scope, Option<Identity>);
pub(super) fn save(s:&Security)->Fields{Fields(s.scope,s.bound)}
pub(super) fn restore(s:&mut Security,f:Fields){s.scope=f.0;s.bound=f.1;}
