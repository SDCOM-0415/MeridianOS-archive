// Test-only independent deployment owner. The real resident registration,
// record preflight, vault, terminal and session tables run unmodified.
// Only a pre-READY channel is permitted. No policy window or session.
mod specimen {
    use login_owner::{Approval,BackendV1,Boot,Lease,Worker,custody_v1::{
        SourceV1,Window,session_v1::{self,Permit,SessionV1}}};
    use login_password::installed_v1::{Review,Scope};
    use first_account::{Home,Name,CATALOGUE,DIRECTORY};
    use logind::{Account,PasswordRef,Request};
    use std::{num::NonZeroU64 as N,sync::{Mutex,OnceLock},io::Read};
    use core::ptr;
    static APPROVAL:OnceLock<Approval>=OnceLock::new();
    static LEASE:Mutex<Option<Lease>>=Mutex::new(None);
    static DATA:Mutex<Option<[u8;400]>>=Mutex::new(None);
    extern "C" {
        fn fault()->i32;
        fn os_thread_can_park_v1()->bool;
        fn os_scheduler_service_context_v1()->bool;
        fn approval_hook();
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
            let key=if unsafe{fault()}==48 {if cfg!(host_b){40}else{39}}else{0x530124};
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
            hold();unsafe{approval_hook()};
            if unsafe{fault()}==8{return None;}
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
    unsafe impl SourceV1 for Host {
        fn window(&self)->Option<Window>{panic!("unexpected pre-READY window")}
        fn withdraw(&self,_:Request){panic!("unexpected pre-READY withdraw")}
    }
    unsafe impl SessionV1 for Host {
        fn permit(&self)->Option<Permit>{panic!("unexpected pre-READY permit")}
    }
    pub fn register(){
        let mut h=[0;32];let mut files=[0;400];
        std::io::stdin().read_exact(&mut h).unwrap();
        std::io::stdin().read_exact(&mut files).unwrap();
        assert!(APPROVAL.set(approval(h)).is_ok());
        assert!(DATA.lock().unwrap().replace(files).is_none());
        assert!(session_v1::register(&SERVICE).is_ok());
    }
    pub fn review(){assert!(login_owner::review().is_ok());}
    #[no_mangle]
    unsafe extern "C" fn __wrap_os_installed_login_records_v1(e:login_owner::Epoch,out:*mut u8)->bool{
        assert!(os_scheduler_service_context_v1() && e.view==1 && e.inventory==2);
        let mut data=DATA.lock().unwrap().take().unwrap();
        ptr::copy_nonoverlapping(data.as_ptr(),out,400);
        ptr::write_volatile(&mut data,[0;400]);true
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
