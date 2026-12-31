//! Only fresh synthetic host fixtures. No real worker, eligible guest, disk or grant.
use std::cell::{Cell, RefCell};
use std::io::Read;
use std::num::{NonZeroU64 as Serial, NonZeroU32};
use std::sync::{Mutex, atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}};
use first_account::{Deployment, Home, HomeLocation, Mount, Name, Record, View, Volume, CATALOGUE, DIRECTORY};
use login_password::installed_v1::{preflight, AttemptId, Loan, LoginV1, OwnerV1, Scope};
use login_password::{RandomV1, MAX_BYTES, RANDOM_BYTES};
use logind::{Account, Binding, Challenge, Identity, Lookup, PasswordRef, Request, Result, Unavailable, Verification};

fn nz(n: u64) -> Serial { Serial::new(n).unwrap() }
extern "C" {
    fn host_setup(n: u32);
    fn host_done();
    fn libcperciva_SHA256_Buf(bytes: *const u8, n: usize, digest: *mut u8);
    #[cfg(observed)] fn observe_next_kdf();
    fn __real_mrd_login_pbkdf2_sha256_v1(password: *const u8, length: usize,
        salt: *const u8, salt_length: usize, rounds: u64, out: *mut u8, size: usize);
}
thread_local! { static DISK: RefCell<[u8;400]> = const { RefCell::new([0;400]) }; }
static WITHDRAWN: AtomicBool = AtomicBool::new(false);
static DURING: AtomicBool = AtomicBool::new(false);
static KDF: AtomicUsize = AtomicUsize::new(0);
static SUPPLIED: AtomicUsize = AtomicUsize::new(0);
static CASES: AtomicUsize = AtomicUsize::new(0);

#[no_mangle]
unsafe extern "C" fn host_supply(dst: *mut u8) -> bool {
    SUPPLIED.fetch_add(1, SeqCst);
    DISK.with(|d| std::ptr::copy_nonoverlapping(d.borrow().as_ptr(), dst, 400));
    true
}
#[no_mangle]
extern "C" fn host_revoke() { WITHDRAWN.store(true, SeqCst); }
#[no_mangle]
unsafe extern "C" fn __wrap_mrd_login_pbkdf2_sha256_v1(password: *const u8, length: usize,
        salt: *const u8, salt_length: usize, rounds: u64, out: *mut u8, size: usize) {
    assert_eq!((length, salt_length, rounds, size), (32,152,600000,32));
    assert!(!WITHDRAWN.load(SeqCst));
    KDF.fetch_add(1,SeqCst);
    #[cfg(observed)] if DURING.load(SeqCst) { observe_next_kdf(); }
    __real_mrd_login_pbkdf2_sha256_v1(password,length,salt,salt_length,rounds,out,size);
    assert_eq!(DURING.load(SeqCst),WITHDRAWN.load(SeqCst));
}

struct Data {
    secret: [u8;32], slot: [u8;400], expected: Deployment,
    scope: Scope, id: AttemptId, ch: Challenge,
}
impl Data {
    fn new(layout: u8) -> Self {
        let mut secret=[0;32]; let mut pin=[0;32]; let mut slot=[0;400];
        let mut input=std::io::stdin().lock();
        for b in [&mut secret[..], &mut pin, &mut slot] { input.read_exact(b).unwrap(); }
        let root = Volume { partuuid:[1;16], fs_uuid:[2;16] };
        let home = (layout==2).then_some(Volume { partuuid:[3;16], fs_uuid:[4;16] });
        let expected = Deployment { root, home };
        let mount = |volume, n| Mount{ volume, view_generation:nz(1), mount_generation:nz(n) };
        let view = View { root:mount(root,3), home:home.map_or(HomeLocation::InRoot,
                            |h| HomeLocation::Mounted(mount(h,4))) };
        let claim=nz(151);
        let name=Name::parse(b"guest_demo").unwrap();
        let account=Account { attrs:CATALOGUE, name, claim, revision:nz(7),
            identity:Identity {uid:1000,gid:1000,extra:[0;7],umask:0o077,children:false},
            home:Home{attrs:DIRECTORY,claim} };
        let password=PasswordRef {attrs:CATALOGUE,owner_claim:claim,revision:nz(9)};
        let scope=Scope{generation:nz(51),view,inventory:nz(2),account,password,records_sha256:pin};
        let request=Request{service:nz(52),sequence:nz(53)};
        let binding=Binding{service:request.service,terminal:nz(54),view,
            tick_hz:NonZeroU32::new(100).unwrap()};
        let id=AttemptId{binding,request,deadline:3001,worker:nz(58)};
        let ch=Challenge{request,account,password,deadline:id.deadline};
        // Independent Python fixture, the real first-account encoder, and the
        // unchanged private kernel MFAC+MLPV parser must agree in both layouts.
        assert!(slot[96..216]==Record::reservation(expected,view,name,claim).unwrap().bytes);
        let mut signed=[0;256]; signed[15]=layout; signed[192..].copy_from_slice(&slot[32..96]);
        assert!(kernel_identity::probe((&slot[96..]).try_into().unwrap(),&signed));
        let mut bad=slot; bad[102]=0;
        assert!(!kernel_identity::probe((&bad[96..]).try_into().unwrap(),&signed));
        Self { secret, slot, expected, scope, id, ch }
    }
}
struct Authority(Mutex<Option<Scope>>);
impl OwnerV1 for Authority {
    fn enabled(&self) -> Result<Option<Scope>> {
        if WITHDRAWN.load(SeqCst) {return Ok(None);}
        Ok(*self.0.lock().unwrap())
    }
}
#[derive(Clone,Copy,Eq,PartialEq)]
enum Fault { None, NoRead, Twice, RevokeRead, RevokeDraw, ZeroDraw, RevokeTake, GuardDraw,
             WrongSecret, ChangeFinal, LoseFinal, ExpireTake, RollbackTake, Short, NoDraw, LostWorker }
