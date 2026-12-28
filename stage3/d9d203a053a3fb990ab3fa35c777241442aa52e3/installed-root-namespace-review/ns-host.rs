
#[test]
fn independent_boot_namespace() {
    extern crate std;
    use meridian_installed_root::Artifact;
    let at=|p,f| {
        let mut a=Location::default();
        a.disk.identity=7; a.disk_uuid=[8;16]; a.partition.ordinal=1;
        a.partition.number=p as u32; a.partition.id=[p;16]; a.fs_uuid=[f;16]; a
    };
    for b in [false,true] {
        let mut e=Expected{manifest_bytes:1680,manifest_sha256:[9;32],
            root:Identity{partuuid:[1;16],fs_uuid:[2;16]},
            home:if b {Identity{partuuid:[3;16],fs_uuid:[4;16]}} else {Identity::default()},
            layout:if b {2}else{1}};
        let mut d=Deployment{version:[0;48],kernel:Artifact{bytes:1,sha256:[5;32]},
            early:Artifact{bytes:2,sha256:[6;32]},manifest:Artifact{bytes:1680,sha256:[9;32]},
            root:Volume{partuuid:[1;16],fs_uuid:[2;16]},
            home:b.then_some(Volume{partuuid:[3;16],fs_uuid:[4;16]})};
        d.version[..3].copy_from_slice(b"dev");
        let mut s=Candidates{root:at(1,2),home:if b{at(3,4)}else{Location::default()}};
        let mut g=Generation{view:20,inventory:21,root:22,home:if b{23}else{0}};
        let mut n=0usize;
        macro_rules! bad { ($slot:expr,$val:expr)=>{{ let save=$slot; $slot=$val;
            assert_eq!(namespace(&e,&d,&s,&g),0); $slot=save; n+=1; }} }
        assert_eq!(namespace(&e,&d,&s,&g),20);
        for i in 0..32 { bad!(e.manifest_sha256[i],88); bad!(d.manifest.sha256[i],88); }
        for i in 0..16 {
            bad!(e.root.partuuid[i],88); bad!(e.root.fs_uuid[i],88);
            bad!(d.root.partuuid[i],88); bad!(d.root.fs_uuid[i],88);
            bad!(s.root.partition.id[i],88); bad!(s.root.fs_uuid[i],88);
            bad!(e.home.partuuid[i],88); bad!(e.home.fs_uuid[i],88);
            bad!(s.home.partition.id[i],88); bad!(s.home.fs_uuid[i],88);
            if let Some(h)=d.home {
                bad!(d.home,Some(Volume{partuuid:[88;16],..h}));
                bad!(d.home,Some(Volume{fs_uuid:[88;16],..h}));
            }
        }
        bad!(e.manifest_bytes,1); bad!(d.manifest.bytes,1);
        bad!(e.layout,3); bad!(e.layout,3-e.layout);
        bad!(g.view,0); bad!(g.inventory,20); bad!(g.root,21); bad!(g.home,22);
        bad!(s.root.disk.identity,0); bad!(s.root.partition.ordinal,2);
        bad!(s.home.disk_uuid[0],88); bad!(s.home.disk.identity,88);
        bad!(s.home.disk.epoch,7); bad!(s.home.disk.sectors,7);
        bad!(s.home.disk.bus,7); bad!(s.home.disk.device,7); bad!(s.home.disk.function,7);
        bad!(s.home.disk.port,7); bad!(s.home.disk.transport,7);
        for i in 0..3 { bad!(s.home.disk.reserved[i],7); }
        if b { bad!(s.home.partition.ordinal,2); }
        else {
            bad!(s.home.partition.first,7); bad!(s.home.partition.sectors,7);
            bad!(s.home.partition.ordinal,7); bad!(s.home.partition.number,7);
            for i in 0..16 { bad!(s.home.partition.kind[i],7); }
        }
        assert_eq!(namespace(&e,&d,&s,&g),20);
        g.view=19; assert_eq!(namespace(&e,&d,&s,&g),19);
        assert_eq!(unsafe {os_installed_namespace_v1(&e)},0);
        assert_eq!(unsafe {os_installed_namespace_v1(core::ptr::null())},0);
        let unaligned=core::ptr::from_ref(&e).cast::<u8>().wrapping_add(1).cast::<Expected>();
        assert_eq!(unsafe {os_installed_namespace_v1(unaligned)},0);
        assert_eq!(Mounted::route(&d,b"/home2"),(false,b"/home2".as_slice()));
        assert_eq!(Mounted::route(&d,b"/home/u"),if b {(true,b"/u".as_slice())}else{(false,b"/home/u".as_slice())});
        std::println!("PASS layout {} rejected={} valid, fresh view and routing; no publication API invoked",e.layout,n);
    }
}
