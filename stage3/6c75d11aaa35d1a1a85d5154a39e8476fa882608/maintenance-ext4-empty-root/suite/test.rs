// Appended to a host-only test copy of src/kernel/ext4_probe.rs.
#[cfg(test)]
mod rootmeta {
    extern crate std;
    use super::*;
    use std::{fs::{self, File}, os::unix::fs::{FileExt, MetadataExt}, println, vec::Vec};
    use core::{mem, ptr};
    extern "C" { fn via_catalog(v:*const View,after:u32,fs:*mut u32,out:*mut Report)->u32; }

    const RU:Guid=0x619dcce2_330a_4110_9d98_7f342c00d731u128.to_be_bytes();
    const HU:Guid=0xc261420d_d4b4_479f_91a2_5b1aa0e65029u128.to_be_bytes();
    const TEXT:&[u8]=b"Meridian inert ROOT text only.\n";
    const OFFSETS:[u64;2]=[129024*512,260096*512];

    #[derive(Clone,Copy,PartialEq)]
    enum Case { Normal, Lost(usize), Replaced, Duplicate, IoMap, Link, DirCrc,
                DotLength, ParentLength, Parent, Dot, RootUser, RootGroup, RootMode }
    struct Image {
        file:File, page:Block, side:usize, test:Case, log:Vec<(u32,u32)>, seed:u32
    }
    impl Image {
        fn reset(&mut self, test:Case) { self.test=test; self.log.clear(); }
        fn get(&mut self, peer:u32,index:u32)->*const u8 {
            self.log.push((peer,index));
            if self.test==Case::Lost(self.log.len()) { return ptr::null(); }
            if peer>1 || (peer>0 && index!=0) || index>=16384 { return ptr::null(); }
            let mut side=self.side ^ peer as usize;
            if self.test==Case::Duplicate && peer==1 { side=self.side; }
            if self.test==Case::Replaced && peer==0 && index==0 && self.log.len()>1 { side^=1; }
            let b=&mut self.page;
            if self.file.read_exact_at(b, OFFSETS[side]+u64::from(index)*4096).is_err() {
                return ptr::null();
            }
            // Synthetic semantic variations affect only a borrowed, in-memory page.
            // They never change the input or the next loan of that page.
            if peer==0 && index==4 {
                let node=&mut b[256..512];
                let uuid=if side==0 {RU} else {HU};
                self.seed=crc(crc(crc(!0,&uuid),&2u32.to_le_bytes()),&node[100..104]);
                match self.test {
                    Case::RootUser=>node[2]=7, Case::RootGroup=>node[24]=9,
                    Case::RootMode=>node[0]=0xc0, Case::Link=>node[26]=3,
                    _=>return b.as_ptr(),
                }
                node[124..126].fill(0); node[130..132].fill(0);
                let sum=crc(self.seed,node).to_le_bytes();
                node[124..126].copy_from_slice(&sum[..2]); node[130..132].copy_from_slice(&sum[2..]);
            } else if peer==0 && index==260 {
                match self.test {
                    Case::DotLength=>b[4]=16, Case::ParentLength=>b[16..18].copy_from_slice(&4068u16.to_le_bytes()),
                    Case::Parent=>b[12]=11, Case::Dot=>b[8]=b'a',
                    Case::DirCrc=>{b[4092]^=1;return b.as_ptr();},
                    _=>return b.as_ptr(),
                }
                let sum=crc(self.seed,&b[..4084]).to_le_bytes();
                b[4092..4096].copy_from_slice(&sum);
            } else if peer==0 && index==3 && self.test==Case::IoMap { b[0]^=1; }
            b.as_ptr()
        }
    }
    unsafe extern "C" fn read(ctx:*mut c_void,peer:u32,index:u32)->*const u8 {
        unsafe { (&mut *ctx.cast::<Image>()).get(peer,index) }
    }
    fn blank<T>(v:&T)->bool {
        // These repr(C) reports have no padding. They were entirely initialized.
        unsafe { core::slice::from_raw_parts((v as *const T).cast::<u8>(),mem::size_of::<T>()) }
            .iter().all(|b|*b==0)
    }
    fn expected(report:&Report,uuid:Guid) {
        assert_eq!((report.uuid,report.blocks,report.uid,report.gid,report.mode),
                   (uuid,16384,0,0,0o755));
    }
    fn cat(view:&View,post:bool,status:Status,uuid:Guid) {
        let mut report=Report{uuid:[0xa5;16],blocks:5,uid:10,gid:14,mode:27};
        let mut fs=u32::MAX;
        let part=unsafe { via_catalog(view,post.into(),&mut fs,&mut report) };
        assert_eq!(part,if post{5}else{0});
        assert_eq!(fs,status as u32);
        if fs==0 { expected(&report,uuid); } else { assert!(blank(&report)); }
    }