struct System<'a> {
    d: &'a Data, authority: Authority, current: Cell<Option<Scope>>, bound: Cell<AttemptId>,
    active: Cell<Option<Serial>>, time: Cell<u64>, fault: Cell<Fault>, revoke_at: Cell<usize>,
    worker_calls: Cell<usize>, taken: Cell<bool>, draws: Cell<usize>, take_calls: Cell<usize>,
}
impl<'a> System<'a> {
    fn new(d:&'a Data) -> Self {
        DISK.with(|s| *s.borrow_mut()=d.slot);
        WITHDRAWN.store(false,SeqCst); DURING.store(false,SeqCst);
        unsafe {host_setup(0)};
        Self { d, authority:Authority(Mutex::new(Some(d.scope))),current:Cell::new(Some(d.scope)),
            bound:Cell::new(d.id),active:Cell::new(Some(d.id.worker)),time:Cell::new(2),fault:Cell::new(Fault::None),
            worker_calls:Cell::new(0),revoke_at:Cell::new(0),taken:Cell::new(false),draws:Cell::new(0),
            take_calls:Cell::new(0) }
    }
    fn review(&self) -> login_password::installed_v1::Review<'_> {
        preflight(self.d.expected,Some(&self.authority)).unwrap()
    }
}
struct W<'a>(&'a System<'a>);
impl RandomV1 for W<'_> {
    fn fill(&mut self, out:&mut [u8;RANDOM_BYTES]) -> Result<()> {
        let s=self.0; s.draws.set(s.draws.get()+1);
        match s.fault.get() {
            Fault::RevokeDraw => host_revoke(),
            Fault::ZeroDraw => return Ok(()),
            Fault::NoDraw => return Err(Unavailable),
            Fault::GuardDraw => s.active.set(None),
            _=>{}
        }
        std::fs::File::open("/dev/urandom").unwrap().read_exact(out).unwrap();
        Ok(())
    }
}
impl LoginV1 for W<'_> {
    fn worker(&self) -> Result<Option<Serial>> {
        let s=self.0; s.worker_calls.set(s.worker_calls.get()+1);
        if s.worker_calls.get()==s.revoke_at.get() {host_revoke();}
        Ok(s.active.get())
    }
    fn current(&self, req:Request) -> Result<Option<(Scope,AttemptId)>> {
        let s=self.0;
        if req!=s.d.ch.request { return Ok(None); }
        Ok(s.current.get().map(|scope|(scope,s.bound.get())))
    }
    fn ticks(&self) -> Result<u64> { Ok(self.0.time.get()) }
    fn observe(&self, loan:&mut Loan) -> Result<()> {
        let s=self.0;
        match s.fault.get() {
            Fault::NoRead=>return Ok(()),
            Fault::Twice=>{loan.read()?;assert!(loan.read().is_err());return Ok(());},
            Fault::ChangeFinal if s.taken.get()=>DISK.with(|d|d.borrow_mut()[399]^=1),
            Fault::LoseFinal if s.taken.get()=>return Err(Unavailable),
            _ => {}
        }
        loan.read()?;
        if s.fault.get()==Fault::RevokeRead {host_revoke();}
        Ok(())
    }
    fn take_once(&mut self, ch:&Challenge, out:&mut [u8;MAX_BYTES]) -> Result<Option<usize>> {
        let s=self.0; s.take_calls.set(s.take_calls.get()+1);
        if ch!=&s.d.ch || s.taken.replace(true) {return Ok(None);}
        out[..32].copy_from_slice(&s.d.secret);
        match s.fault.get() {
            Fault::RevokeTake => host_revoke(),
            Fault::ExpireTake => s.time.set(ch.deadline),
            Fault::RollbackTake => s.time.set(1),
            Fault::WrongSecret => out[0]^=1,
            Fault::LostWorker => s.active.set(Some(nz(66))),
            Fault::Short=>return Ok(Some(14)),
            _=>{}
        }
        Ok(Some(32))
    }
}

