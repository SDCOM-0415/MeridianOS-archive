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
static REPLACEMENT: OnceLock<Approval>=OnceLock::new();
static VIEW: OnceLock<first_account::View>=OnceLock::new();
static LEASE: Mutex<Option<Lease>>=Mutex::new(None);
static DISK: Mutex<[u8;400]>=Mutex::new([0;400]);
static WINDOW: Mutex<Option<Window>>=Mutex::new(None);
static MODE: AtomicUsize=AtomicUsize::new(0);
static FAIL: AtomicUsize=AtomicUsize::new(0);
static KDFS: AtomicUsize=AtomicUsize::new(0);
static OBSERVED: AtomicUsize=AtomicUsize::new(0);
static WITHDRAW: AtomicUsize=AtomicUsize::new(0);
static TRIGGER: AtomicUsize=AtomicUsize::new(0);
extern "C" {
    fn setup(mode:u32,layout:u32);
    fn view(task:u64)->bool;
    fn unchanged();
    fn src_take(task:u64,number:u64)->bool;
    fn src_cancel(task:u64);
    fn src_late();
    fn src_bind(test:u32)->bool;
    fn pair_stop();
    fn exit_shell();
    fn line();
    fn console_mode()->u32;

    fn os_thread_yield();
    fn host_join_denied(id:u64);
    fn host_attest();
    fn host_corrupt(code:u32);
    fn host_impostor();
    fn host_drained(id:u64);
    fn drawn()->u32;
    fn no_ready();
    fn detach_provider(b:&Boot,w:&Identity);
    fn lose(n:u32);
    fn os_installed_verifier_poll_v1(group_ready:bool)->bool;
    fn publish();
    fn stale(field:u32);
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
    fn claim(request:u64,deadline:u64)->bool;
    fn finish(b:&Boot,w:&Identity);
    fn __real_mrd_login_pbkdf2_sha256_v1(p:*const u8,len:usize,salt:*const u8,n:usize,
        rounds:u64,out:*mut u8,bytes:usize);
}
fn n(x:u64)->N {N::new(x).unwrap()}
fn layout()->u32 {env!("LAYOUT").parse().unwrap()}
fn mode()->usize {MODE.load(SeqCst)}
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
    let mut id=logind::Identity{uid:1000,gid:1000,extra:[0;7],umask:0o077,children:false};
    if mode()==277 {id.extra=[1001,1002,1003,1004,1005,1006,1007];id.children=true;}
    if mode()==278 {id.extra=[1001,2000,0,0,0,0,0];id.umask=0o027;}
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
    match mode() {
        40=>clock_at(3100),41=>login_owner::revoke(),42=>DISK.lock().unwrap()[399]^=1,
        43=>{*WINDOW.lock().unwrap()=None;},44=>FAIL.store(1,SeqCst),
        45=>os_thread_yield(),46=>clock_at(99),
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
        if mode()==215 && READS.load(SeqCst)==1 {RULE.store(1,SeqCst);}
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
    let r=session_v1::register(&BACKEND);
    if matches!(m,80..=82) {assert!(r.is_err());return;}
    r.unwrap();
    if m==83 {assert!(session_v1::register(&BACKEND).is_err());return;}
    publish();review().unwrap();
    let (b,w)=identities();bind_device(&b,&w);
    let p=APPROVAL.get().unwrap();
    let binding=Binding{service:n(w.generation),terminal:n(41),view:*VIEW.get().unwrap(),
        tick_hz:100.try_into().unwrap()};
    let req=Request{service:binding.service,sequence:n(1)};
    let mut c=Challenge{request:req,deadline:3100,account:p.account,password:p.password};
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
    if m==5 {host_impostor();}
    if (17..=23).contains(&m) || (61..=68).contains(&m) {
        let mut r=req;let mut end=3100;
        match m {
            17=>end=100,18=>end=3101,19=>end=u64::MAX,20=>end=0,
            21=>r.service=n(52),22=>no_ready(),23=>{},
            61..=68=>host_corrupt((m-60) as u32),_=>unreachable!()
        }
        if m!=23 {assert!(task::reserve(r,end).is_err());}
        else {context(32);assert!(task::reserve(r,end).is_err());context(17);}
        if (61..=68).contains(&m){host_corrupt(0);}
        assert!(os_installed_verifier_poll_v1(true));
        assert_eq!(OBSERVED.load(SeqCst),1);
        return finish_test(&b,&w);
    }
    let mut previous=None;
    if m==9 {
        let id=task::reserve(req,3100).unwrap();
        window(Some(Window::Reserved(id)));
        os_thread_yield();
        assert_eq!(capture(1,3100),0);
        task::cancel(id);
        assert_eq!(withdraws(),0);
        window(Some(Window::Collect(binding)));
        os_thread_yield();
        assert!(os_installed_verifier_poll_v1(true));
        host_drained(id.worker.get());
        previous=Some(id);
    }
    input(if m==272 {3}else{m},secret);
    let id=task::reserve(req,3100).unwrap();
    assert_eq!(id.worker,n(if m==5||m==9 {34}else{33}));
    host_join_denied(id.worker.get());
    assert!(task::reserve(req,3100).is_err());
    window(Some(Window::Reserved(id)));
    if let Some(old)=previous {
        assert_ne!(old.worker,id.worker);
        task::cancel(old);
        assert!(task::take(old).is_err());
    }
    if m==1||m==9 {os_thread_yield();}
    assert_eq!(capture(1,3100),8);
    if m==6 {cancel(1);assert_eq!(withdraws(),1);}
    if m==4 || m==6 {assert!(!submit(1));}
    else {assert!(submit(1));}
    match m {
        50=>c.deadline+=1,51=>c.request.sequence=n(2),52=>c.request.service=n(54),
        53=>c.account.revision=n(25),54=>c.password.revision=n(40),55=>clock_at(3100),
        56=>no_ready(),57=>login_owner::revoke(),
        _=>()
    }
    if matches!(m,4|6|50..=57) {assert!(task::submit(id,c).is_err());}
    else {
        task::submit(id,c).unwrap();
        assert!(matches!(task::take(id),Ok(Verification::Pending)));
    }
    match m {
        30=>no_ready(),34=>{assert!(!os_installed_verifier_poll_v1(false));},
        35=>task::cancel(id),36=>clock_at(3100),37=>{os_thread_yield();no_ready();},
        38=>{let mut other=id;other.binding.terminal=n(42);window(Some(Window::Reserved(other)));},
        58=>assert!(task::submit(id,c).is_err()),
        59=>{let mut stale=id;stale.worker=n(34);task::cancel(stale);assert!(task::take(stale).is_err());},
        _=>()
    }
    for _ in 0..15 {
        os_thread_yield();
        if m==45 && count()==1 {task::cancel(id);}
        if os_installed_verifier_poll_v1(true) {break;}
    }
    host_drained(id.worker.get());
    if m==39 {clock_at(3100);}
    if m>=200 {
        session_test(m,id,c,secret);
        pair_stop();
        return finish_test(&b,&w);
    }
    let outcome=task::take(id);
    if matches!(m,0|1|2|3|5|9|59) {
        if m==3 {assert!(matches!(outcome,Ok(Verification::Denied)));}
        else {assert!(matches!(outcome,Ok(Verification::Checked)));}
        assert_eq!(count(),1);
        assert_eq!(OBSERVED.load(SeqCst),4);
        assert_eq!(drawn(),1);
        assert!(!claim(1,3100));
    } else {
        assert!(outcome.is_err());
        if matches!(m,24|30|34..=38|50..=58) {assert_eq!(OBSERVED.load(SeqCst),1);}
        if matches!(m,39..=46) {assert_eq!(count(),1);}
        if (100..148).contains(&m) || m==24 {assert_eq!(TRIGGER.load(SeqCst),1);}
        if (160..172).contains(&m) {assert_eq!(TRIGGER.load(SeqCst),3);}
    }
    assert!(task::take(id).is_err());
    task::cancel(id);
    assert!(os_installed_verifier_poll_v1(false));
    if matches!(m,41|57|104..=107|120..=123|140..=143|164..=167) {
        assert_eq!(withdraws(),0);
    } else {assert_eq!(withdraws(),1);}
    finish_test(&b,&w);
}
#[no_mangle]
unsafe extern "C" fn hook(which:u32) {
    let m=mode();
    if m==24 && which==6 {TRIGGER.fetch_add(1,SeqCst);clock_at(3100);return;}
    if !(100..148).contains(&m) || which!=2+(m%4) as u32 {return;}
    assert_eq!(TRIGGER.fetch_add(1,SeqCst),0);
    match (m-100)/4 {
        0=>clock_at(3100),1=>login_owner::revoke(),2=>no_ready(),3=>window(None),
        4=>{clock_at(3100);os_thread_yield();},
        5=>{login_owner::revoke();os_thread_yield();},
        6=>FAIL.store(3,SeqCst),7=>clock_at(99),8=>stale(3),
        9=>FAIL.store(2,SeqCst),
        10=>{let (b,w)=identities();detach_provider(&b,&w);os_thread_yield();},
        11=>lose(4),
        _=>unreachable!()
    }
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

#[no_mangle]
unsafe extern "C" fn probe_trip(transfer:u8)->bool {
    let m=mode();
    if !(160..172).contains(&m) || transfer as usize!=1+(m%4) {return false;}
    guard();
    assert_eq!(TRIGGER.swap(1,SeqCst),0);
    match (m-160)/4 {
        0=>clock_at(3100),1=>login_owner::revoke(),2=>window(None),_=>unreachable!()
    }
    true
}
#[no_mangle]
extern "C" fn probe_scrubbed() {
    guard();
    assert_eq!(TRIGGER.swap(2,SeqCst),1);
}
#[no_mangle]
extern "C" fn before_release() {
    if !(160..172).contains(&mode()) {return;}
    match TRIGGER.load(SeqCst) {
        0|3=>(),2=>{guard();TRIGGER.store(3,SeqCst);},_=>panic!("released before erasure")
    }
}

static AUTH: Mutex<Option<AttemptId>>=Mutex::new(None);
static READS: AtomicUsize=AtomicUsize::new(0);
static RULE: AtomicUsize=AtomicUsize::new(0);
unsafe impl SessionV1 for Host {
    fn permit(&self)->Option<Permit> {
        guard();
        READS.fetch_add(1,SeqCst);
        let id=(*AUTH.lock().unwrap())?;
        let mut p=Permit{approval:APPROVAL.get()?,key:n(201),attempt:id,
            shell:Digest(APPROVAL.get()?.programs[0]),session:n(700+id.request.sequence.get())};
        match RULE.load(SeqCst) {
            0=>(),1=>return None,2=>p.approval=REPLACEMENT.get()?,3=>p.key=n(202),
            4=>p.attempt.worker=n(id.worker.get()+1),5=>p.shell.0[31]^=1,6=>p.session=n(701),
            _=>unreachable!(),
        }
        Some(p)
    }
}
#[no_mangle]
unsafe extern "C" fn session_edge(m:u32) {
    guard();
    match m {
        232=>clock_at(3100),
        233=>RULE.store(1,SeqCst),
        234=>login_owner::revoke(),
        236=>window(None),
        _=>()
    }
}
unsafe fn one_more(old:AttemptId,mut c:Challenge,secret:&[u8])->AttemptId {
    assert!(src_bind(240));
    pair_stop();
    host_drained(old.worker.get());
    assert_eq!(withdraws(),1);
    window(Some(Window::Collect(old.binding)));
    assert!(begin());
    input(0,secret);
    c.request.sequence=n(2);
    let id=task::reserve(c.request,c.deadline).unwrap();
    window(Some(Window::Reserved(id)));
    task::cancel(old);
    assert_eq!(capture(2,3100),8);
    assert!(submit(2));
    assert!(session_v1::redeem(old,&c).is_err());
    task::submit(id,c).unwrap();
    for _ in 0..15 {
        os_thread_yield();
        if os_installed_verifier_poll_v1(true) {break;}
    }
    host_drained(id.worker.get());
    assert!(matches!(task::take(id),Ok(Verification::Checked)));
    *AUTH.lock().unwrap()=Some(id);
    if mode()==253 {
        RULE.store(6,SeqCst);
        assert!(session_v1::redeem(id,&c).is_err());
        assert!(!src_take(17,2));
        assert_eq!(withdraws(),2);
        return id;
    }
    session_v1::redeem(id,&c).unwrap();
    assert!(src_take(17,2));
    src_late();
    task::cancel(old);
    assert!(view(32) && view(17));
    id
}

unsafe fn session_test(m:usize,mut id:AttemptId,mut c:Challenge,secret:&[u8]) {
    assert_eq!(drawn(),1);
    assert_eq!(count(),1);
    assert_eq!(OBSERVED.load(SeqCst),4);
    assert!(!src_take(17,1));
    unchanged();
    if m==203 {
        *AUTH.lock().unwrap()=Some(id);
        assert!(session_v1::redeem(id,&c).is_err());
        assert!(task::take(id).is_err() && !src_take(17,1));
        assert!(os_installed_verifier_poll_v1(true));
        assert_eq!(withdraws(),1);
        return;
    }
    if m==272 {
        assert!(matches!(task::take(id),Ok(Verification::Denied)));
        *AUTH.lock().unwrap()=Some(id);
        assert!(session_v1::redeem(id,&c).is_err() && !src_take(17,1));
        assert!(os_installed_verifier_poll_v1(true));
        assert_eq!(withdraws(),1);
        return;
    }
    assert!(matches!(task::take(id),Ok(Verification::Checked)));
    if m!=201 {*AUTH.lock().unwrap()=Some(id);}
    assert!(!src_take(17,1)); // Checked plus permission is still not redemption
    unchanged();
    if m==202 {
        task::cancel(id);
        assert!(!src_take(17,1));
        assert_eq!(withdraws(),1);
        return;
    }
    match m {
        204=>c.account.revision=n(25),205=>c.password.revision=n(40),
        206=>{context(32);assert!(session_v1::redeem(id,&c).is_err());context(17);},
        207=>RULE.store(5,SeqCst),208=>RULE.store(2,SeqCst),
        209=>RULE.store(4,SeqCst),210=>RULE.store(3,SeqCst),
        211=>clock_at(3100),212=>clock_at(99),213=>no_ready(),214=>window(None),
        _=>()
    }
    let result=session_v1::redeem(id,&c);
    if matches!(m,201|204|205|207..=215) {
        assert!(result.is_err());
        if m==215 {assert!(READS.load(SeqCst)>=2);}
        assert!(session_v1::redeem(id,&c).is_err());
        assert!(!src_take(17,1) && task::take(id).is_err());
        assert!(os_installed_verifier_poll_v1(true));
        assert_eq!(withdraws(),1);
        assert_eq!(console_mode(),0);
        return;
    }
    result.unwrap();
    assert_eq!(withdraws(),0);
    assert!(session_v1::redeem(id,&c).is_err() && task::take(id).is_err());
    assert!(!src_take(32,1));
    unchanged();
    match m {
        216=>RULE.store(1,SeqCst),217=>assert!(os_installed_verifier_poll_v1(false)),
        218=>task::cancel(id),219=>clock_at(3100),
        _=>()
    }
    if matches!(m,216..=219) {
        assert!(!src_take(17,1));
        RULE.store(0,SeqCst);
        assert!(!src_take(17,1));
        assert_eq!(withdraws(),1);
        return;
    }
    assert!(src_take(17,1) && view(32));
    if matches!(m,220|221) {
        if m==220 {RULE.store(1,SeqCst);}else{clock_at(3100);}
        assert!(!view(32));RULE.store(0,SeqCst);
        assert!(!view(17) && !src_take(17,1));
        src_cancel(32);
        assert_eq!(withdraws(),1);return;
    }
    if matches!(m,237|252|253) {
        id=one_more(id,c,secret);
        if m==253 {return;}
    }
    let issued=src_bind(m as u32);
    if matches!(m,222..=239) {
        assert!(!issued && !view(17));
        src_cancel(32);
        assert_eq!(withdraws(),if m==234 {0}else{id.request.sequence.get() as usize});
        return;
    }
    assert!(issued);
    if matches!(m,273|275|276) {
        assert!(!view(32) && !view(17));
        assert_eq!(withdraws(),1);
        src_cancel(17);
        return;
    }
    if m==240 {assert!(!view(32));assert_eq!(withdraws(),1);return;}
    assert!(view(32) && view(17));
    line();
    clock_at(5000);
    assert!(view(32) && view(17) && os_installed_verifier_poll_v1(true));
    assert!(view(17));
    match m {
        200|206|252|274|277|278=>src_cancel(32),
        241=>task::cancel(id),242=>login_owner::revoke(),
        243=>{let (b,w)=identities();detach_provider(&b,&w);},
        244=>exit_shell(),245=>clock_at(4999),246=>RULE.store(1,SeqCst),
        247=>RULE.store(2,SeqCst),248=>window(None),249=>lose(4),
        250=>stale(3),251=>assert!(os_installed_verifier_poll_v1(false)),
        254=>RULE.store(4,SeqCst),255=>RULE.store(5,SeqCst),
        256..=268=>FAIL.store(m-255,SeqCst),
        269=>stale(1),270=>stale(2),271=>stale(4),
        _=>unreachable!()
    }
    assert!(!view(32));
    RULE.store(0,SeqCst);FAIL.store(0,SeqCst);
    window(Some(Window::Reserved(id)));
    assert!(!view(17) && !src_take(17,id.request.sequence.get()));
    src_cancel(32);
    assert_eq!(console_mode(),0);
    assert_eq!(withdraws(),if matches!(m,242|243) {0}else{id.request.sequence.get() as usize});
}
