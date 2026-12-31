//! Synthetic scheduler, device, account, VFS and policy. Real preflight,
//! protected console, TTY parser, Vault, Review, comparison and KDF.
//! No live deployment, actual service supervision, session or disk.
use login_owner::{review,Approval,BackendV1,Boot,Epoch,Identity,Lease,Owner,Digest,Worker,
    custody_v1::{self as vault,SourceV1,Window}};
use login_password::installed_v1::{Review,Scope,Loan,AttemptId};
use first_account::{Home, Name, CATALOGUE, DIRECTORY};
use logind::{Account,PasswordRef,Binding,Request,Verification,Challenge,Result,Unavailable};
use std::{num::NonZeroU64 as N, sync::{Mutex,OnceLock,atomic::{AtomicUsize,Ordering::SeqCst}},
          ptr,io::Read};
#[no_mangle]
static os_installed_root_slot_v1:[u8;256]=*include_bytes!(concat!(env!("DATA"),"/root",env!("LAYOUT")));
static PINS:[u8;160]=*include_bytes!(concat!(env!("DATA"),"/pins"));
static APPROVAL: OnceLock<Approval>=OnceLock::new();
static REPLACEMENT: OnceLock<Approval>=OnceLock::new();
static VIEW: OnceLock<first_account::View>=OnceLock::new();
static LEASE: Mutex<Option<Lease>>=Mutex::new(None);
static DISK: Mutex<[u8;400]>=Mutex::new([0;400]);
static WINDOW: Mutex<Option<Window>>=Mutex::new(None);
static JOB: Mutex<Option<AttemptId>>=Mutex::new(None);
static MODE: AtomicUsize=AtomicUsize::new(0);
static FAIL: AtomicUsize=AtomicUsize::new(0);
static DRAWS: AtomicUsize=AtomicUsize::new(0);
static KDFS: AtomicUsize=AtomicUsize::new(0);
static OBSERVED: AtomicUsize=AtomicUsize::new(0);
static WITHDRAW: AtomicUsize=AtomicUsize::new(0);
static TRIGGER: AtomicUsize=AtomicUsize::new(0);
static PREEMPT: AtomicUsize=AtomicUsize::new(0);
extern "C" {
    fn setup(mode:u32,layout:u32);
    fn publish();
    fn stale(field:u32);
    fn check_done(reads:u32);
    fn os_thread_can_park_v1()->bool;
    fn os_thread_current_v1()->u64;
    fn clock_at(n:u64);
    fn lose(n:u32);
    fn context(t:u64);
    fn unguarded();
    fn nested(b:bool);
    fn bind_device(b:&Boot,w:&Identity);
    fn begin()->bool;
    fn capture(request:u64,deadline:u64)->u32;
    fn submit(request:u64)->bool;
    fn feed(c:u32);
    fn poll_empty();
    fn cancel(request:u64);
    fn claim(request:u64,deadline:u64)->bool;
    fn detach_provider(b:&Boot,w:&Identity);
    fn finish(b:&Boot,w:&Identity);
    fn callback(op:u32,request:u64,deadline:u64);
    fn __real_mrd_login_pbkdf2_sha256_v1(p:*const u8,len:usize,salt:*const u8,n:usize,
        rounds:u64,out:*mut u8,bytes:usize);
}
fn n(x:u64)->N {N::new(x).unwrap()}
fn layout()->u32 {env!("LAYOUT").parse().unwrap()}
fn mode()->usize {MODE.load(SeqCst)}
fn guard() {assert!(unsafe{os_thread_can_park_v1()})}
fn stage(value:u8) {
    #[cfg(probe)]assert_eq!(vault::stage(),value);
    #[cfg(not(probe))]let _=value;
}
#[no_mangle]
extern "C" fn before_release() {
    #[cfg(probe)]
    if PREEMPT.load(SeqCst)==1 {
        guard();
        stage(0);
        if matches!(mode(),160..=162) {assert!(vault::failed_copy_clean());}
        PREEMPT.store(2,SeqCst);
    }
}
fn approval(digest:[u8;32])->Approval {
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
    Approval{generation:n(101),delivery,programs,account,password,records_sha256:digest}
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
#[no_mangle]
unsafe extern "C" fn host_observe(p:*mut u8) {
    OBSERVED.fetch_add(1,SeqCst);
    ptr::copy_nonoverlapping(DISK.lock().unwrap().as_ptr(),p,400);
}
#[no_mangle]
unsafe extern "C" fn __wrap_mrd_login_pbkdf2_sha256_v1(p:*const u8,len:usize,salt:*const u8,n:usize,
        rounds:u64,out:*mut u8,bytes:usize) {
    unguarded();assert_eq!(os_thread_current_v1(),18);stage(4);
    assert!((15..=256).contains(&len) && n==152 && rounds==600000 && bytes==32);
    assert_eq!(KDFS.fetch_add(1,SeqCst),0);
    __real_mrd_login_pbkdf2_sha256_v1(p,len,salt,n,rounds,out,bytes);
    match mode() {
        40=>clock_at(3100),41=>login_owner::revoke(),42=>DISK.lock().unwrap()[399]^=1,
        43=>{*WINDOW.lock().unwrap()=None;},44=>FAIL.store(1,SeqCst),
        45=>{*JOB.lock().unwrap()=None;},46=>clock_at(99),
        _=>()
    }
}
struct Host;
static BACKEND:Host=Host;
unsafe impl BackendV1 for Host {
    fn active(&self)->Option<&'static Approval> {
        guard();
        match FAIL.load(SeqCst) {1=>None,2=>REPLACEMENT.get(),_=>APPROVAL.get()}
    }
    fn reserve(&self,s:&Scope,b:&Boot)->Option<N> {
        guard(); assert!(VIEW.set(s.view).is_ok());
        let l=Lease{boot:*b,key:n(201),generation:s.generation,worker:Worker::Pending};
        assert!(LEASE.lock().unwrap().replace(l).is_none());
        Some(l.key)
    }
    fn bind(&self,l:&Lease,_:&'static Review<'static>)->bool {
        guard();let mut lease=LEASE.lock().unwrap();
        assert!(lease.as_ref()==Some(&Lease{worker:Worker::Pending,..*l}));
        *lease=Some(*l);true
    }
    fn current(&self)->Option<Lease> {
        guard();let mut l=(*LEASE.lock().unwrap())?;
        match FAIL.load(SeqCst) {
            3=>l.key=n(202),4=>l.generation=n(102),5=>l.boot.terminal+=1,
            6=>l.worker=Worker::Detached,7=>return None,8=>l.boot.input+=1,9=>l.boot.output+=1,
            10=>l.boot.error+=1,11=>l.boot.init.owner.principal+=1,12=>l.boot.shell.0[31]^=1,
            13=>if let Worker::Bound(ref mut w)=l.worker {w.owner.space+=1;},
            _=>()
        }
        Some(l)
    }
    fn detach(&self,l:&Lease) {
        guard();stage(0);
        let mut lease=LEASE.lock().unwrap();
        assert!(lease.as_ref()==Some(l));
        *lease=Some(Lease{worker:Worker::Detached,..*l});
        *WINDOW.lock().unwrap()=None;
        *JOB.lock().unwrap()=None;
    }
    fn release(&self,l:&Lease) {
        guard();stage(0);
        assert!(LEASE.lock().unwrap().take().as_ref()==Some(l));
    }
}
unsafe impl SourceV1 for Host {
    fn window(&self)->Option<Window> {
        guard();
        #[cfg(probe)]{
            let after=match mode(){160..=162=>4,163..=165=>2,_=>99};
            if vault::stage()==after && TRIGGER.fetch_add(1,SeqCst)==0 {
                PREEMPT.store(1,SeqCst);
                match mode() {
                    160|163=>unsafe{clock_at(3100)},
                    161|164=>login_owner::revoke(),
                    162|165=>return None,
                    _=>unreachable!()
                }
            }
        }
        *WINDOW.lock().unwrap()
    }
    fn withdraw(&self,r:Request) {
        guard();stage(0);
        assert_eq!(r.service.get(),53);
        assert_eq!(WITHDRAW.fetch_add(1,SeqCst),0);
    }
    fn verifier(&self)->Option<AttemptId> {
        unsafe {unguarded();}
        assert!(!matches!(unsafe{os_thread_current_v1()},17|22|32));
        *JOB.lock().unwrap()
    }
    fn observe(&self,id:&AttemptId,l:&mut Loan)->Result<()> {
        unsafe {unguarded();assert_eq!(os_thread_current_v1(),18);}
        assert!(JOB.lock().unwrap().as_ref()==Some(id));
        if mode()==37 {return Err(Unavailable);}
        if mode()==38 {return Ok(());}
        unsafe{context(17);}
        let result=l.read();
        unsafe{context(18);}
        if mode()==36 {login_owner::revoke();}
        if mode()==39 {unsafe{clock_at(3100);}}
        result
    }
    fn draw(&self,id:&AttemptId,out:&mut [u8;16])->Result<()> {
        unsafe {unguarded();assert_eq!(os_thread_current_v1(),18);}
        assert!(JOB.lock().unwrap().as_ref()==Some(id));
        stage(3);
        assert_eq!(DRAWS.fetch_add(1,SeqCst),0);
        match mode() {
            31=>return Err(Unavailable),32=>return Ok(()),33=>login_owner::revoke(),
            34=>unsafe{clock_at(3100)},35=>{*JOB.lock().unwrap()=None;},
            _=>()
        }
        std::fs::File::open("/dev/urandom").unwrap().read_exact(out).unwrap();
        Ok(())
    }
}
fn window(w:Option<Window>){*WINDOW.lock().unwrap()=w;}
fn reserve(id:AttemptId) {window(Some(Window::Reserved(id)));*JOB.lock().unwrap()=Some(id);}
fn checked(c:&Challenge)->bool{matches!(vault::verify(c),Ok(Verification::Checked))}
fn withdraws()->usize {WITHDRAW.load(SeqCst)}
fn count()->usize {KDFS.load(SeqCst)}
unsafe fn finish_test(b:&Boot,w:&Identity){
    context(17);cancel(1);cancel(1);finish(b,w);stage(0);
    check_done(OBSERVED.load(SeqCst) as u32);
    assert!(LEASE.lock().unwrap().is_none());
}
unsafe fn input(m:usize,secret:&[u8]){
    let name=if m==4{b"mismatch"}else{b"specimen"};
    for &v in name {feed(v.into());}feed(13);
    if m==9 {feed(33);feed(21);feed(33);feed(8);}
    for (i,&v) in secret.iter().enumerate() {
        if m==8 && i==14{break;}
        feed(if m==3 && i==0 {33}else{v.into()});
    }
    if m==7 {feed(33);}else{feed(13);}
}
unsafe fn run(m:usize,secret:&[u8]) {
    setup(m as u32,layout());
    let r=vault::register(&BACKEND);
    if matches!(m,80..=82) {assert!(r.is_err());stage(0);return;}
    r.unwrap();
    if m==83 {assert!(vault::register(&BACKEND).is_err());return;}
    publish();review().unwrap();
    let (b,w)=identities();bind_device(&b,&w);
    let p=APPROVAL.get().unwrap();
    let binding=Binding{service:n(w.generation),terminal:n(41),view:*VIEW.get().unwrap(),
        tick_hz:100.try_into().unwrap()};
    let id=AttemptId{binding,request:Request{service:binding.service,sequence:n(1)},
        worker:n(18),deadline:3100};
    let c=Challenge{request:id.request,deadline:id.deadline,account:p.account,password:p.password};
    if m==10 {assert!(!begin());return finish_test(&b,&w);}
    let mut initial=binding;
    match m {
        11=>initial.terminal=n(1),12=>initial.terminal=n(201),13=>initial.terminal=n(53),
        14=>initial.service=n(54),15=>initial.tick_hz=99.try_into().unwrap(),
        16=>initial.view.root.volume.fs_uuid[15]^=1,_=>()
    }
    window(Some(Window::Collect(initial)));
    if (11..=16).contains(&m) {assert!(!begin());return finish_test(&b,&w);}
    assert!(begin());
    if m==9 {
        reserve(id);
        assert_eq!(capture(1,3100),0);
        assert_eq!(withdraws(),0);
        window(Some(Window::Collect(binding)));
    }
    input(m,secret);
    if m==7||m==8 {assert!(!submit(1));stage(0);return finish_test(&b,&w);}
    // os_console_capture first calls vault.current with a *zero* request,
    // then again with the real captured one. Both must see the same Window.
    let mut pending=id;
    match m {
        17=>pending.deadline=100,18=>pending.deadline=3101,19=>pending.deadline=u64::MAX,
        20=>pending.deadline=3099,21=>pending.request.sequence=n(2),
        22=>pending.binding.terminal=n(42),23=>pending.worker=n(32),
        _=>()
    }
    reserve(pending);
    if (17..=23).contains(&m) {
        assert_eq!(capture(1,3100),u32::MAX);
        assert!(!submit(1));stage(0);return finish_test(&b,&w);
    }
    assert_eq!(capture(1,3100),8);stage(1);
    if m==5 {assert!(!submit(2));stage(1);}
    if m==6 {cancel(1);cancel(1);assert_eq!(withdraws(),1);stage(0);return finish_test(&b,&w);}
    if (140..=151).contains(&m) {
        callback((m-138) as u32,1,3100);
        stage(0);assert_eq!(withdraws(),1);assert!(!submit(1));
        return finish_test(&b,&w);
    }
    if m==152 {callback(0,1,3100);stage(0);assert!(!submit(1));return finish_test(&b,&w);}
    if m==4||matches!(m,163..=165){
        assert!(!submit(1));stage(0);assert!(!submit(1));
        if m>=163 {assert_eq!(PREEMPT.load(SeqCst),2);}
        return finish_test(&b,&w);
    }
    assert!(submit(1));stage(2);assert!(!submit(1));poll_empty();stage(2);
    if (100..=129).contains(&m) {
        callback((m-80) as u32,1,3100);
        assert_eq!(withdraws(),0);stage(2);return finish_test(&b,&w);
    }
    match m {
        24=>{cancel(1);stage(0);assert_eq!(withdraws(),1);},
        25=>{detach_provider(&b,&w);stage(0);},
        26=>{login_owner::revoke();stage(0);},
        27=>{callback(1,1,3100);assert_eq!(withdraws(),1);stage(0);},
        28=>{clock_at(3100);poll_empty();stage(0);},
        29=>{clock_at(99);poll_empty();stage(0);},
        30=>{clock_at(u64::MAX);poll_empty();stage(0);},
        47..=59=>FAIL.store(m-46,SeqCst),
        60..=63=>{stale((m-59) as u32);poll_empty();stage(0);},
        64=>{lose(1);poll_empty();stage(0);},
        65=>{lose(2);poll_empty();stage(0);},
        70=>{lose(4);poll_empty();stage(0);},
        71=>{window(None);poll_empty();stage(0);},
        72=>{window(Some(Window::Collect(binding)));poll_empty();stage(0);},
        73=>{window(Some(Window::Reserved(AttemptId{worker:n(21),..id})));poll_empty();stage(0);},
        74=>{clock_at(3099);},
        _=>()
    }
    context(18);
    // A malformed challenge from the assigned job burns exactly its
    // own input. An unrelated task or stale job cannot do so.
    if (170..=177).contains(&m) {
        let mut bad=c;
        match m {
            170=>bad.request.service=n(99),171=>bad.request.sequence=n(2),
            172=>bad.account.revision=n(77),173=>bad.password.revision=n(88),
            174=>bad.deadline+=1,175=>bad.password.owner_claim=n(91),
            176=>bad.account.identity.uid+=1,177=>bad.account.name=Name::parse(b"mismatch").unwrap(),
            _=>unreachable!()
        }
        assert!(!checked(&bad));stage(0);assert_eq!(withdraws(),1);
        assert!(!checked(&c));assert_eq!(count(),0);
        return finish_test(&b,&w);
    }
    if (178..=187).contains(&m) {
        let mut other=id;
        match m {
            178=>context(17),179=>context(32),180=>context(19),
            181=>nested(true),
            182=>{other.request.sequence=n(2);*JOB.lock().unwrap()=Some(other);},
            183=>{other.binding.terminal=n(42);*JOB.lock().unwrap()=Some(other);},
            184=>{other.worker=n(19);*JOB.lock().unwrap()=Some(other);},
            185=>{*JOB.lock().unwrap()=None;},
            186=>lose(3),
            187=>{other.deadline+=1;*JOB.lock().unwrap()=Some(other);},
            _=>unreachable!()
        }
        assert!(!checked(&c));stage(2);assert_eq!(withdraws(),0);
        if m==181 {nested(false);}
        context(18);lose(0);*JOB.lock().unwrap()=Some(id);
        assert_eq!(count(),0);assert!(checked(&c));stage(5);assert_eq!(count(),1);
        assert!(!checked(&c));stage(0);assert_eq!(count(),1);assert_eq!(withdraws(),1);
        return finish_test(&b,&w);
    }
    if m==188 {
        assert!(checked(&c));stage(5);clock_at(3100);context(17);
        assert!(!claim(1,3100));assert_eq!(withdraws(),1);stage(0);
        return finish_test(&b,&w);
    }
    let ok=checked(&c);
    if matches!(m,0|1|2|5|9|74) {
        assert!(ok);stage(5);assert_eq!(count(),1);
        assert_eq!(OBSERVED.load(SeqCst),4);assert_eq!(DRAWS.load(SeqCst),1);
        context(17);
        assert!(!claim(1,3100));stage(0);assert_eq!(withdraws(),1);
        context(18);
    } else {
        assert!(!ok);stage(0);
        if matches!(m,160..=162){assert_eq!(PREEMPT.load(SeqCst),2);}
        assert_eq!(count(),if m==3||(40..=46).contains(&m){1}else{0});
    }
    let before=count();
    assert!(!checked(&c));assert_eq!(count(),before);stage(0);
    finish_test(&b,&w);
}
fn main() {
    let args:Vec<String>=std::env::args().collect();
    let m:usize=args[1].parse().unwrap();MODE.store(m,SeqCst);
    assert_eq!(args[2],env!("LAYOUT"));
    let size:usize=args[3].parse().unwrap();
    let mut input=std::io::stdin().lock();
    let mut digest=[0;32];let mut secret=[0;256];
    input.read_exact(&mut digest).unwrap();input.read_exact(&mut *DISK.lock().unwrap()).unwrap();
    input.read_exact(&mut secret[..size]).unwrap();
    assert!(APPROVAL.set(approval(digest)).is_ok() && REPLACEMENT.set(approval(digest)).is_ok());
    unsafe {run(m,&secret[..size]);ptr::write_volatile(&mut secret,[0;256]);}
    let _=&TRIGGER;
}
