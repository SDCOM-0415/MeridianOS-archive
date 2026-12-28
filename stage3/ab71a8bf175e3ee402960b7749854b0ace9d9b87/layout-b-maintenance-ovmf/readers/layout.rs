// Test-only child of a private copy of the read-only ext4 module.
// No deployment record, mount, user process or publication.
extern crate std;
use super::*;
use std::{fs::{self,File}, os::unix::fs::{FileExt,MetadataExt}, println, vec::Vec};

const ROOT_ID: Guid = 0x619dcce2_330a_4110_9d98_7f342c00d731u128.to_be_bytes();
const HOME_ID: Guid = 0xc261420d_d4b4_479f_91a2_5b1aa0e65029u128.to_be_bytes();
const DATA: &[u8] = b"Meridian inert ROOT text only.\n";
const R: u64=129024*512;
const H: u64=260096*512;

struct Image {
    file: File, page: Block, main: u64, other: Option<u64>,
    reads: Vec<u32>, peer_reads: usize, missing: bool,
}

unsafe extern "C" fn loan(ctx:*mut c_void, peer:u32, index:u32)->*const u8 {
    let image=unsafe{&mut *ctx.cast::<Image>()};
    let loc=match (peer,index) {
        (0,0..=16383)=>{image.reads.push(index);image.main+4096*u64::from(index)},
        (1,0) if image.other.is_some() && !image.missing=>{
            image.peer_reads+=1;
            image.other.unwrap_or(0)
        }
        _=>return core::ptr::null(),
    };
    if image.file.read_exact_at(&mut image.page,loc).is_err() {return core::ptr::null();}
    image.page.as_ptr()
}

fn test_volume(name:&str, role:u32) {
    let path=if role==ROOT_A {"disk/uefi.raw"} else {"paired/uefi.raw"};
    let named=fs::symlink_metadata(path).unwrap();
    assert!(named.is_file() && named.nlink()==1 && named.mode()&0o7777==0o400);
    assert_eq!(named.len(),if role==ROOT_A {134217728} else {201326592});
    let file=File::open(path).unwrap();
    let m=file.metadata().unwrap();
    assert_eq!((m.dev(),m.ino()),(named.dev(),named.ino()));
    let (main,other,uuid)=match role {
        ROOT_A=>(R,None,ROOT_ID),
        ROOT_B=>(R,Some(H),ROOT_ID),
        HOME=>(H,Some(R),HOME_ID),
        _=>unreachable!()
    };
    let mut image=Image{file,page:[0;4096],main,other,reads:Vec::new(),peer_reads:0,missing:false};
    let view=View{sectors:131072,peers:u32::from(other.is_some()),
                  context:core::ptr::addr_of_mut!(image).cast(),read:Some(loan)};
    let mut report:Report=unsafe{core::mem::zeroed()};
    if role==HOME {
        // Empty HOME has a canonical long ".." entry accepted by the role reader,
        // but not the generic file-oriented metadata probe.
        let generic=unsafe{os_ext4_probe_v1(&view,&mut report)};
        assert!(matches!(generic, Status::Corrupt));
        assert_eq!(report.uuid,[0;16]);
        println!("B HOME: generic probe Corrupt, no UUID; comparing installed HOME reader separately");
    }
    let result=unsafe{
        if role==HOME {os_ext4_probe_installed_home_v1(&view,&uuid,&mut report)}
        else {os_ext4_probe_v1(&view,&mut report)}
    };
    assert_eq!(result as u32,0);
    assert_eq!((report.uuid,report.uid,report.gid,report.mode,report.blocks),(uuid,0,0,0o755,16384));
    let mut v=unsafe{volume(&view)}.unwrap_or_else(|_|panic!("view"));
    assert!(begin_bounded(&mut v,uuid).is_ok());
    assert!(matches!(begin_bounded(&mut v,if role==HOME{ROOT_ID}else{HOME_ID}),Err(Identity)));
    let mut seal=Seal::EMPTY;
    assert!(pin(&mut v,uuid,&mut seal).is_ok());
    let mut bitmap=[0u8;4096];
    image.file.read_exact_at(&mut bitmap,main+2*4096).unwrap();
    let ids:Vec<u32>=(0..16384).filter(|i|bitmap[(*i/8) as usize]&(1<<(*i%8))!=0).collect();
    assert_eq!(ids.len(),if role==HOME{261}else{264});
    assert_eq!(seal.count as usize,ids.len());
    assert_eq!(&seal.ids[..ids.len()],ids.as_slice());
    let mut held=Volume(v.0,v.1,None,Some(&seal));
    let index=image.reads.len();
    assert!(confirm(&mut held,&seal).is_ok());
    assert_eq!(&image.reads[index..],ids.as_slice());
    assert!(anchors(&mut held,uuid,role).is_ok());
    let lookup=|path:&str,n:u32|{
        let mut output=DirCapture::EMPTY;
        let status=unsafe{os_ext4_list_public_dir_v1(&view,path.as_ptr(),path.len() as u32,&uuid,&mut output)};
        assert_eq!(status as u32,0);
        assert!(output.valid() && output.count==n);
    };
    if role==HOME {
        lookup("/",0);
    } else {
        lookup("/",3);
        lookup("/home",0);
        let mut out: FileReport=unsafe{core::mem::zeroed()};
        let path=b"/sample.txt";
        let s=unsafe{os_ext4_read_public_path_v1(&view,path.as_ptr(),path.len() as u32,&mut out)};
        assert_eq!(s as u32,0);
        assert_eq!(&out.bytes[..out.info.size as usize],DATA);
        assert_eq!((out.info.uuid,out.info.mode),(ROOT_ID,0o644));
    }
    if other.is_some() {
        assert!(image.peer_reads>0);
        image.missing=true;
        assert!(matches!(anchors(&mut held,uuid,role),Err(Io)));
    } else {
        assert_eq!(image.peer_reads,0);
    }
    println!("{name}: probe, budget, pin + confirm={}, anchors, directory and UUID checks passed; peer reads={} peer loss checked={}",seal.count,image.peer_reads,other.is_some());
}

#[test]
fn regular_immutable_files() {

    test_volume("B ROOT",ROOT_B);
    test_volume("B HOME",HOME);
}