    fn file(view:&View,path:&str,uuid:Guid,status:u32) {
        let mut out:FileReport=unsafe{mem::zeroed()};
        let mut bytes=[0xa5u8;8192];
        let mut info:FileInfo=unsafe{mem::zeroed()};
        let n=path.len() as u32;
        for op in 0..4 {
            if op==0 && path[1..].contains('/') { continue; }
            out.info.size=42;out.bytes.fill(0xa5);bytes.fill(0xa5);info.size=31;
            let result=unsafe{match op {
                0=>os_ext4_read_public_file_v1(view,path.as_ptr(),n,&mut out),
                1=>os_ext4_read_public_path_v1(view,path.as_ptr(),n,&mut out),
                2=>os_ext4_read_public_bulk_v1(view,path.as_ptr(),n,&uuid,&mut info,
                                                bytes.as_mut_ptr(),8192),
                _=>os_ext4_read_public_extent_data_v1(view,path.as_ptr(),n,&uuid,
                                                &mut info,bytes.as_mut_ptr(),8192),
            }};
            assert_eq!(result as u32,status,"path {path}, op {op}");
            let (info,data)=if op<2 {(&out.info,&out.bytes[..])} else {(&info,&bytes[..])};
            if status==0 {
                assert_eq!((info.uuid,info.size,info.mode),(uuid,TEXT.len() as u32,0o644));
                assert_eq!(&data[..TEXT.len()],TEXT);
                assert!(data[TEXT.len()..].iter().all(|b|*b==0));
            } else { assert!(blank(info) && data.iter().all(|b|*b==0)); }
        }
    }
    fn listing(view:&View,path:&str,uuid:Guid,status:u32,count:u32) {
        let mut d=DirCapture::EMPTY; d.count=12;
        let rc=unsafe{os_ext4_list_public_dir_v1(view,path.as_ptr(),path.len() as u32,&uuid,&mut d)};
        assert_eq!(rc as u32,status);
        assert_eq!(d.count,count);
        if status==0 { assert!(d.valid()); } else { assert!(blank(&d)); }
    }

    #[test]
    fn both_volumes(){
        let name=std::env::var_os("INERT_B").unwrap();
        let named=fs::symlink_metadata(&name).unwrap();
        assert!(named.is_file() && named.nlink()==1 && named.len()==201326592 && named.mode()&0o777==0o400);
        let f=File::open(&name).unwrap();
        let actual=f.metadata().unwrap();
        assert_eq!((named.dev(),named.ino()),(actual.dev(),actual.ino()));
        let mut img=Image{file:f,page:[0;4096],side:0,test:Case::Normal,log:Vec::new(),seed:0};
        let view=View{sectors:131072,peers:1,context:ptr::addr_of_mut!(img).cast(),read:Some(read)};
        for (side,uuid) in [(0,RU),(1,HU)] {
            img.side=side;
            img.reset(Case::Normal);
            let diag=cfg!(os_ext4_root_diag);
            let ok=side==0 || diag;
            cat(&view,false,if ok{Status::Ok}else{Corrupt},uuid);
            let order=[(0,0),(1,0),(0,1),(0,4),(0,2),(0,260),(0,3),(0,0)];
            let total=if ok{8}else{6};
            assert_eq!(img.log,&order[..total]);
            img.reset(Case::Normal);
            cat(&view,true,Io,uuid);
            assert_eq!(img.log,&order[..total]);
            for lost in 1..=total {
                img.reset(Case::Lost(lost)); cat(&view,false,Io,uuid);
                assert_eq!(img.log,&order[..lost]);
            }
            img.reset(Case::Duplicate);cat(&view,false,Duplicate,uuid);
            assert_eq!(img.log,&order[..2]);
            if ok {
                img.reset(Case::Replaced); cat(&view,false,Corrupt,uuid);
                assert_eq!(img.log,&order);
                img.reset(Case::IoMap);cat(&view,false,Corrupt,uuid);
                assert_eq!(img.log,&order[..7]);
            }
            for variation in [Case::DirCrc,Case::DotLength,Case::ParentLength,Case::Parent,Case::Dot,Case::Link] {
                img.reset(variation); cat(&view,false,Corrupt,uuid);
            }
            for variation in [Case::RootUser,Case::RootGroup,Case::RootMode] {
                img.reset(variation);
                if side==0 {
                    let mut raw:Report=unsafe{mem::zeroed()};
                    let mut st=u32::MAX;
                    let rc=unsafe{via_catalog(&view,0,&mut st,&mut raw)};
                    assert_eq!((rc,st),(0,0));
                    let want=match variation {
                        Case::RootUser=>(7,0,0o755),Case::RootGroup=>(0,9,0o755),
                        _=>(0,0,0o700),
                    };
                    assert_eq!((raw.uid,raw.gid,raw.mode),want);
                } else { cat(&view,false,Corrupt,uuid); }
            }
            img.reset(Case::Normal);
            let mut r:Report=unsafe{mem::zeroed()}; r.uid=29;
            let old=unsafe{os_ext4_probe_v1(&view,&mut r)};
            if side==0 {assert_eq!(old as u32,0);expected(&r,uuid);}
            else {assert_eq!(old as u32,4);assert!(blank(&r));}
            #[cfg(os_installed_system)]
            if side==1 {
                let wrong=unsafe{ext4_mount::os_ext4_probe_installed_home_v1(&view,&RU,&mut r)};
                assert_eq!(wrong as u32,9);assert!(blank(&r));
                let right=unsafe{ext4_mount::os_ext4_probe_installed_home_v1(&view,&uuid,&mut r)};
                assert_eq!(right as u32,0);expected(&r,uuid);
            }
            if side==0 {
                file(&view,"/sample.txt",uuid,0);file(&view,"/absent",uuid,7);
                file(&view,"/home/absent",uuid,4);file(&view,"/root/absent",uuid,4);
                listing(&view,"/",uuid,0,3);listing(&view,"/home",uuid,0,0);
                listing(&view,"/root",uuid,8,0);
            } else {
                file(&view,"/sample.txt",uuid,4);file(&view,"/home/absent",uuid,4);
                listing(&view,"/",uuid,0,0);listing(&view,"/home",uuid,7,0);
            }
            println!("side={side} maintenance={diag} pure-report-ok={ok} reads={total} old-status={} file and directory contracts identical",if side==0{0}else{4});
        }
    }
}
