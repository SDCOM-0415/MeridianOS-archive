
// Sole test access for local data. None of this module links into a guest.
pub(crate) mod fixture {
    use super::*;
    use super::super::super::PREPARE;
    use crate::{bump, sim, is_b, Fault, Stage, PINS};
    use crate::ext4;
    use core::ffi::c_void;
    use meridian_installed_root::{Artifact, Deployment, Volume};
    use crate::reader::selection::{self as select, Drive, Inventory, Partition, Location, Report};
    use super::super::super::super::installed_io::{Request as VolumeRequest, RECHECK, HOME};
    use super::super::Geometry;
    const ROOT: &[u8] = include_bytes!("../../root.blocks");
    const OTHER: &[u8] = include_bytes!("../../home.blocks");
    #[repr(C)]
    struct Raw {
        sectors:u32, peers:u32, context:*mut c_void,
        read:unsafe extern "C" fn(*mut c_void,u32,u32)->*const u8,
    }
    static IDX: [u8;2] = [0,1];
    fn raw(which:usize)->Raw {
        Raw {sectors:131072,peers:u32::from(is_b()),context:ptr::addr_of!(IDX[which]).cast_mut().cast(),read}
    }
    extern "C" {
        fn os_ext4_probe_installed_home_v1(view: *const Raw, expected:*const [u8;16], out:*mut Report)->u32;
        fn os_ext4_mount_visit_runs_v1(view:*const Raw,req:*const VolumeRequest,
            run:unsafe extern "C" fn(*mut c_void,u32,u32,*mut u32)->*const u8)->i32;
        fn os_ext4_mount_visit_v1(view:*const Raw,req:*const VolumeRequest)->i32;
    }
    fn backing(which:usize)->&'static [u8] {match which {0=>ROOT,1=>OTHER,_=>unreachable!()} }
    unsafe extern "C" fn read(ctx:*mut c_void,peer:u32,id:u32)->*const u8 {
        assert!(peer==0 || (is_b() && peer==1 && id==0));
        get((*ctx.cast::<u8>()) as usize ^ peer as usize,id,1,false)
    }
    unsafe extern "C" fn run(ctx:*mut c_void,id:u32,n:u32,len:*mut u32)->*const u8 {
        assert!(sim().batch && (1..=8).contains(&n) && !len.is_null());
        *len=4096*n;
        get((*ctx.cast::<u8>()) as usize,id,n,true)
    }
    fn get(which:usize,id:u32,n:u32,batch:bool)->*const u8 {
        let s=sim();
        assert_eq!(s.hold,0);
        let data=&backing(which)[id as usize*4096..(id+n) as usize*4096];
        if s.measuring {
            bump(|s|{
                s.calls+=1; s.pages+=n; s.runs+=u32::from(batch);
                // Controlled sensitivity only, not measured hardware latency.
                // Six independent loans or six 4 KiB pages cost one simulated
                // tick. Fractions are discarded between exchanges.
                s.units+=match s.fault{Fault::PerCall=>1,Fault::PerPage=>n,_=>0};
                s.now+=u64::from(s.units/6);s.units%=6;
            });
            if id==16 && match s.fault {
                Fault::ReadIo=>s.stage==Stage::Read,
                Fault::SendIo=>s.stage==Stage::Send,
                Fault::RecvIo=>s.stage==Stage::Receive,
                _=>false,
            } { return ptr::null(); }
        }
        data.as_ptr()
    }
    unsafe extern "C" fn inspect(key:*const c_char,len:u32,status:*mut u32,out:*mut Report)->u32 {
        assert_eq!(len,36);
        assert_eq!(*(key.cast::<[u8;36]>()),select::key(&[1;16]));
        *status=ext4::os_ext4_probe_v1((&raw(0) as *const Raw).cast(),out.cast()) as u32;
        0
    }
    unsafe extern "C" fn inspect_home(key:*const c_char,len:u32,want:*const [u8;16],status:*mut u32,out:*mut Report)->u32 {
        assert_eq!(len,36);
        assert_eq!(*(key.cast::<[u8;36]>()),select::key(&[3;16]));
        *status=os_ext4_probe_installed_home_v1(&raw(1),want,out);
        0
    }
    unsafe extern "C" fn observe(out:*mut Inventory)->bool {
        let count=if is_b(){2}else{1};
        let mut i=Inventory{total:count,shown:count,count:1,..Inventory::default()};
        i.transport[0]=1;
        i.disk_ids[0]=[5;16];
        i.disks[0]=Drive{identity:42,epoch:7,sectors:270336,transport:1,..Drive::default()};
        for j in 0..count {
            i.rows[j as usize]=Partition{first:2048+131072*u64::from(j),sectors:131072,ordinal:1,number:j+1,
                id:[1+2*j as u8;16],kind:[0x99;16]};
        }
        out.write(i);
        true
    }
    unsafe extern "C" fn readonly(l:*const Location)->bool {
        (*l).disk.identity==42 && (*l).disk.epoch==7
    }
    #[no_mangle]
    unsafe extern "C" fn os_storage_geometry_v1(ordinal:u32,g:*mut Geometry)->i32 {
        assert_eq!(ordinal,1);
        g.write(core::mem::zeroed());
        (*g).ordinal=1; (*g).known=17; (*g).flags=16; (*g).request=512;
        (*g).units=270336; (*g).capacity=270336*512; (*g).source=1;
        0
    }
    unsafe extern "C" fn visit(key:*const c_char,len:u32,q:*const VolumeRequest)->i32 {
        let home=(*q).role==HOME;
        assert_eq!(len,36);
        assert_eq!(*(key.cast::<[u8;36]>()),select::key(&[if home{3}else{1};16]));
        assert_eq!((*q).action,RECHECK);
        let v=raw(home as usize);
        if !home {bump(|s| s.samples+=1);}
        let rc=if sim().batch {os_ext4_mount_visit_runs_v1(&v,q,run)}
            else {os_ext4_mount_visit_v1(&v,q)};
        if home==is_b() { crate::charge_sample(); }
        rc
    }

