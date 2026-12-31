//! Real scheduler and priority policy (host ucontext in place of assembly/IRQ),
//! TTY, credential custody, reader checks, KDF and dedicated verifier.
//! Synthetic storage/identity, supervisor receipt, device and random source.
use login_owner::custody_v1::{session_v1::{self, Permit, SessionV1},verifier_v1 as task};
use login_password::installed_v1::AttemptId;

use login_owner::{review,Approval,BackendV1,Boot,Epoch,Identity,Lease,Owner,Digest,Worker,
    custody_v1::{SourceV1,Window}};
use login_password::installed_v1::{Review,Scope};
use first_account::{Home, Name, CATALOGUE, DIRECTORY};
use logind::{Account,PasswordRef,Binding,Request,Verification,Challenge};
use std::{num::NonZeroU64 as N, sync::{Mutex,OnceLock,atomic::{AtomicUsize,Ordering::SeqCst}},
          ptr,io::Read};
#[no_mangle]
static os_installed_root_slot_v1:[u8;256]=*include_bytes!(concat!(env!("DATA"),"/root",env!("LAYOUT")));
static PINS:[u8;160]=*include_bytes!(concat!(env!("DATA"),"/pins"));
static APPROVAL: OnceLock<Approval>=OnceLock::new();
static VIEW: OnceLock<first_account::View>=OnceLock::new();
static LEASE: Mutex<Option<Lease>>=Mutex::new(None);
static DISK: Mutex<[u8;400]>=Mutex::new([0;400]);
static WINDOW: Mutex<Option<Window>>=Mutex::new(None);
static KDFS: AtomicUsize=AtomicUsize::new(0);
static OBSERVED: AtomicUsize=AtomicUsize::new(0);
static WITHDRAW: AtomicUsize=AtomicUsize::new(0);
extern "C" {
    fn setup(mode:u32,layout:u32);
    fn ordinary();
    fn shell_poll();
    fn reserve_service_pids();
    fn healthy()->bool;
    fn check_ledger(success:bool);
    fn os_process_login_publish_v1(claim:*const u8)->bool;
    fn exit_shell();

    fn console_mode()->u32;

    fn os_thread_yield();
    fn host_join_denied(id:u64);
    fn host_attest();
    fn host_drained(id:u64);
    fn drawn()->u32;
    fn no_ready();
    fn os_installed_verifier_poll_v1(group_ready:bool)->bool;
    fn publish();
    fn check_done(reads:u32);
    fn os_thread_can_park_v1()->bool;
    fn clock_at(n:u64);
    fn context(t:u64);
    fn unguarded();
    fn bind_device(b:&Boot,w:&Identity);
    fn begin()->bool;
    fn capture(request:u64,deadline:u64)->u32;
    fn submit(request:u64)->bool;
    fn feed(c:u32);
    fn cancel(request:u64);
    fn finish(b:&Boot,w:&Identity);
    fn __real_mrd_login_pbkdf2_sha256_v1(p:*const u8,len:usize,salt:*const u8,n:usize,
        rounds:u64,out:*mut u8,bytes:usize);
}
fn n(x:u64)->N {N::new(x).unwrap()}
fn layout()->u32 {env!("LAYOUT").parse().unwrap()}
fn guard() {assert!(unsafe{os_thread_can_park_v1()})}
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
    unguarded();host_attest();
    assert!((15..=256).contains(&len) && n==152 && rounds==600000 && bytes==32);
    assert!(KDFS.fetch_add(1,SeqCst)<2);
    __real_mrd_login_pbkdf2_sha256_v1(p,len,salt,n,rounds,out,bytes);
}
struct Host;
static BACKEND:Host=Host;
unsafe impl BackendV1 for Host {
    fn active(&self)->Option<&'static Approval> {
        guard();
        APPROVAL.get()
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
        guard();*LEASE.lock().unwrap()
    }
    fn detach(&self,l:&Lease) {
        guard();
        let mut lease=LEASE.lock().unwrap();
        assert!(lease.as_ref()==Some(l));
        *lease=Some(Lease{worker:Worker::Detached,..*l});
        *WINDOW.lock().unwrap()=None;
    }
    fn release(&self,l:&Lease) {
        guard();
        assert!(LEASE.lock().unwrap().take().as_ref()==Some(l));
    }
}
unsafe impl SourceV1 for Host {
    fn window(&self)->Option<Window> {
        guard();
        *WINDOW.lock().unwrap()
    }
    fn withdraw(&self,r:Request) {
        guard();
        assert_eq!(r.service.get(),53);
        assert_eq!(WITHDRAW.fetch_add(1,SeqCst),r.sequence.get() as usize-1);
        *AUTH.lock().unwrap()=None;
    }
}
fn window(w:Option<Window>){*WINDOW.lock().unwrap()=w;}
fn withdraws()->usize {WITHDRAW.load(SeqCst)}
fn count()->usize {KDFS.load(SeqCst)}
unsafe fn finish_test(b:&Boot,w:&Identity){
    context(17);cancel(1);cancel(1);finish(b,w);
    check_done(OBSERVED.load(SeqCst) as u32);
    assert!(LEASE.lock().unwrap().is_none());
}
unsafe fn input(secret:&[u8]){
    for &v in b"specimen" {feed(v.into());}feed(13);
    for &v in secret {feed(v.into());}feed(13);
}
unsafe fn run(m:usize,secret:&[u8]) {
    setup(m as u32,layout());
    if m==340 { return ordinary(); }
    session_v1::register(&BACKEND).unwrap();
    publish();review().unwrap();
    let (b,w)=identities();bind_device(&b,&w);reserve_service_pids();
    let p=APPROVAL.get().unwrap();
    let binding=Binding{service:n(w.generation),terminal:n(41),view:*VIEW.get().unwrap(),
        tick_hz:100.try_into().unwrap()};
    let req=Request{service:binding.service,sequence:n(1)};
    let c=Challenge{request:req,deadline:3100,account:p.account,password:p.password};
    window(Some(Window::Collect(binding)));
    assert!(begin());
    input(secret);
    let id=task::reserve(req,3100).unwrap();
    assert_eq!(id.worker,n(33));
    host_join_denied(id.worker.get());
    assert!(task::reserve(req,3100).is_err());
    window(Some(Window::Reserved(id)));
    assert_eq!(capture(1,3100),8);
    assert!(submit(1));
    task::submit(id,c).unwrap();
    assert!(matches!(task::take(id),Ok(Verification::Pending)));
    for _ in 0..15 {
        os_thread_yield();
        if os_installed_verifier_poll_v1(true) {break;}
    }
    host_drained(id.worker.get());
    ledger_test(m,id,c);
    finish_test(&b,&w);
}
fn main() {
    let args:Vec<String>=std::env::args().collect();
    let m:usize=args[1].parse().unwrap();assert!((300..=345).contains(&m));
    assert_eq!(args[2],env!("LAYOUT"));
    let size:usize=args[3].parse().unwrap();
    let mut input=std::io::stdin().lock();
    let mut digest=[0;32];let mut secret=[0;256];
    input.read_exact(&mut digest).unwrap();input.read_exact(&mut *DISK.lock().unwrap()).unwrap();
    input.read_exact(&mut secret[..size]).unwrap();
    assert!(APPROVAL.set(approval(digest)).is_ok());
    unsafe {run(m,&secret[..size]);ptr::write_volatile(&mut secret,[0;256]);}
}

