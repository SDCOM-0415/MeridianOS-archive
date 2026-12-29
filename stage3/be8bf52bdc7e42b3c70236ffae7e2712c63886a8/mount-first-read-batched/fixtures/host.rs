#![allow(dead_code, unused_attributes)]
#[path="kernel/module.rs"] mod registry;
#[path="kernel/partuuid.rs"] mod partitions;
#[path="kernel/ext4_probe.rs"] mod ext4;
#[path="kernel/installed_io.rs"] mod io;
#[path="boot/installed/reader.rs"] mod reader;
use meridian_installed_root::{Artifact,Deployment,Volume};
use io::Seal;
use std::ffi::CString;
unsafe extern "C" {
 fn fixture_open(name:*const i8);
 fn fixture_bounds();
 fn check_loans(record:*const [u8;256],fs:*const u8);
 fn start_provider(mode:u32);
 fn stop_provider();
 fn check_sample(record:*const [u8;256],seals:*mut [Seal;2],mode:u32);
 fn os_installed_sha256_v1(buf:*const u8,n:u32,out:*mut [u8;32])->bool;
}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();
 let home=args[1]=="2";
 let mode:u32=args[2].parse().unwrap();
 let dir=std::path::Path::new(&args[3]);
 let disk=CString::new(dir.join(format!("disk{}",args[1])).to_str().unwrap()).unwrap();
 let mut v=[0;48]; v[..3].copy_from_slice(b"dev");
 // Codec-only inputs: deliberately no bootloader, deployed programs or authorization.
 let blank=Artifact{bytes:1,sha256:[0x89;32]};
 let item=Deployment{version:v,kernel:blank,early:blank,manifest:Artifact{bytes:meridian_installed_root::system_manifest::SIZE as u64,..blank},
   root:Volume{partuuid:[0x11;16],fs_uuid:[0x21;16]},
   home:home.then_some(Volume{partuuid:[0x12;16],fs_uuid:[0x22;16]})};
 let record=item.encode().unwrap();
 let mut seals=[Seal::EMPTY,Seal::EMPTY];
 for (i,p) in ["root","home"].iter().enumerate(){
   if i==1 && !home{break;}
   let data=std::fs::read(dir.join(p)).unwrap();
   if !home && i==0 && mode==1 { unsafe{check_loans(&record,data.as_ptr())}; }
   let seal=&mut seals[i];
   for (index,page) in data.chunks_exact(4096).enumerate(){
     if data[2*4096+index/8]&(1<<(index%8))==0{continue;}
     let pos=seal.count as usize;
     seal.ids[pos]=index as u32;
     assert!(unsafe{os_installed_sha256_v1(page.as_ptr(),4096,&mut seal.hashes[pos])});
     seal.count+=1;
   }
   assert_eq!(seal.count,[263,261][i]);
 }
 println!("Host only: layout={} mode={mode}",args[1]);
 unsafe{
  fixture_open(disk.as_ptr());
  start_provider(mode);
  check_sample(&record,&mut seals,mode);
  fixture_bounds();
  stop_provider();
 }
}