    struct Case { view: Mounted, seals: [Seal;2], ledger: Registry }
    thread_local! {static LOCAL: std::cell::RefCell<Option<Case>> = const {std::cell::RefCell::new(None)};}
    pub(crate) fn arm_test() {
        assert_eq!(os_installed_storage_epoch_v1().view,0);
        assert_eq!(os_installed_storage_step_v1(),0);
        let src=exclusive(None,|s|s.registry.source).unwrap();
        let mut inventory=Inventory::default();
        assert!(unsafe{observe(&mut inventory)});
        let inspect=select::Probes::v2(Some(inspect),Some(inspect_home)).unwrap();
        let root=Volume{partuuid:[1;16],fs_uuid:[2;16]};
        let home=is_b().then_some(Volume{partuuid:[3;16],fs_uuid:[4;16]});
        let mut version=[0;48]; version[..3].copy_from_slice(b"dev");
        // Deliberately nondeployable: no MRDSYS or kernel bytes exist here.
        let dummy=Artifact{bytes:1,sha256:[0x67;32]};
        let item=Deployment{version,kernel:dummy,early:dummy,manifest:dummy,root,home};
        let selected=select::Candidates{
            root:select::locate(&root.into(),&inventory,inspect.root).unwrap(),
            home:home.map(|v|select::locate(&v.into(),&inventory,inspect.home).unwrap()).unwrap_or_default(),
        };
        let generation=super::super::Generation::issue(&mut 0,is_b()).unwrap();
        let view=Mounted{generation,record:item.encode().unwrap(),item,selected,inventory,
            observe,inspect,read_only:readonly,visit};
        let mut seals=[Seal::EMPTY,Seal::EMPTY];
        let mut rejected=Seal::EMPTY;
        let req=view.request(&mut rejected,false,PREPARE);
        assert_ne!(unsafe{os_ext4_mount_visit_v1(&raw(0),&req)},0);
        for j in 0..=usize::from(is_b()) {
            let v=raw(j);
            unsafe {ext4::qa_pin((&v as *const Raw).cast(),[2+2*j as u8;16],ptr::from_mut(&mut seals[j]).cast());}
            assert_eq!(seals[j].count as usize*4096,backing(j).len());
        }
        let mut ledger=Registry::empty();
        // This is not the production registry and does not call pin, publish,
        // borrow_init, boot_* or alter any deployment authority/epoch.
        ledger.source=Some(src);
        ledger.pins=Some(Pins{epoch:Epoch{view:1,inventory:2},init:Digest(PINS[2].1),
            mount:Digest(PINS[4].1),device:Digest(PINS[1].1)});
        ledger.init_pid=1;
        LOCAL.with(|cell| {assert!(cell.borrow_mut().replace(Case{view,seals,ledger}).is_none());});
        bump(|s| s.measuring=true);
    }
    #[no_mangle]
    extern "C" fn os_boot_storage_step_v1()->bool {
        assert!(sim().supervisor && sim().hold==0);
        LOCAL.with(|cell|{
            let mut local=cell.borrow_mut();
            let t=local.as_mut().unwrap();
            let r=t.ledger.step(&t.view,&mut t.seals);
            if r.is_err(){bump(|s|s.retired=true);}
            r==Ok(true)
        })
    }
    pub(crate) fn phase()->(u64,bool,bool) {
        LOCAL.with(|cell|cell.borrow().as_ref().unwrap().ledger.mount.as_ref()
            .map_or((0,false,false),|m|(m.sequence,m.pipes.ready.queued(),m.pipes.ready.delivered())))
    }
    pub(crate) fn cleanup() {
        LOCAL.with(|cell|drop(cell.borrow_mut().take()));
        assert_eq!(os_installed_storage_epoch_v1().view,0);
        assert_eq!(os_installed_storage_step_v1(),0);
        assert!(!os_installed_storage_committed_v1(Epoch{view:1,inventory:2}));
    }
}