static AUTH: Mutex<Option<AttemptId>>=Mutex::new(None);
static RULE: AtomicUsize=AtomicUsize::new(0);
unsafe impl SessionV1 for Host {
    fn permit(&self)->Option<Permit> {
        guard();
        let id=(*AUTH.lock().unwrap())?;
        if RULE.load(SeqCst)!=0 {return None;}
        Some(Permit{approval:APPROVAL.get()?,key:n(201),attempt:id,
            shell:Digest(APPROVAL.get()?.programs[0]),session:n(700+id.request.sequence.get())})
    }
}
#[no_mangle]
unsafe extern "C" fn session_edge(m:u32) {
    guard();
    match m {
        341=>clock_at(3100),
        342=>RULE.store(1,SeqCst),
        343=>window(None),
        _=>()
    }
}
unsafe fn ledger_test(m:usize,id:AttemptId,c:Challenge){
    assert_eq!(drawn(),1);
    assert_eq!(count(),1);
    assert_eq!(OBSERVED.load(SeqCst),4);
    assert!(session_v1::publish(id).is_err());
    assert!(matches!(task::take(id),Ok(Verification::Checked)));
    *AUTH.lock().unwrap()=Some(id);
    session_v1::redeem(id,&c).unwrap();
    assert!(session_v1::redeem(id,&c).is_err());
    shell_poll(); // Ordinary asynchronous poll must not consume this offer.
    assert!(!os_process_login_publish_v1(ptr::null()));
    assert!(!healthy());
    context(32);assert!(session_v1::publish(id).is_err());context(17);
    let mut wrong=id;wrong.worker=n(34);
    assert!(session_v1::publish(wrong).is_err());
    task::cancel(wrong);
    assert_eq!(withdraws(),0);
    match m {
        314=>clock_at(3100),
        334=>{assert!(os_installed_verifier_poll_v1(false));},
        335=>{clock_at(3100);assert!(os_installed_verifier_poll_v1(true));},
        336=>no_ready(),
        _=>()
    }
    let answer=session_v1::publish(id);
    assert!(session_v1::publish(id).is_err());
    let success=matches!(m,300|319|331..=333);
    if success {
        let s=answer.unwrap();
        assert!(s.request==id.request && s.id==n(701) && s.view==n(11) && s.identity==c.account.identity);
        assert!(healthy());
        task::cancel(wrong);
        assert!(session_v1::publish(wrong).is_err());
        assert!(healthy());
        clock_at(5000);
        assert!(healthy());
        assert_eq!(withdraws(),0);
        match m {
            331=>{assert!(os_installed_verifier_poll_v1(false));},
            332=>RULE.store(1,SeqCst),
            333=>exit_shell(),
            _=>{task::cancel(id);task::cancel(id);}
        }
    } else {assert!(answer.is_err());}
    assert!(!healthy());
    assert!(session_v1::publish(id).is_err());
    assert_eq!(withdraws(),1);
    assert_eq!(console_mode(),0);
    check_ledger(success);
}
