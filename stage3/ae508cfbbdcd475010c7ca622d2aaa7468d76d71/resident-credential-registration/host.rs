use login_owner::{register,review,Approval,BackendV1,Boot,Epoch,Identity,Lease,Owner,Digest,Worker};
use login_password::installed_v1::{Review,Scope};
use first_account::{Home, Name, CATALOGUE, DIRECTORY};
use logind::{Account, PasswordRef};
use std::{num::NonZeroU64 as N, sync::{Mutex,OnceLock,atomic::{AtomicUsize,Ordering::SeqCst}},ptr};

#[no_mangle]
static os_installed_root_slot_v1:[u8;256]=*include_bytes!(concat!(env!("DATA"),"/root",env!("LAYOUT")));
static LOAN:[u8;400]=*include_bytes!(concat!(env!("DATA"),"/loan",env!("LAYOUT")));
static DIGEST:[u8;32]=*include_bytes!(concat!(env!("DATA"),"/digest",env!("LAYOUT")));
static PINS:[u8;160]=*include_bytes!(concat!(env!("DATA"),"/pins"));
static APPROVAL: OnceLock<Approval>=OnceLock::new();
static REPLACEMENT: OnceLock<Approval>=OnceLock::new();
static REVIEW: OnceLock<&'static Review<'static>>=OnceLock::new();
static VIEW: OnceLock<first_account::View>=OnceLock::new();
static LEASE: Mutex<Option<Lease>>=Mutex::new(None);
static MODE: AtomicUsize=AtomicUsize::new(0);
static FAIL: AtomicUsize=AtomicUsize::new(0);
static HOLDS: AtomicUsize=AtomicUsize::new(0);
static BINDS: AtomicUsize=AtomicUsize::new(0);
static DETACHES: AtomicUsize=AtomicUsize::new(0);
static RELEASES: AtomicUsize=AtomicUsize::new(0);
static OBSERVED: AtomicUsize=AtomicUsize::new(0);

extern "C" {
    fn setup(mode:u32,layout:u32);
    fn publish();
    fn stale(field:u32);
    fn check_done(reads:u32);
    fn worker_context(worker:bool);
    fn try_hold(b:*const Boot)->u64;
    fn r#use(op:u32,b:*const Boot,key:u64,w:*const Identity)->bool;
    fn os_thread_can_park_v1()->bool;
}
fn n(x:u64)->N {N::new(x).unwrap()}
fn layout()->u32 {env!("LAYOUT").parse().unwrap()}
fn mode()->usize {MODE.load(SeqCst)}
fn guard() {assert!(unsafe{os_thread_can_park_v1()})}

fn approval()->Approval {
    use meridian_installed_root::{Volume,Artifact,Deployment};
    let mut version=[0;48]; version[..3].copy_from_slice(b"dev");
    let file=|x| Artifact{bytes:x,sha256:[x as u8;32]};
    let vols=|x| Volume{partuuid:[x;16],fs_uuid:[x+1;16]};
    let delivery=Deployment{version,kernel:file(13),early:file(14),manifest:file(15),
        root:vols(1),home:(layout()==2).then(||vols(3))};
    let mut programs=[[0;32];5];
    for (dst,src) in programs.iter_mut().zip(PINS.chunks_exact(32)) {dst.copy_from_slice(src);}
    let id=logind::Identity{uid:1000,gid:1000,extra:[0;7],umask:0o077,children:false};
    let account=Account{attrs:CATALOGUE,name:Name::parse(b"specimen").unwrap(),claim:n(73),
        revision:n(24),identity:id,home:Home{attrs:DIRECTORY,claim:n(73)}};
    let password=PasswordRef{attrs:CATALOGUE,owner_claim:n(73),revision:n(39)};
    Approval{generation:n(101),delivery,programs,account,password,records_sha256:DIGEST}
}

