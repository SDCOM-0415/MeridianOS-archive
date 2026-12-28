// For an external host-only test copy of ext4_mount.rs, never in the kernel.
extern crate std;
use super::*;
use std::{env, fs::File, os::unix::fs::{FileExt, MetadataExt}, println, vec::Vec};

const ROOT_ID: Guid = [0x8d, 0x57, 0x1e, 0x86, 0x58, 0x17, 0x4b, 0xfa, 0x96, 0x00, 0x15, 0x10, 0xb3, 0xa5, 0x9b, 0x14];
const HOME_ID: Guid = [0xc2, 0x61, 0x42, 0x0d, 0xd4, 0xb4, 0x47, 0x9f, 0x91, 0xa2, 0x5b, 0x1a, 0xa0, 0xe6, 0x50, 0x29];
const BODY: &[u8] = b"ordinary synthetic text only\n";
struct Image { file: File, page: Block, calls: Vec<u32> }
unsafe extern "C" fn loan(ctx:*mut c_void, peer:u32, index:u32) -> *const u8 {
    let image = unsafe { &mut *ctx.cast::<Image>() };
    if peer != 0 || index >= 16384 { return core::ptr::null(); }
    image.calls.push(index);
    if image.file.read_exact_at(&mut image.page, 4096*u64::from(index)).is_err() {
        return core::ptr::null();
    }
    image.page.as_ptr()
}
fn code<T>(out:Check<T>) -> u32 {
    match out { Ok(_)=>0, Err(e)=>e as u32 }
}
fn read_path_check(view:&View, path:&[u8]) -> u32 {
    let mut out: FileReport = unsafe { core::mem::zeroed() };
    let s=unsafe { os_ext4_read_public_path_v1(view,path.as_ptr(),path.len() as u32,&mut out) } as u32;
    if s==0 {
        assert_eq!(&out.bytes[..out.info.size as usize], BODY);
        assert_eq!(out.info.uuid, ROOT_ID);
        assert_eq!(out.info.mode,0o644);
    }
    s
}
#[test]
fn from_regular_file() {
    let kind=env::var("MRD_SAMPLE").unwrap();
    let uuid=if kind.starts_with("home-") {HOME_ID} else {ROOT_ID};
    let path="sample.img";
    let file=File::open(path).unwrap();
    let meta=file.metadata().unwrap();
    assert!(meta.is_file() && meta.nlink()==1 && meta.len()==64*1024*1024);
    let mut image=Image{file,page:[0;4096],calls:Vec::new()};
    let view=View{sectors:131072,peers:0,context:core::ptr::addr_of_mut!(image).cast(),read:Some(loan)};
    let mut report:Report=unsafe{core::mem::zeroed()};
    let public=unsafe{os_ext4_probe_v1(&view,&mut report)} as u32;
    if public==0 { assert_eq!(report.uuid,uuid); }
    let independent=if uuid==HOME_ID {
        let x=unsafe{os_ext4_probe_installed_home_v1(&view,&uuid,&mut report)} as u32;
        if x==0 {assert_eq!((report.uuid,report.uid,report.gid,report.mode),(HOME_ID,0,0,0o755));}
        x
    } else { 99 };
    let mut v=unsafe { volume(&view) }.unwrap_or_else(|_|panic!("read adapter invalid"));
    let begin_code=code(begin(&mut v,Some(uuid)));
    let budget=code(begin_bounded(&mut v,uuid));
    let mut seal=Seal::EMPTY;
    let first=image.calls.len();
    let pinned=code(pin(&mut v,uuid,&mut seal));
    let reads=image.calls.len()-first;
    if pinned==10 { assert_eq!(&image.calls[first..], &[0,1,4]); }
    let mut c=99;
    let mut a=99;
    let mut b=99;
    let mut h=99;
    let mut text=99;
    let mut nested=99;
    if pinned==0 {
        let mut map=[0u8;4096];
        image.file.read_exact_at(&mut map,2*4096).unwrap();
        let ids: Vec<u32>=(0..16384u32).filter(|i|map[(*i/8) as usize]&(1<<(*i%8))!=0).collect();
        assert!(ids.len()<=512);
        assert_eq!(seal.count as usize,ids.len());
        assert_eq!(&seal.ids[..ids.len()],ids.as_slice());
        let mut held=Volume(v.0,v.1,None,Some(&seal));
        let marker=image.calls.len();
        c=code(confirm(&mut held,&seal));
        assert_eq!(c,0);
        assert_eq!(&image.calls[marker..],ids.as_slice());
        if uuid==ROOT_ID {
            a=code(anchors(&mut held,uuid,ROOT_A));
            b=code(anchors(&mut held,uuid,ROOT_B));
            text=read_path_check(&view,b"/sample.txt");
            nested=read_path_check(&view,b"/usr/share/meridian/example.txt");
        } else {
            h=code(anchors(&mut held,uuid,HOME));
        }
    }
    if matches!(kind.as_str(), "normalized" | "count-511" | "count-512") {
        for (path,n) in [("/",7),("/bin",0),("/etc",1),("/etc/meridian",0),
                        ("/sbin",0),("/usr",1),("/usr/share",1),("/usr/share/meridian",1),
                        ("/home",0),("/root",0)] {
            let mut output=DirCapture::EMPTY;
            let rc=unsafe{os_ext4_list_public_dir_v1(&view,path.as_ptr(),path.len() as u32,&uuid,&mut output)} as u32;
            assert_eq!(rc, if path=="/root" { NotPublic as u32 } else { 0 },"{path}");
            assert_eq!(output.count,n,"{path}");
            assert!(output.valid());
        }
    }
    if kind=="home-empty" {
        let mut output=DirCapture::EMPTY;
        assert_eq!(unsafe{os_ext4_list_public_dir_v1(&view,b"/".as_ptr(),1,&uuid,&mut output)} as u32,0);
        assert!(output.valid() && output.count==0);
    }
    println!("sample={kind} public={public} unbounded={begin_code} budget={budget} pin={pinned} allocated={} pin_loans={reads} confirm={c} root_a={a} root_b={b} independent={independent} home={h} text={text} nested={nested} total={}",seal.count,image.calls.len());
}
