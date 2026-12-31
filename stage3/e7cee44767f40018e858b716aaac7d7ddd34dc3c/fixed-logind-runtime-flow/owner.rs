// Test-only independent deployment owner. The real resident registration,
// record preflight, vault, terminal and session tables run unmodified.
// One-boot synthetic owner. No production authority or firmware.
mod specimen {
    use login_owner::{Approval,BackendV1,Boot,Lease,Worker,custody_v1::{
        SourceV1,Window,runtime_v1::{self,RuntimeV1},session_v1::{self,Permit,SessionV1}}};
    use login_password::installed_v1::{Review,Scope,AttemptId};
    use first_account::{Home,Name,CATALOGUE,DIRECTORY};
    use logind::{Account,PasswordRef,Request,Binding,Result};
    use std::{num::NonZeroU64 as N,sync::{Mutex,OnceLock},io::Read};
    use core::ptr;
    static APPROVAL:OnceLock<Approval>=OnceLock::new();
    static LEASE:Mutex<Option<Lease>>=Mutex::new(None);
    static DATA:Mutex<Option<[u8;400]>>=Mutex::new(None);
    extern "C" {
        fn supervisor_fired()->bool;
        fn set_sample(p:*const u8,mode:i32);
        fn os_thread_can_park_v1()->bool;
        fn os_scheduler_service_context_v1()->bool;

    }
    fn n(v:u64)->N { N::new(v).unwrap() }
    fn hold(){assert!(unsafe{os_thread_can_park_v1()});}
    fn approval(digest:[u8;32])->Approval {
        use meridian_installed_root::{Volume,Artifact,Deployment};
        let mut version=[0;48];version[..3].copy_from_slice(b"dev");
        let file=|x| {let mut hash=[0;32];hash[0]=x;Artifact{bytes:1,sha256:hash}};
        let vol=|x| Volume{partuuid:[x;16],fs_uuid:[x+1;16]};
        let delivery=Deployment{version,kernel:file(1),early:file(2),manifest:file(3),
            root:vol(12),home:cfg!(host_b).then(||vol(14))};
        let mut programs=[[0;32];5];
        let pins=include_bytes!(concat!(env!("PROFILE_PATH"),"/pins"));
        for (dst,src) in programs.iter_mut().zip(pins.chunks_exact(32)) { dst.copy_from_slice(src); }
        let id=logind::Identity{uid:1000,gid:1000,extra:[0;7],umask:0o077,children:false};
        let account=Account{attrs:CATALOGUE,name:Name::parse(b"specimen").unwrap(),claim:n(73),
            revision:n(24),identity:id,home:Home{attrs:DIRECTORY,claim:n(73)}};
        let password=PasswordRef{attrs:CATALOGUE,owner_claim:n(73),revision:n(39)};
        Approval{generation:n(101),delivery,programs,account,password,records_sha256:digest}
    }
    struct Host;
    static SERVICE:Host=Host;
    unsafe impl BackendV1 for Host {
        fn active(&self)->Option<&'static Approval> {
            hold(); APPROVAL.get()
        }
        fn reserve(&self,s:&Scope,b:&Boot)->Option<N>{
            hold();
            let key=0x530124;
            let lease=Lease{generation:s.generation,key:n(key),boot:*b,worker:Worker::Pending};
            assert!(LEASE.lock().unwrap().replace(lease).is_none());
            Some(lease.key)
        }
        fn bind(&self,l:&Lease,_:&'static Review<'static>)->bool{
            hold();
            let mut lease=LEASE.lock().unwrap();
            assert!(lease.as_ref()==Some(&Lease{worker:Worker::Pending,..*l}));
            *lease=Some(*l);true
        }
        fn current(&self)->Option<Lease>{
            hold();
            *LEASE.lock().unwrap()
        }
        fn detach(&self,l:&Lease){
            hold();let mut lease=LEASE.lock().unwrap();
            assert!(lease.as_ref()==Some(l));
            *lease=Some(Lease{worker:Worker::Detached,..*l});
            assert!(session_v1::channel().is_none());
        }
        fn release(&self,l:&Lease){
            hold();assert!(LEASE.lock().unwrap().take().as_ref()==Some(l));
        }
    }
    static WINDOW:Mutex<Option<Window>>=Mutex::new(None);
    static GRANTED:Mutex<Option<AttemptId>>=Mutex::new(None);
    static CASE:OnceLock<i32>=OnceLock::new();
    use std::sync::atomic::{AtomicU32,Ordering::SeqCst};
    static READS:AtomicU32=AtomicU32::new(0);
    static RESERVE:AtomicU32=AtomicU32::new(0);
    static WITHDRAW:AtomicU32=AtomicU32::new(0);
    static CHECKED:AtomicU32=AtomicU32::new(0);
    unsafe impl SourceV1 for Host {
        fn window(&self)->Option<Window>{
            hold();
            if !unsafe{supervisor_fired()} {return None;}
            *WINDOW.lock().unwrap()
        }
        fn withdraw(&self,r:Request){
            hold();
            let mut w=WINDOW.lock().unwrap();
            if let Some(Window::Reserved(id))=*w {
                assert!(r==id.request);
                *w=None;
                WITHDRAW.fetch_add(1,SeqCst);
                *GRANTED.lock().unwrap()=None;
            }
        }
    }
    unsafe impl SessionV1 for Host {
        fn permit(&self)->Option<Permit>{
            hold();
            let id=(*GRANTED.lock().unwrap())?;
            if self.window()? != Window::Reserved(id) {return None;}
            let l=LEASE.lock().unwrap().unwrap();
            Some(Permit{approval:APPROVAL.get()?,key:l.key,attempt:id,shell:l.boot.shell,
                        session:n(700+id.request.sequence.get())})
        }
    }
    unsafe impl RuntimeV1 for Host {
        fn online(&self,b:Binding)->bool {
            hold();
            let l=LEASE.lock().unwrap().unwrap();
            match l.worker { Worker::Bound(w)=>assert_eq!(b.service.get(),w.generation),_=>panic!() }
            assert_eq!(b.terminal.get(),if cfg!(host_b){40}else{39});
            assert!(session_v1::channel()==Some(b));
            true
        }
        fn collect(&self,b:Binding)->Result<bool>{
            hold();assert!(unsafe{supervisor_fired()});
            assert!(self.online(b));
            static DELAY:AtomicU32=AtomicU32::new(0);
            if *CASE.get().unwrap()==11 && DELAY.fetch_add(1,SeqCst)<3 {
                assert!(self.window().is_none());return Ok(false);
            }
            let mut w=WINDOW.lock().unwrap();
            assert!(w.is_none() || *w==Some(Window::Collect(b)));
            *w=Some(Window::Collect(b));
            Ok(true)
        }
        fn reserve_attempt(&self,id:AttemptId)->bool{
            hold();assert!(unsafe{supervisor_fired()});
            assert_eq!(id.worker.get(),400);
            extern "C" {fn os_ticks()->u64;}
            assert_eq!(id.deadline,unsafe{os_ticks()}+3000);
            assert_eq!(id.request.sequence.get(),1);
            assert_eq!(RESERVE.fetch_add(1,SeqCst),0);
            let mut w=WINDOW.lock().unwrap();
            assert!(*w==Some(Window::Collect(id.binding)));
            *w=Some(Window::Reserved(id));
            true
        }
        fn authorize_shell(&self,id:AttemptId)->Result<bool>{
            hold();assert!(unsafe{supervisor_fired()});
            assert!(self.window()==Some(Window::Reserved(id)));
            assert_eq!(CHECKED.fetch_add(1,SeqCst),0);
            if *CASE.get().unwrap()==4 {return Ok(false);}
            assert!(matches!(*CASE.get().unwrap(),3|5|6));
            assert!(GRANTED.lock().unwrap().replace(id).is_none());
            Ok(true)
        }
        fn isolated(&self,_:Binding)->bool{
            hold();
            let old=WINDOW.lock().unwrap().take();
            assert!(!matches!(old,Some(Window::Reserved(_))));
            assert!(GRANTED.lock().unwrap().is_none());
            true
        }
    }
    pub fn register(mode:i32){
        CASE.set(mode).unwrap();
        let mut h=[0;32];let mut files=[0;400];let mut secret=[0u8;32];
        let mut input=std::io::stdin().lock();
        input.read_exact(&mut h).unwrap();
        input.read_exact(&mut files).unwrap();
        input.read_exact(&mut secret).unwrap();
        if mode==2 {secret[0]=b'x';}
        unsafe {set_sample(secret.as_ptr(),mode);ptr::write_volatile(&mut secret,[0;32]);}
        assert!(APPROVAL.set(approval(h)).is_ok());
        assert!(DATA.lock().unwrap().replace(files).is_none());
        if mode==0 {assert!(session_v1::register(&SERVICE).is_ok());}
        else {assert!(runtime_v1::register(&SERVICE).is_ok());}
    }
    pub fn review(){assert!(login_owner::review().is_ok());}
    #[no_mangle]
    unsafe extern "C" fn host_record(out:*mut u8) {
        assert!(os_scheduler_service_context_v1());
        READS.fetch_add(1,SeqCst);
        let data=DATA.lock().unwrap();
        ptr::copy_nonoverlapping(data.as_ref().unwrap()[96..].as_ptr(),out,304);
    }
    pub fn counts()->(u32,u32,u32,u32) {
        let factor=if cfg!(host_b){2}else{1};
        (RESERVE.load(SeqCst),WITHDRAW.load(SeqCst),CHECKED.load(SeqCst),READS.load(SeqCst)/factor)
    }
    pub fn inspect()->Option<(u64,u64)>{
        hold();let v=session_v1::channel()?;
        let lease=LEASE.lock().unwrap().unwrap();
        assert!(v.terminal.get()!=lease.boot.terminal && v.terminal!=lease.key);
        assert_eq!(v.tick_hz.get(),100);
        assert_eq!(v.view.root.mount_generation.get(),3);
        assert_eq!(v.view.root.volume.partuuid,[12;16]);
        match v.view.home {
            first_account::HomeLocation::Mounted(m)=>assert!(cfg!(host_b)&&m.mount_generation.get()==4&&m.volume.fs_uuid==[15;16]),
            first_account::HomeLocation::InRoot=>assert!(!cfg!(host_b)),
            _=>panic!("lost home")
        }
        Some((v.service.get(),v.terminal.get()))
    }
    pub fn detached(){
        let lease=LEASE.lock().unwrap();assert!(lease.as_ref().unwrap().worker==Worker::Detached);
    }
}