fn tick() { CASES.fetch_add(1, SeqCst); }
fn denied(result:Result<Verification>) { assert!(!matches!(result,Ok(Verification::Checked))); tick(); }
fn read_cases(d:&Data) {
    let s=System::new(d);
    assert!(preflight(d.expected,None).is_err()); tick();
    for n in 1..=9 {
        unsafe {host_setup(n)};
        assert!(preflight(d.expected,Some(&s.authority)).is_err());
        unsafe {host_done()}; tick();
    }
    for at in 0..400 {
        let s=System::new(d);
        DISK.with(|v| v.borrow_mut()[at]^=1);
        assert!(preflight(d.expected,Some(&s.authority)).is_err(),"fixed pin byte {at}"); tick();
    }
    for at in 96..352 {
        let s=System::new(d);
        let mut scope=d.scope;
        DISK.with(|v|{
            let mut v=v.borrow_mut(); v[at]^=1;
            unsafe { libcperciva_SHA256_Buf(v[96..].as_ptr(),304,scope.records_sha256.as_mut_ptr()); }
        });
        *s.authority.0.lock().unwrap()=Some(scope);
        assert!(preflight(d.expected,Some(&s.authority)).is_err(),"changed header byte {at}"); tick();
    }
    for n in 0..11 {
        let s=System::new(d);
        let mut scope=d.scope;
        match n {
            0=>scope.account.home.claim=nz(66),1=>scope.password.revision=nz(66),
            2=>scope.account.revision=nz(66),3=>scope.account.identity.uid=0,
            4=>scope.account.attrs.mode=0o666,5=>scope.records_sha256=[0;32],
            6=>scope.records_sha256=[0xff;32],7=>scope.view.root.volume.fs_uuid=[8;16],
            8=>scope.view.root.mount_generation=nz(2),9=>scope.view.home=HomeLocation::Unavailable,
            _=>scope.password.owner_claim=nz(66),
        }
        *s.authority.0.lock().unwrap()=Some(scope);
        assert!(preflight(d.expected,Some(&s.authority)).is_err()); tick();
    }
}
fn attempt_cases(d:&Data) {
    let (pin,req,name)=(d.id.binding,d.id.request,d.ch.account.name);
    for i in 0..14 {
        let s=System::new(d); let review=s.review(); let mut w=W(&s);
        let mut a=review.lookup(pin,req,name,Some(&mut w)).unwrap().unwrap();
        let mut id=d.id; let mut scope=d.scope;
        match i {
            0=>s.active.set(None),1=>s.time.set(1),2=>s.time.set(d.id.deadline),
            3=>{id.binding.terminal=nz(710);s.bound.set(id);},
            4=>{id.request.sequence=nz(710);s.bound.set(id);},
            5=>{id.binding.service=nz(710);s.bound.set(id);},
            6=>{scope.generation=nz(710);s.current.set(Some(scope));},
            7=>s.revoke_at.set(s.worker_calls.get()+2),
            8=>{*s.authority.0.lock().unwrap()=None;},
            9=>{scope.generation=nz(710);*s.authority.0.lock().unwrap()=Some(scope);},
            10=>s.current.set(None),
            11=>s.fault.set(Fault::NoRead),
            12=>unsafe {host_setup(7)},
            _=>{},
        }
        if i<11 { assert!(a.subject().is_err(),"stale subject {i}"); }
        else { assert!(!matches!(a.password(if i==13 {nz(77)} else {d.ch.account.claim}),Ok(Some(_)))); }
        // Restore a superficially matching source; old Attempt must stay dead.
        s.current.set(Some(d.scope));s.active.set(Some(id.worker));s.bound.set(d.id);s.time.set(10);
        s.fault.set(Fault::None);unsafe{host_setup(0)};
        *s.authority.0.lock().unwrap()=Some(d.scope); WITHDRAWN.store(false,SeqCst);
        assert!(a.subject().is_err()); assert!(a.password(d.ch.account.claim).is_err());
        denied(a.check(&d.ch)); assert_eq!(s.take_calls.get(),0);
        if (7..=9).contains(&i) { assert!(review.lookup(pin,req,name,Some(&mut w)).is_err()); }
    }
    for i in 0..10 {
        let s=System::new(d); let review=s.review(); let mut w=W(&s);
        let mut id=d.id; let mut name=name; let mut pin=pin;
        match i {
            0=>pin.terminal=nz(808),1=>id.request.sequence=nz(808),
            2=>id.request.service=nz(808),3=>id.deadline=u64::MAX,4=>id.deadline=3003,
            5=>name=Name::parse(b"wrong").unwrap(),6=>s.active.set(None),
            7=>s.active.set(Some(nz(809))),8=>s.current.set(None),_=>pin.view.root.mount_generation=nz(15)
        }
        s.bound.set(id);
        assert!(!matches!(review.lookup(pin,req,name,Some(&mut w)),Ok(Some(_)))); tick();
    }
    for n in 0..6 {
        let s=System::new(d); let review=s.review(); let mut w=W(&s);
        let a=review.lookup(pin,req,name,Some(&mut w)).unwrap().unwrap();
        let mut ch=d.ch;
        match n {
            0=>ch.account.revision=nz(33),1=>ch.password.revision=nz(33),
            2=>ch.request.sequence=nz(33),3=>ch.request.service=nz(33),
            4=>ch.deadline-=1,_=>ch.account.identity.children=true,
        }
        denied(a.check(&ch));assert_eq!((s.take_calls.get(),s.draws.get()),(0,0));
    }
}
fn verifier_cases(d:&Data) {
    use Fault::*;
    let (pin,req,name)=(d.id.binding,d.id.request,d.ch.account.name);
    for fault in [NoRead,Twice,RevokeRead,RevokeDraw,ZeroDraw,RevokeTake,GuardDraw,WrongSecret,
                  ChangeFinal,LoseFinal,ExpireTake,RollbackTake,Short,NoDraw,LostWorker] {
        let s=System::new(d);let review=s.review();let mut w=W(&s);
        let a=review.lookup(pin,req,name,Some(&mut w)).unwrap().unwrap();
        let prev=KDF.load(SeqCst);
        s.fault.set(fault);
        denied(a.check(&d.ch));
        assert_eq!(KDF.load(SeqCst)-prev,usize::from(matches!(fault,WrongSecret|ChangeFinal|LoseFinal)));
    }
    #[cfg(observed)] {
        let s=System::new(d);let review=s.review();let mut w=W(&s);
        let a=review.lookup(pin,req,name,Some(&mut w)).unwrap().unwrap();
        let prev=KDF.load(SeqCst);
        DURING.store(true,SeqCst);
        denied(a.check(&d.ch)); assert!(WITHDRAWN.load(SeqCst)); assert_eq!(KDF.load(SeqCst)-prev,1);
        println!("owner revoked inside PBKDF2 at vendor memcpy #19: no Checked");
    }
    let s=System::new(d);let review=s.review();let mut w=W(&s);
    let mut a=review.lookup(pin,req,name,Some(&mut w)).unwrap().unwrap();
    assert!(a.subject().unwrap()==Lookup::Enabled(d.scope.account));
    assert!(a.password(d.scope.account.claim).unwrap()==Some(d.scope.password));
    let prev=KDF.load(SeqCst);
    assert!(matches!(a.check(&d.ch),Ok(Verification::Checked))); tick();
    let mut restart=W(&s);
    let a=review.lookup(pin,req,name,Some(&mut restart)).unwrap().unwrap();
    denied(a.check(&d.ch));assert_eq!(KDF.load(SeqCst)-prev,1);
    assert_eq!((s.take_calls.get(),s.draws.get()),(2,2));
}
fn main() {
    for layout in [1,2] {
        let d=Data::new(layout);
        let before=CASES.load(SeqCst);
        let prev=KDF.load(SeqCst);
        read_cases(&d);attempt_cases(&d);verifier_cases(&d);
        println!("layout={layout} cases={} parser=ok pin=400/400 canonical=256/256 pre_KDF_withdrawal=denied \
                  stale_subject=denied replay=denied verifier_calls={} exact_positive=1",
                 CASES.load(SeqCst)-before,KDF.load(SeqCst)-prev);
    }
    println!("PASS cases={} staged_record_calls={} worker_grants=0 disk=simulated",
             CASES.load(SeqCst),SUPPLIED.load(SeqCst));
}