struct Host;
static BACKEND:Host=Host;
unsafe impl BackendV1 for Host {
    fn active(&self)->Option<&'static Approval> {
        guard();
        match FAIL.load(SeqCst) {
            1=>None,2=>REPLACEMENT.get(),_=>APPROVAL.get()
        }
    }
    fn reserve(&self,s:&Scope,b:&Boot)->Option<N> {
        guard(); assert_eq!(HOLDS.fetch_add(1,SeqCst),0); assert!(VIEW.set(s.view).is_ok());
        assert_eq!((s.generation.get(),s.inventory.get()),(101,12));
        if mode()==51 {return None;}
        let l=Lease{boot:*b,key:n(201),generation:s.generation,worker:Worker::Pending};
        assert!(LEASE.lock().unwrap().replace(l).is_none());
        if mode()==52 {FAIL.store(1,SeqCst);}
        if mode()==53 {FAIL.store(3,SeqCst);}
        if mode()==54 {login_owner::revoke();}
        Some(l.key)
    }
    fn bind(&self,l:&Lease,review:&'static Review<'static>)->bool {
        assert!(REVIEW.set(review).is_ok());
        guard(); assert_eq!(BINDS.fetch_add(1,SeqCst),0);
        let mut lease=LEASE.lock().unwrap();
        assert!(lease.as_ref()==Some(&Lease{worker:Worker::Pending,..*l}));
        if mode()==61 {return false;}
        *lease=Some(*l);
        if mode()==62 {FAIL.store(2,SeqCst);}
        if mode()==63 {FAIL.store(3,SeqCst);}
        if mode()==64 {login_owner::revoke();}
        true
    }
    fn current(&self)->Option<Lease> {
        guard();
        let mut l=(*LEASE.lock().unwrap())?;
        match FAIL.load(SeqCst) {
            3=>l.key=n(202),4=>l.generation=n(102),5=>l.boot.terminal+=1,
            6=>l.worker=Worker::Detached, 7=>return None,
            8=>if let Worker::Bound(ref mut w)=l.worker {w.owner.principal+=1;},
            9=>{FAIL.store(2,SeqCst);},10=>login_owner::revoke(),_=>()
        }
        Some(l)
    }
    fn detach(&self,l:&Lease) {
        guard(); assert_eq!(DETACHES.fetch_add(1,SeqCst),0);
        let mut lease=LEASE.lock().unwrap();
        assert!(lease.as_ref()==Some(l) && matches!(l.worker,Worker::Bound(_)));
        *lease=Some(Lease{worker:Worker::Detached,..*l});
    }
    fn release(&self,l:&Lease) {
        guard(); assert_eq!(RELEASES.fetch_add(1,SeqCst),0);
        assert!(LEASE.lock().unwrap().take().as_ref()==Some(l));
        assert!(!matches!(l.worker,Worker::Bound(_)));
    }
}
#[no_mangle]
unsafe extern "C" fn host_observe(p:*mut u8) {
    assert_eq!(OBSERVED.fetch_add(1,SeqCst),0);
    ptr::copy_nonoverlapping(LOAN.as_ptr(),p,400);
    match mode() {
        42=>FAIL.store(1,SeqCst),43=>FAIL.store(2,SeqCst),
        44=>login_owner::revoke(),45=>stale(4),46=>*p.add(399)^=1,
        _=>()
    }
}
fn identities()->(Boot,Identity) {
    let p=APPROVAL.get().unwrap().programs;
    let epoch=Epoch{view:11,inventory:12};
    let init=Identity{epoch,owner:Owner{pid:1,task:22,space:23,principal:24},uid:996,gid:996,
        digest:Digest(p[2]),generation:15};
    let worker=Identity{epoch,owner:Owner{pid:4,task:32,space:33,principal:34},uid:999,gid:999,
        digest:Digest(p[3]),generation:53};
    let b=Boot{init,root:13,home:if layout()==2 {14} else {0},terminal:1,
        input:17,output:19,error:21,logind:Digest(p[3]),shell:Digest(p[0])};
    (b,worker)
}
fn check(reads:u32,release:usize,detach:usize) {
    unsafe{check_done(reads)}
    assert_eq!(OBSERVED.load(SeqCst),reads as usize);
    assert_eq!(RELEASES.load(SeqCst),release);
    assert_eq!(DETACHES.load(SeqCst),detach);
    assert!(LEASE.lock().unwrap().is_none());
}
fn change(i:&mut Identity,field:usize) {
    match field {
        0=>i.epoch.view+=1,1=>i.epoch.inventory+=1,2=>i.owner.pid=0,3=>i.owner.task=0,
        4=>i.owner.space=0,5=>i.owner.principal=0,6=>i.uid-=1,7=>i.gid-=1,
        8=>i.digest.0[31]^=1,9=>i.generation=0,_=>unreachable!()
    }
}
fn boot_change(b:&mut Boot,field:usize) {
    match field {
        0..=9=>change(&mut b.init,field),10=>b.root+=1,11=>b.home+=1,12=>b.terminal=0,
        13=>b.input=b.output,14=>b.output=b.error,15=>b.error=0,16=>b.logind.0[31]^=1,
        17=>b.shell.0[31]^=1,_=>unreachable!()
    }
}
// A preempted worker may resume with an old borrow after orderly detach.
// It must not reach current/record access, or poison isolated shutdown.
struct Late;
impl login_password::RandomV1 for Late {
    fn fill(&mut self,_:&mut [u8;16])->logind::Result<()> {unreachable!()}
}
impl login_password::installed_v1::LoginV1 for Late {
    fn worker(&self)->logind::Result<Option<N>> {Ok(Some(n(18)))}
    fn ticks(&self)->logind::Result<u64> {unreachable!()}
    fn observe(&self,_:&mut login_password::installed_v1::Loan)->logind::Result<()> {unreachable!()}
    fn current(&self,_:logind::Request)->logind::Result<Option<(Scope,login_password::installed_v1::AttemptId)>> {unreachable!()}
    fn take_once(&mut self,_:&logind::Challenge,_:&mut [u8;256])->logind::Result<Option<usize>> {unreachable!()}
}
unsafe fn late(w:Identity,b:&Boot) {
    use logind::{Binding,Request};
    let service=n(w.generation);
    let binding=Binding{service,terminal:n(b.terminal),view:*VIEW.get().unwrap(),tick_hz:100.try_into().unwrap()};
    let request=Request{service,sequence:n(1)};
    worker_context(true);
    let mut late=Late;
    let review=REVIEW.get().unwrap();
    assert!(review.lookup(binding,request,APPROVAL.get().unwrap().account.name,Some(&mut late)).is_err());
    worker_context(false);
}
unsafe fn run(m:usize) {
    MODE.store(m,SeqCst);
    let mut a=approval();
    match m {
        14=>FAIL.store(1,SeqCst),15=>a.delivery.kernel.sha256[31]^=1,
        16=>a.delivery.early.sha256[0]^=1,17=>a.delivery.manifest.bytes+=1,
        18=>a.delivery.root.fs_uuid[15]^=1,19=>a.delivery.version[0]=0,
        20..=24=>a.programs[m-20][31]^=1,
        25=>a.account.claim=n(72),26=>a.password.owner_claim=n(74),27=>a.records_sha256=[0;32],
        28=>a.account.identity.uid=998,29=>a.records_sha256=[255;32],
        30=>a.password.revision=n(40),31=>a.account.revision=n(25),
        32=>a.account.name=Name::parse(b"other").unwrap(),33=>a.records_sha256[0]^=1,
        _=>()
    }
    assert!(APPROVAL.set(a).is_ok() && REPLACEMENT.set(approval()).is_ok());
    setup(m as u32,layout());
    let registered=register(&BACKEND);
    if matches!(m,1..=7|14..=24) {
        assert!(registered.is_err()); return check(0,0,0);
    }
    assert!(registered.is_ok());
    if m==34 {assert!(register(&BACKEND).is_err());}
    if m==35 {login_owner::revoke();}
    if m==36 {FAIL.store(2,SeqCst);}
    publish();
    let (b,w)=identities(); let none=ptr::null();
    if m==50 {assert_eq!(try_hold(&b),0);assert!(review().is_err());return check(0,0,0);}
    let attempt=review();
    if matches!(m,8..=13|25..=36|42..=46) {
        assert!(attempt.is_err());
        FAIL.store(0,SeqCst);
        assert!(review().is_err() && try_hold(&b)==0);
        return check(matches!(m,11|30..=33|42..=46) as u32,0,0);
    }
    assert!(attempt.is_ok());
    if m==37 {assert!(review().is_err());}
    if m==38 {FAIL.store(2,SeqCst);}
    if m==39 {login_owner::revoke();}
    if m==40 {worker_context(true);}
    if m==41 {stale(1);}
    if (100..=117).contains(&m) {
        let mut bad=b; boot_change(&mut bad,m-100);
        assert_eq!(try_hold(&bad),0); assert_eq!(try_hold(&b),0);
        return check(1,0,0);
    }
    let key=try_hold(&b);
    if matches!(m,37..=41|51..=54) {
        assert_eq!(key,0);
        FAIL.store(0,SeqCst);worker_context(false);
        r#use(4,&b,201,none);r#use(4,&b,201,none);
        assert_eq!(try_hold(&b),0);
        return check(1,(52..=54).contains(&m) as usize,0);
    }
    assert_eq!(key,201); assert!(r#use(2,&b,key,none));
    if m==55 {r#use(4,&b,key,none);return check(1,1,0);}
    if m==56 {assert_eq!(try_hold(&b),0);r#use(4,&b,key,none);return check(1,1,0);}
    if m==57 {assert!(!r#use(2,&b,key,&w));r#use(4,&b,key,none);return check(1,1,0);}
    if (120..=133).contains(&m) {
        let mut bad=w;
        match m {120..=129=>change(&mut bad,m-120),
            130=>bad.owner.pid=b.init.owner.pid,131=>bad.owner.task=b.init.owner.task,
            132=>bad.owner.space=b.init.owner.space,133=>bad.owner.principal=b.init.owner.principal,
            _=>unreachable!()}
        assert!(!r#use(1,&b,key,&bad)); assert!(!r#use(1,&b,key,&w)); r#use(4,&b,key,none);
        return check(1,1,0);
    }
    let bound=r#use(1,&b,key,&w);
    if matches!(m,61..=64) {
        assert!(!bound && !r#use(1,&b,key,&w));
        r#use(4,&b,key,none);r#use(4,&b,key,none);
        return check(1,1,(m!=61) as usize);
    }
    assert!(bound && r#use(2,&b,key,&w));
    worker_context(true);assert!(r#use(2,&b,key,&w));worker_context(false);
    match m {
        0=>{r#use(3,&b,key,&w);assert!(r#use(2,&b,key,none));assert!(!r#use(1,&b,key,&w));},
        65=>{r#use(4,ptr::null(),0,none);},66=>{let mut bad=b;bad.init.owner.pid+=1;r#use(4,&bad,key+1,none);},
        67=>{assert!(!r#use(2,&b,key+1,&w));},68=>{assert!(!r#use(2,&b,key,none));},
        69=>{assert!(!r#use(1,&b,key,&w));},70..=79=>{
            FAIL.store(m-69,SeqCst); assert!(!r#use(2,&b,key,&w)); FAIL.store(0,SeqCst);},
        80..=83=>{stale((m-79) as u32);assert!(!r#use(2,&b,key,&w));},
        84=>login_owner::revoke(),85=>{r#use(3,&b,key+1,&w);assert!(!r#use(2,&b,key,none));},
        86=>{r#use(3,&b,key,&w);assert!(r#use(2,&b,key,none));r#use(4,&b,key,none);},
        87=>{r#use(3,&b,key,&w); assert!(r#use(2,&b,key,none));late(w,&b);
             assert!(r#use(2,&b,key,none),"late review poisoned isolated shutdown"); r#use(4,&b,key,none);},
        140..=157=>{let mut bad=b;boot_change(&mut bad,m-140);assert!(!r#use(2,&bad,key,&w));},
        160..=169=>{let mut bad=w;change(&mut bad,m-160);assert!(!r#use(2,&b,key,&bad));},
        _=>unreachable!()
    }
    assert!(!r#use(2,&b,key,&w));
    r#use(3,&b,key,&w);r#use(4,&b,key,none);r#use(4,&b,key,none);
    assert_eq!(try_hold(&b),0);
    check(1,1,1);
}
fn main() {
    if let Some(m)=std::env::args().nth(1) {
        unsafe{run(m.parse().unwrap())}
        return;
    }
    let mut count=0;
    for m in (0..=46).chain(50..=57).chain(61..=87).chain(100..=117).chain(120..=133)
        .chain(140..=157).chain(160..=169) {
        let s=std::process::Command::new(std::env::current_exe().unwrap()).arg(m.to_string()).status().unwrap();
        assert!(s.success(),"layout={} scenario={}",layout(),m);
        count+=1;
    }
    println!("layout={} {} independent process scenarios passed; synthetic device and session deny; no boot",layout(),count);
}
