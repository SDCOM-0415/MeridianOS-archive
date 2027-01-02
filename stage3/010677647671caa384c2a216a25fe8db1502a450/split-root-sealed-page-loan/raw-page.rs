extern crate meridian_provider;
use core::{cell::UnsafeCell,ffi::c_void};
use std::{fs::File,os::unix::{fs::FileExt,io::AsRawFd},sync::atomic::{AtomicU32,Ordering::Relaxed},sync::OnceLock};
use meridian_pair_reader::{View,SplitRootSeal,split_home_identity_v1};
use meridian_installed_root::Deployment;
const ROOT_FS:[u8;16]=0xdaa2f219878654e080ca6310d16f0934u128.to_be_bytes();
const HOME_FS:[u8;16]=0x93148d2a736947f7a3de19198121c450u128.to_be_bytes();
const ROOT_PART:[u8;16]=0x187f0bfc1b9f5e6c9a774e5fd4438890u128.to_be_bytes();
const HOME_PART:[u8;16]=0xf7dc61ac8cfd44eeabb9dc4893fd1c91u128.to_be_bytes();
const SYSTEM_DISK:[u8;16]=0x518ea47d5d80439094234e1f36442810u128.to_be_bytes();
const HOME_DISK:[u8;16]=0xd3147f44d2444a32a3461b945ed50461u128.to_be_bytes();
const EFI:[u8;16]=0xc12a7328f81f11d2ba4b00a0c93ec93bu128.to_be_bytes();
const LINUX:[u8;16]=0x0fc63daf848347728e793d69d8477de4u128.to_be_bytes();
const ESP_PART:[u8;16]=0xf45ea5d04a684df58ff4d4e4732b534bu128.to_be_bytes();
static DISKS:OnceLock<[File;2]>=OnceLock::new();
static GPT:AtomicU32=AtomicU32::new(0);
static READS:[AtomicU32;2]=[AtomicU32::new(0),AtomicU32::new(0)];
thread_local! {static DATA:UnsafeCell<[u8;16384]>=const{UnsafeCell::new([0;16384])};}
#[repr(C)]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Row{first:u64,sectors:u64,ordinal:u32,number:u32,id:[u8;16],kind:[u8;16]}
#[repr(C)]
struct Report{total:u32,shown:u32,count:u32,transport:[u8;4],disks:[[u8;16];4],rows:[Row;16]}
#[repr(C)]
struct BoundView{sectors:u32,peers:u32,context:*mut c_void,read:unsafe extern "C" fn(*mut c_void,u32,u32)->*const u8}
extern "C"{
 fn os_partuuid_scan_v1(c:*const u32,n:u32,read:Option<unsafe extern "C" fn(u32,u32,u32)->*const u8>,key:*const u8,len:u32,out:*mut Report)->u32;
 fn flock(fd:i32,operation:i32)->i32;
}
#[link(name="crypto")]
extern "C" {fn SHA256(src:*const u8,len:usize,dst:*mut u8)->*mut u8;}
#[no_mangle] unsafe extern "C" fn os_installed_sha256_v1(src:*const u8,len:u32,dst:*mut[u8;32])->bool{
 !unsafe{SHA256(src,len as usize,dst.cast())}.is_null()
}
fn read(dev:usize,n:u64,len:usize)->*const u8{
 DATA.with(|p|{
  let b=unsafe{&mut *p.get()};
  let Some(dst)=b.get_mut(..len) else{return core::ptr::null();};
  if DISKS.get().unwrap()[dev].read_exact_at(dst,n*512).is_ok(){dst.as_ptr()}else{core::ptr::null()}
 })
}
unsafe extern "C" fn read_gpt(dev:u32,at:u32,n:u32)->*const u8{
 if dev>=2||!matches!(n,1|32){return core::ptr::null();}
 GPT.fetch_add(1,Relaxed);
 read(dev as usize,at.into(),n as usize*512)
}
unsafe extern "C" fn page(ctx:*mut c_void,peer:u32,index:u32)->*const u8{
 if peer!=0 || index>=16384 {return core::ptr::null();}
 let dev=unsafe{*ctx.cast::<usize>()};
 if dev==1 && index!=0{return core::ptr::null();}
 READS[dev].fetch_add(1,Relaxed);
 read(dev,[129024,2048][dev]+u64::from(index)*8,4096)
}
fn main(){
 let args:Vec<_>=std::env::args().collect();
 let f=[File::open(&args[1]).unwrap(),File::open(&args[2]).unwrap()];
 #[cfg(unix)] {use std::os::unix::fs::MetadataExt;let a=f[0].metadata().unwrap();let b=f[1].metadata().unwrap();
 assert!(a.file_type().is_file() && b.file_type().is_file());assert_ne!((a.dev(),a.ino()),(b.dev(),b.ino()));
 }
 let sectors=[262144,135168];for (i,q) in f.iter().enumerate(){assert_eq!(q.metadata().unwrap().len(),u64::from(sectors[i])*512);assert_eq!(unsafe{flock(q.as_raw_fd(),2|4)},0);}
 DISKS.set(f).unwrap();
 let mut r=std::mem::MaybeUninit::uninit();
 assert_eq!(unsafe{os_partuuid_scan_v1(sectors.as_ptr(),2,Some(read_gpt),core::ptr::null(),0,r.as_mut_ptr())},0);
 let r=unsafe{r.assume_init()};assert_eq!((r.total,r.shown,r.count),(3,3,2));
 assert_eq!(r.disks[..2],[SYSTEM_DISK,HOME_DISK]);
 assert_eq!(r.rows[..3],[
 Row{first:2048,sectors:126976,ordinal:1,number:1,id:ESP_PART,kind:EFI},
 Row{first:129024,sectors:131072,ordinal:1,number:2,id:ROOT_PART,kind:LINUX},
 Row{first:2048,sectors:131072,ordinal:2,number:1,id:HOME_PART,kind:LINUX}]);
 let mut marker=[0;512];DISKS.get().unwrap()[1].read_exact_at(&mut marker,34*512).unwrap();assert_eq!(marker,[0;512]);
 let d029:[u8;256]=std::fs::read(&args[3]).unwrap().try_into().unwrap();
 let rec=Deployment::decode(&d029).unwrap();let home=rec.home.unwrap();
 assert_eq!((rec.root.partuuid,rec.root.fs_uuid,home.partuuid,home.fs_uuid),(ROOT_PART,ROOT_FS,HOME_PART,HOME_FS));
 let scenario=&args[4];
 let mut a=0usize;let mut b=1usize;
 let sys=BoundView{sectors:131072,peers:1,context:(&mut a as *mut usize).cast(),read:page};
 let data=BoundView{sectors:131072,peers:1,context:(&mut b as *mut usize).cast(),read:page};
 let s=(&sys as *const BoundView).cast::<View>();let h=(&data as *const BoundView).cast::<View>();
 // This is a guarded *host fixture* using immutable bytes and two
 // exclusive file locks. No guest custodian or boot admission is issued.
 let mut pin=unsafe{SplitRootSeal::reserve(&d029,16384)}.unwrap();
 assert!(unsafe{pin.prepare(s)});
 let prep=READS[0].load(Relaxed);
 let mut out=[0xa7;4096];
 if scenario=="unconfirmed" {
     let before=READS[0].load(Relaxed);
     assert!(!unsafe{pin.read_confirmed(s,0,&mut out)});
     assert_eq!(out,[0;4096]);
     assert_eq!(READS[0].load(Relaxed),before);
     assert!(!unsafe{pin.confirm(s)});
     assert_eq!(READS[0].load(Relaxed),before);
     println!("unconfirmed page withheld, zeroed, no further I/O");
     return
 }

 assert!(unsafe{split_home_identity_v1(h,(HOME_FS,16384))});
 assert!(unsafe{pin.confirm(s)});
 let confirm=READS[0].load(Relaxed)-prep;
 println!("Two independently fixed raw images matched exact GPT rows, ROOT_B seal and HOME geometry; GPT={} ROOT prepare={} ROOT confirm={} HOME identity={}",
    GPT.load(Relaxed),prep,confirm,READS[1].load(Relaxed));
 assert!(prep+33<=512 && confirm+33<=512);assert_eq!(READS[1].load(Relaxed),2);
 let before=READS[0].load(Relaxed);
 let block=match scenario.as_str() {"allocated"=>303,"free"=>263,"boundary"=>16384,_=>panic!("unknown case")};
 let ok=scenario=="allocated";
 assert_eq!(unsafe{pin.read_confirmed(s,block,&mut out)},ok);
 assert_eq!(READS[0].load(Relaxed)-before,u32::from(ok));
 assert_eq!(READS[1].load(Relaxed),2);
 if ok {
     let mut expected=[0u8;4096];
     DISKS.get().unwrap()[0].read_exact_at(&mut expected,129024*512+u64::from(block)*4096).unwrap();
     assert_eq!(out,expected);
 } else {
     assert_eq!(out,[0;4096]);
     assert!(!unsafe{pin.read_confirmed(s,0,&mut out)});
     assert_eq!(READS[0].load(Relaxed),before);
     assert_eq!(out,[0;4096]);
 }
 println!("{} exact raw GPT/ROOT_B content verified, ROOT loan I/O delta={}",scenario,READS[0].load(Relaxed)-before);

}
