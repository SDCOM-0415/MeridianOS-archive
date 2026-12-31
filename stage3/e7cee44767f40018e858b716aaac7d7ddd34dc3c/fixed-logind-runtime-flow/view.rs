
// Host model: run real Mounted::sample/Registry::step and private handoff.
// Only inventory, ext4 callbacks and geometry below are synthetic.
mod host_view {
    use super::*;
    use crate::selection as select;
    use select::{Candidates, Deployment, Drive,
        Inventory, Location, Partition, Report, installed_io::{Request as Visit, RECHECK}};
    const TWO: bool = cfg!(host_b);
    extern "C" {
        fn host_record(p:*mut u8);
        fn sampled_volume();
        static os_installed_policy_pins_v1: [[u8;32];5];
    }
    const fn record() -> [u8;256] {
        let mut d=[0;256];
        let mut i=0;
        while i<7 { d[i]=b"MRDROOT"[i];i+=1; }
        d[8]=1;d[11]=1;d[12]=0x64;d[13]=0x86;d[14]=1;d[15]=if TWO {2} else {1};d[16]=3;
        d[24]=100;d[25]=101;d[26]=118;
        d[72]=1;d[80]=1;d[112]=1;d[120]=2;d[152]=1;d[160]=3;
        i=192;
        while i<if TWO {256} else {224} { d[i]=(i/16) as u8;i+=1; }
        d
    }
    #[no_mangle] static os_installed_root_slot_v1:[u8;256]=record();
    fn part(i: u32) -> Partition {
        Partition { first: 16+1024*u64::from(i), sectors:1024, ordinal:1, number:i+1,
                    id:[12+2*i as u8;16], kind:[0x22;16] }
    }
    fn disk() -> Drive { Drive { identity:55, sectors:8192, epoch:1, transport:1, ..Drive::default() } }
    fn at(i:u32) -> Location {
        Location {disk:disk(), disk_uuid:[5;16], partition:part(i), fs_uuid:[13+2*i as u8;16]}
    }
    unsafe extern "C" fn scan(out:*mut Inventory)->bool {
        assert!(os_scheduler_service_context_v1());
        let s=&mut *out;
        s.count=1;s.total=if TWO {2} else {1};s.shown=s.total;s.disks[0]=disk();
        s.disk_ids[0]=[5;16];s.transport[0]=1;s.rows[0]=part(0);if TWO{s.rows[1]=part(1);}

        true
    }
    unsafe extern "C" fn probe(p:*const c_char,n:u32,status:*mut u32,out:*mut Report)->u32 {
        assert_eq!(n,36);*status=0;
        let home=core::slice::from_raw_parts(p.cast::<u8>(),36)==select::key(&part(1).id);
        (*out).uuid=if home {[15;16]}else{[13;16]};(*out).blocks=64;

        0
    }
    unsafe extern "C" fn ro(_: *const Location)->bool {true}
    unsafe extern "C" fn visit(_: *const c_char,_:u32,q:*const Visit)->i32 {
        assert!(os_scheduler_service_context_v1());
        if (*q).action==RECHECK {
            sampled_volume();
        } else if (*q).action==5 {
            let data:[&[u8];5]=[
                include_bytes!(concat!(env!("BIN"),"/native-mrdsh/mrdsh")),
                include_bytes!(concat!(env!("BIN"),"/native-deviced/deviced")),
                include_bytes!(concat!(env!("BIN"),"/native-init/init")),
                include_bytes!(concat!(env!("BIN"),"/native-logind/logind")),
                include_bytes!(concat!(env!("BIN"),"/native-mountd/mountd")),
            ];
            for ((dst,src),digest) in (*(*q).programs).iter_mut().zip(data).zip(os_installed_policy_pins_v1) {
                dst.len=src.len() as u32;
                dst.data[..src.len()].copy_from_slice(src);
                dst.sha256=digest;
            }
        } else if (*q).action==7 {
            assert!(!(*q).file.is_null());
            host_record((*q).file.cast());
        } else {assert!(matches!((*q).action,1 | 2));}
        0
    }
    #[no_mangle]
    unsafe extern "C" fn os_storage_geometry_v1(i:u32,p:*mut super::super::Geometry)->i32 {
        assert_eq!(i,1);assert!(os_scheduler_service_context_v1());
        let g=&mut *p;g.ordinal=1;g.known=17;g.flags=16;g.request=512;
        g.units=8192;g.capacity=512*8192;g.source=1;0
    }
    #[no_mangle]
    unsafe extern "C" fn host_mount() {
        assert!(Deployment::decode(&os_installed_root_slot_v1).is_some());
        let locations=Candidates{root:at(0),home:if TWO {at(1)}else{Location::default()}};
        let e=super::super::super::os_installed_publish_v1(&os_installed_root_slot_v1,&locations,
            Some(scan),Some(probe),Some(ro),Some(visit));
        assert!(e.is_null());
        assert!(exclusive(false, |s|{
            let v=s.mounted.as_ref().unwrap();
            let pages=&mut *IMAGES.0.get();
            for (p,pin) in pages.iter_mut().zip(&os_installed_policy_pins_v1){p.sha256=*pin;}
            s.registry.pin(v,pages);
            s.registry.init_pid=1;
            true
        }));
    }
}
