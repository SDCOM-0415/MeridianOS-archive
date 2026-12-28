// Host-only test of the unmodified parser and the read-only ext4 inspector.
// No arbitrary path, no device access; run in the suite's private directory.
use std::{fs::{self, File}, io::Read, mem::size_of, os::unix::fs::MetadataExt,
          sync::{OnceLock,atomic::{AtomicUsize, Ordering}}};
use meridian_root_probe::root_readback::{self, Member};
use meridian_gpt::{Report, os_partuuid_scan_v1};

const TOTAL: u32 = 393216;
const BLOCK: usize = 512;
const DAT: &[u8] = b"Meridian inert ROOT text only.\n";
type Guid = [u8;16];
fn id(key: &str) -> Guid {
    let value = u128::from_str_radix(&key.replace('-', ""),16).unwrap();
    value.to_be_bytes()
}
const DEVICE: &str = "391a2b3c-2745-4162-8536-6a7b9c0def10";
const ESP: &str = "84b08f67-81fe-4e53-a829-39ae487c2de3";
const ROOT: &str = "dee5084f-82f7-4e6c-89cb-e9448b14526f";
const FS: &str = "619dcce2-330a-4110-9d98-7f342c00d731";
const HOME: &str = "93c5b324-9713-4940-a952-90a31e2b1122";
const HOME_FS: &str = "c261420d-d4b4-479f-91a2-5b1aa0e65029";
const FAT: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";
const LINUX: &str = "0fc63daf-8483-4772-8e79-3d69d8477de4";

#[repr(C)]
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug)]
struct Row {first:u64, sectors:u64, ordinal:u32, number:u32, id:Guid, kind:Guid}
#[repr(C)]
#[derive(Default, Eq, PartialEq, Debug)]
struct Inventory {total:u32,shown:u32,count:u32,transport:[u8;4], disks:[Guid;4],rows:[Row;16]}
const _: () = assert!(size_of::<Inventory>() == size_of::<Report>() &&
    align_of::<Inventory>() == align_of::<Report>() && size_of::<Row>() == 56);

static DISK: OnceLock<Vec<u8>> = OnceLock::new();
static CALLS: AtomicUsize = AtomicUsize::new(0);
unsafe extern "C" fn lend(disk:u32, lba:u32, count:u32) -> *const u8 {
    const NONE: *const u8 = std::ptr::null();
    if disk != 0 || lba >= TOTAL || count > TOTAL-lba ||
       !matches!((lba,count), (0,1)|(1,1)|(393215,1)|(2,32)|(393183,32)) {return NONE;}
    CALLS.fetch_add(1, Ordering::Relaxed);
    DISK.get().and_then(|raw|raw.get(lba as usize*BLOCK..(lba+count) as usize*BLOCK))
        .map_or(NONE, |s|s.as_ptr())
}
fn scan(key:Option<&str>, status:u32) -> Inventory {
    let mut rows=Inventory::default();
    let (p,n)=key.map_or((std::ptr::null(),0), |s|(s.as_ptr(),s.len() as u32));
    // SAFETY: the C layout is fixed by v1, and lend borrows immutable
    // OnceLock bytes in bounds for the lifetime of this synchronous call.
    let rc=unsafe {os_partuuid_scan_v1(&TOTAL,1,Some(lend),p,n,(&mut rows as *mut Inventory).cast())};
    assert_eq!(rc as u32,status);
    assert_eq!(CALLS.swap(0,Ordering::Relaxed),5);
    rows
}
fn fresh(name:&str, size:usize) -> Vec<u8> {
    let m=fs::symlink_metadata(name).unwrap();
    assert!(m.is_file() && m.len()==size as u64 && m.nlink()==1 && m.mode()&0o7777==0o400);
    let f=File::open(name).unwrap();
    let o=f.metadata().unwrap();
    assert_eq!((m.dev(),m.ino()), (o.dev(),o.ino()));
    let mut v=Vec::new();
    f.take(size as u64+1).read_to_end(&mut v).unwrap();
    assert_eq!(v.len(),size);
    v
}
fn inspect(data:&[u8]) {
    let mut entries=[
        Member{path:"/",mode:0o755,body:None},
        Member{path:"/sample.txt",mode:0o644,body:Some(DAT)},
        Member{path:"/root",mode:0o700,body:None},
        Member{path:"/home",mode:0o755,body:None},
    ];
    assert!(root_readback::matches(data,id(FS),&entries));
    assert!(!root_readback::matches(data,id(ROOT),&entries));
    entries[1].body=Some(b"different\n");
    assert!(!root_readback::matches(data,id(FS),&entries));
}
fn main() {
    assert_eq!(std::env::args_os().len(),1);
    assert!(DISK.set(fresh("paired/uefi.raw",TOTAL as usize*BLOCK)).is_ok());
    let all=scan(None,0);
    assert_eq!((all.total,all.shown,all.count), (3,3,1));
    assert_eq!(all.disks,[id(DEVICE),[0;16],[0;16],[0;16]]);
    for (number, first,sectors,key,kind) in [(1,2048,126976,ESP,FAT),(2,129024,131072,ROOT,LINUX),
            (3,260096,131072,HOME,LINUX)] {
        let one=scan(Some(key),0);
        let row=Row{first,sectors,ordinal:1,number,id:id(key),kind:id(kind)};
        assert_eq!(all.rows[(number-1) as usize],row);
        assert_eq!((one.total,one.shown,one.count),(3,1,1));
        assert_eq!(one.rows[0],row);
        let lba=one.rows[0].first as usize;
        let end=lba+one.rows[0].sectors as usize;
        let region=&DISK.get().unwrap()[lba*BLOCK..end*BLOCK];
        if number==2 { inspect(region); }
        if number==3 {
            assert!(root_readback::empty_home(region,id(HOME_FS)));
            assert!(!root_readback::empty_home(region,id(FS)));
        }
        println!("parser: row {} sectors {}..{} type {} unique partuuid, confirmed",number,lba,end-1,kind);
    }
    for other in [DEVICE,FS,HOME_FS] {assert_eq!(scan(Some(other),2),Inventory::default());}
    println!("parser: 7 scans / 35 metadata reads; three absent keys returned Missing with zero report");
    println!("ext4: GPT-selected ROOT and HOME confirmed, wrong UUIDs rejected");
}
