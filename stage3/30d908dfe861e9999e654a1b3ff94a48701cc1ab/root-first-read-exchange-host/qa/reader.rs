
// Linux host only: model a *pre-existing* inventory and program pins.
// Never linked to an installed kernel or called from its deployment path.
#[cfg(all(test,qa_exchange, target_os="linux",target_arch="x86_64"))]
mod exchange_reader {
    use super::*;
    use crate::selection::{Candidates,Drive,Inventory,Location,Partition,Probes,Report,key};
    use crate::selection::installed_io::{RECHECK,Request as VisitRequest,ROOT_A,ROOT_B,HOME};
    use super::super::{Generation,Geometry};
    mod qa_pins {include!(concat!(env!("QA_TREE"),"/src/resources/installed_pins.rs"));} use qa_pins::PINS;
    use meridian_installed_root::{Deployment,Volume,Artifact};
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static VOLS: AtomicU32=AtomicU32::new(0);
    extern "C" {fn qa_sample_start() -> bool; fn qa_sample_part();}

    fn inventory()->Inventory {
        let n=VOLS.load(Relaxed);
        assert!(matches!(n,1|2));
        let mut i=Inventory{count:1,total:n,shown:n,..Inventory::default()};
        i.transport[0]=1;
        i.disks[0]=Drive{identity:57,epoch:5,sectors:524288,device:3,transport:1,..Drive::default()};
        i.disk_ids[0]=[0x55;16];
        for j in 0..n as usize {
            i.rows[j]=Partition{first:2048+j as u64*131072,sectors:131072,ordinal:1,number:1+j as u32,
                id:[1+2*j as u8;16],kind:[0x66;16]};
        }
        i
    }
    unsafe extern "C" fn observe(out:*mut Inventory)->bool {out.write(inventory()); true}
    unsafe extern "C" fn ro(p:*const Location)->bool {
        let x=&*p; let i=inventory();
        x.disk==i.disks[0] && x.disk_uuid==i.disk_ids[0] && i.rows[0..i.shown as usize].contains(&x.partition)
    }
    unsafe extern "C" fn inspect(k:*const c_char,n:u32,s:*mut u32,out:*mut Report)->u32 {
        let bytes=core::slice::from_raw_parts(k.cast::<u8>(),n as usize);
        let id=if bytes==key(&[1;16]){2}else if bytes==key(&[3;16]){4}else{return 1;};
        s.write(0);out.write(Report{uuid:[id;16],blocks:16384,mode:0o755,..Report::default()});0
    }
    unsafe extern "C" fn home(k:*const c_char,n:u32,id:*const [u8;16],s:*mut u32,out:*mut Report)->u32 {
        if *id!=[4;16] || VOLS.load(Relaxed)!=2 {return 1;}
        inspect(k,n,s,out)
    }
    unsafe extern "C" fn visit(k:*const c_char,n:u32,req:*const VisitRequest)->i32 {
        let r=&*req; let count=VOLS.load(Relaxed);
        assert_eq!(r.action,RECHECK);
        let root=r.role==if count==2{ROOT_B}else{ROOT_A};
        assert!(root || count==2 && r.role==HOME);
        assert_eq!(core::slice::from_raw_parts(k.cast::<u8>(),n as usize),key(&[if root{1}else{3};16]));
        if root && !qa_sample_start(){return -7;}
        qa_sample_part();0
    }
    #[no_mangle] unsafe extern "C" fn os_storage_geometry_v1(n:u32,g:*mut Geometry)->i32 {
        assert_eq!(n,1);
        let mut a:Geometry=core::mem::zeroed();
        a.units=524288;a.capacity=a.units*512;a.ordinal=n;a.known=17;a.flags=16;
        a.request=512;a.physical=512;a.logical=512;a.source=1;a.device=3;
        g.write(a);0
    }

    // Synthetic starting state only. No call to publish, program review,
    // approval, lend, user image loader, disk driver, or credentials.
    #[no_mangle] extern "C" fn qa_prepare_view(volumes:u32,pid:u64) {
        VOLS.store(volumes,Relaxed);
        assert!(exclusive(false,|s| {
            assert!(!s.attempted && s.mounted.is_none() && s.registry.source.is_some());
            let i=inventory();
            let loc=|k:usize| Location{disk:i.disks[0],disk_uuid:i.disk_ids[0],
                partition:i.rows[k],fs_uuid:[2+2*k as u8;16]};
            let selected=Candidates{root:loc(0),home:if volumes==2 {loc(1)}else{Location::default()}};
            let artifact=Artifact{bytes:1,sha256:[0x77;32]};
            let item=Deployment{version:[0;48],kernel:artifact,early:artifact,manifest:artifact,
                root:Volume{partuuid:[1;16],fs_uuid:[2;16]},
                home:(volumes==2).then_some(Volume{partuuid:[3;16],fs_uuid:[4;16]})};
            assert!(item.encode().is_none()); // deliberately not a deployable record
            let g=Generation::issue(&mut s.last,volumes==2).unwrap();
            let epoch=Epoch{view:g.view,inventory:g.inventory};
            s.registry.pins=Some(Pins{epoch,init:Digest(PINS[2].1),mount:Digest(PINS[4].1),device:Digest(PINS[1].1)});
            s.registry.init_pid=pid;
            INVENTORY.store(g.inventory,Relaxed);ROOT_GEN.store(g.root,Relaxed);HOME_GEN.store(g.home,Relaxed);
            REGISTERED.store(true,Relaxed);VIEW.store(g.view,Ordering::Release);
            s.mounted=Some(Mounted{generation:g,record:[0;256],item,selected,inventory:i,
                 observe,inspect:Probes::v2(Some(inspect),Some(home)).unwrap(),read_only:ro,visit});
            s.attempted=true;
            true
        }));
    }
    #[no_mangle] extern "C" fn qa_registry()->u64 {
        exclusive(u64::MAX,|s|{
            if s.mounted.is_none(){return 0;}
            let Some(a)=s.registry.mount.as_ref() else{return 1;};
            assert!(a.sequence<=1);
            if a.sequence==1 {assert_eq!(a.first_deadline,200);}
            2+a.sequence+u64::from(a.pipes.ready.queued())+2*u64::from(a.pipes.ready.delivered())
        })
    }
}
