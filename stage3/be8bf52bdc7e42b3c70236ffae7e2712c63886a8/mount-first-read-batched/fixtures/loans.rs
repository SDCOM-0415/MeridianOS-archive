
// Direct host-only lending boundary tests, including malicious short callbacks.
struct Fixture {
    fs: *const u8, blocks: u32, single:u32, ranges:Vec<(u32,u32)>, defect:u32,
}
unsafe extern "C" fn single(p:*mut c_void,peer:u32,id:u32)->*const u8{
    let f=&mut *p.cast::<Fixture>();assert_eq!(peer,0);assert!(id<f.blocks);
    f.single+=1;f.fs.add(id as usize*4096)
}
unsafe extern "C" fn runs(p:*mut c_void,id:u32,count:u32,bytes:*mut u32)->*const u8{
    let f=&mut *p.cast::<Fixture>();assert!((1..=8).contains(&count));
    assert!(id<f.blocks&&count<=f.blocks-id);f.ranges.push((id,count));
    *bytes=match f.defect{1=>0,2=>count*4096-1,3=>count*4096+1,_=>count*4096};
    if f.defect==4{return core::ptr::null();}
    f.fs.add(id as usize*4096)
}
#[no_mangle]
pub unsafe extern "C" fn check_loans(record:*const [u8;256],fs:*const u8) {
    use core::ptr::{null,null_mut};
    let mut f=Fixture{fs,blocks:16384,single:0,ranges:Vec::new(),defect:0};
    let view=View{sectors:f.blocks*8,peers:0,context:core::ptr::addr_of_mut!(f).cast(),read:Some(single)};
    let mut seal=Seal::EMPTY;
    let mut req=Request{action:PREPARE,role:ROOT_A,seal:&mut seal,record,path:null(),length:0,
                       file:null_mut(),meta:null_mut(),dir:null_mut(),programs:null_mut()};
    let test=|r:&Request|os_ext4_mount_visit_runs_v1(&view,r,Some(runs));
    assert_ne!(test(&req),abi::OK); // no manifest on this non-bootable test volume
    assert_eq!(seal.count,263);assert!(f.single>263);assert!(f.ranges.is_empty());
    f.single=0;req.action=CONFIRM;
    assert_eq!(test(&req),abi::OK);assert_eq!(f.single,263);assert!(f.ranges.is_empty());
    let mut snap=Snapshot::EMPTY;let mut meta=Meta{supported:0,uid:0,gid:0,mode:0};
    req.file=core::ptr::addr_of_mut!(snap).cast();req.meta=core::ptr::addr_of_mut!(meta).cast();
    req.action=FILE;req.path=b"/absent".as_ptr();req.length=7;f.single=0;
    assert_eq!(test(&req),abi::NOT_FOUND);assert!(f.single>0);assert!(f.ranges.is_empty());
    let mut dir=DirCapture::EMPTY;req.dir=core::ptr::addr_of_mut!(dir).cast();
    req.file=null_mut();req.meta=null_mut();req.action=DIRECTORY;req.path=b"/".as_ptr();req.length=1;
    f.single=0;assert_eq!(test(&req),abi::OK);assert!(f.single>0);assert!(f.ranges.is_empty());
    let mut programs=Box::new([const {Program{len:0,sha256:[0;32],data:[0;IMAGE_LIMIT]}};SLOTS]);
    req.dir=null_mut();req.path=null();req.length=0;req.action=PROGRAMS;req.programs=&mut *programs;
    f.single=0;assert_ne!(test(&req),abi::OK);assert!(f.single>0);assert!(f.ranges.is_empty());
    req.programs=null_mut();
    #[cfg(os_installed_login_files)] {
       let mut records=Records{mfac:[0;120],mlpv:[0;184]};
       req.action=LOGIN_FILES;req.file=core::ptr::addr_of_mut!(records).cast();f.single=0;
       assert_ne!(test(&req),abi::OK);assert!(f.single>0);assert!(f.ranges.is_empty());
       req.file=null_mut();
    }
    req.action=RECHECK;f.single=0;
    assert_eq!(os_ext4_mount_visit_runs_v1(&view,&req,None),abi::IO);
    assert_eq!(f.single,0);assert!(f.ranges.is_empty());
    assert_eq!(test(&req),abi::OK);assert_eq!(f.single,17);assert_eq!(f.ranges.len(),33);
    for defect in 1..=4{
       f.ranges.clear();f.single=0;f.defect=defect;
       assert_eq!(test(&req),abi::IO);assert_eq!(f.single,17);assert_eq!(f.ranges,[(0,8)]);
    }
    f.defect=0;f.ranges.clear();f.single=0;
    let mut v=volume(&view).unwrap_or_else(|_|panic!());
    // Synthetic IDs exercise the range algorithm separately from pin/anchors.
    for shape in [vec![0],(0..8).collect(),(0..9).collect(),(0..512).collect(),
        (0..512).map(|n|n*2).collect(),vec![0,2,3,4,5,9,10,11,12,13,14,15,16,17,16383],
        (16376..16384).collect()]{
       let mut s=Seal::EMPTY;
       for (i,&id) in shape.iter().enumerate(){
           s.ids[i]=id;s.count+=1;
           let page=core::slice::from_raw_parts(fs.add(id as usize*4096),4096);
           s.hashes[i]=ext4_system::digest(page).unwrap();
       }
       f.ranges.clear();assert!(confirm_runs(&mut v,&s,runs).is_ok());
       let got=f.ranges.iter().flat_map(|(a,n)| *a..*a+*n).collect::<Vec<u32>>();
       assert_eq!(got,shape);
       let expected=shape.chunk_by(|a,b|*a+1==*b).map(|chunk|chunk.len().div_ceil(8)).sum::<usize>();
       assert_eq!(f.ranges.len(),expected);
    }
    f.ranges.clear();
    for bad in [vec![],vec![0,0],vec![7,2],vec![1,2,16384],vec![u32::MAX],vec![1;513]]{
       let mut s=Seal::EMPTY;s.count=bad.len() as u32;
       for (slot,id) in s.ids.iter_mut().zip(&bad){*slot=*id;}
       assert!(confirm_runs(&mut v,&s,runs).is_err());assert!(f.ranges.is_empty());
    }
    assert_eq!(f.single,0);
    println!("exact RECHECK only; login_files={} non-RECHECK stays single, null reader + 4 bad loans, 7 shapes, 6 malformed seals PASS",cfg!(os_installed_login_files));
}
