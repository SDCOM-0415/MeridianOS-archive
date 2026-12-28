//! Standalone host-only test for the exported DATA ABI. No filesystem I/O.
extern crate provider as fat;
use std::{cell::RefCell, collections::BTreeMap, ffi::c_void, mem::size_of, ptr};

type Block = [u8; 512];
const A: u32 = 32;
const B: u32 = A + 1024;
const DIR: u32 = B + 1024;
const END: u32 = 0x0fff_ffff;
const OFFLINE: &str = "FAT32 DATA damaged or I/O failed; offline.\n";
const SAVED: &str = "Saved to FAT32 DATA.\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step { Read(u32), Write(u32), Flush }
use Step::*;
enum Fault { Io, Uncertain, WrongByte(usize) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode { Existing }
use Mode::*;

#[derive(Default)]
struct Bus {
    blocks: BTreeMap<u32, Block>,
    events: Vec<Step>,
    fault: Option<(usize, Fault)>,
}
impl Bus {
    fn event(&mut self, step: Step) -> Option<Fault> {
        self.events.push(step);
        if self.fault.as_ref().is_some_and(|(n,_)| *n + 1 == self.events.len()) {
            return self.fault.take().map(|x| x.1);
        }
        None
    }
    fn block(&self, sector: u32) -> Block {
        self.blocks.get(&sector).copied().unwrap_or([0;512])
    }
}
thread_local! { static BUS: RefCell<Bus> = RefCell::new(Bus::default()); }
fn bus<T>(f:impl FnOnce(&mut Bus)->T) -> T { BUS.with(|d|f(&mut d.borrow_mut())) }
fn block(s:u32) -> Block { bus(|d|d.block(s)) }
fn log() -> Vec<Step> { bus(|d|d.events.clone()) }
fn clear() { bus(|d| { d.events.clear(); assert!(d.fault.is_none()); }); }

#[repr(C)]
struct Io {
    version:u32, size:u32, device:extern "C" fn(*mut u64)->bool,
    read:extern "C" fn(u32,*mut u8)->bool,
    write:extern "C" fn(u32,*const u8)->bool,
    flush:extern "C" fn()->bool,
}
extern "C" fn device(n:*mut u64)->bool { unsafe { n.write(126976); } true }
extern "C" fn read(s:u32, out:*mut u8)->bool {
    assert!(s<126976);
    bus(|d| {
        let bytes = match d.event(Read(s)) {
            Some(Fault::Io) => return false,
            Some(Fault::WrongByte(j)) => { let mut b=d.block(s); b[j]^=1; b },
            Some(Fault::Uncertain) => unreachable!(),
            None => d.block(s),
        };
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), out, 512); }
        true
    })
}
extern "C" fn write(s:u32, input:*const u8)->bool {
    assert!((32..126976).contains(&s));
    bus(|d| {
        let result = match d.event(Write(s)) {
            Some(Fault::Io) => return false,
            Some(Fault::Uncertain) => false,
            Some(Fault::WrongByte(_)) => unreachable!(),
            None => true,
        };
        d.blocks.insert(s, unsafe { input.cast::<Block>().read() });
        result
    })
}
extern "C" fn flush()->bool { bus(|d|d.event(Flush).is_none()) }
extern "C" fn emit(ctx:*mut c_void, p:*const u8, n:usize) {
    unsafe { (*ctx.cast::<Vec<u8>>()).extend_from_slice(std::slice::from_raw_parts(p,n)); }
}
fn mount() {
    let io = Io {version:1, size:size_of::<Io>() as u32, device, read, write, flush};
    assert_eq!(size_of::<Io>(), size_of::<fat::RawIo>());
    assert!(unsafe { fat::os_fat32_mount_v1(ptr::from_ref(&io).cast()) }, "fixture mount failed: {:?}",log());
    for i in 0..2 { fat::os_fat32_open_v1(i); }
}
fn cmd(vt:u32, text:&str) -> String {
    let mut out = Vec::new();
    assert!(unsafe { fat::os_fat32_command_v1(vt,text.as_ptr(),text.len(),1,Some(emit),ptr::from_mut(&mut out).cast()) });
    String::from_utf8(out).unwrap()
}
#[repr(C)]
struct Snapshot { n:u32, bytes:[u8;1024] }
fn check(path:&str, expected:Option<&[u8]>) {
    let mut out = Snapshot { n:0, bytes:[0;1024] };
    let rc = unsafe { fat::os_fat32_snapshot_v1(path.as_ptr(),path.len() as u32,ptr::from_mut(&mut out).cast()) };
    if let Some(want)=expected {
        assert_eq!(rc,0); assert_eq!(&out.bytes[..out.n as usize],want);
    } else { assert_eq!(rc,-4); }
}

fn put(b:&mut Block, at:usize, v:u32) { b[at..at+4].copy_from_slice(&v.to_le_bytes()); }
fn get(b:&Block, at:usize) -> u32 { u32::from_le_bytes(b[at..at+4].try_into().unwrap()) }
fn entry(b:&mut Block, i:usize, name:u8, c:u8, len:u32) {
    let p=i*32;
    b[p..p+11].copy_from_slice(b"A       TXT");
    b[p]=name; b[p+11]=32; b[p+26]=c; put(b,p+28,len);
}
fn reset(m:Mode) {
    fat::os_fat32_unmount_v1();
    let mut d=Bus::default();
    let mut boot=[0;512];
    boot[12]=2; boot[13]=1; boot[14]=32; boot[16]=2; boot[21]=0xf8;
    put(&mut boot,32,126976); put(&mut boot,36,1024); put(&mut boot,44,2);
    boot[48]=1; boot[50]=6; boot[67..71].copy_from_slice(b"MRDD");
    boot[510]=0x55; boot[511]=0xaa; d.blocks.insert(0,boot); d.blocks.insert(6,boot);
    let mut info=[0;512];
    for (index,v) in [(0,0x41615252),(484,0x61417272),(488,u32::MAX),(492,u32::MAX),(508,0xaa550000)] { put(&mut info,index,v); }
    d.blocks.insert(1,info); d.blocks.insert(7,info);
    let mut fat=[0;512]; let mut dir=[0;512];
    for c in [0,1,2,5,6] { put(&mut fat,c*4,END); }
    if m==Existing {
        entry(&mut dir,0,b'A',3,600); put(&mut fat,12,4); put(&mut fat,16,END);
        d.blocks.insert(DIR+1,[b'o';512]); d.blocks.insert(DIR+2,[b'o';512]);
    }
    for i in 0..2 {
        entry(&mut dir, i+1, b'B'+i as u8, 5+i as u8, 7);
        d.blocks.insert(DIR+3+i as u32,[b'b'+i as u8;512]);
    }
    d.blocks.insert(A,fat); d.blocks.insert(B,fat); d.blocks.insert(DIR,dir);
    bus(|b|*b=d);
    mount(); clear();
}
fn take(case:usize) -> (u32,String) {
 let (p,dir,recur)=[("F0",false,false),("B.TXT",false,false),("A.TXT",false,false),("SUB",true,false),("SUB",false,true)][case];
 let mut out=Vec::new();
 let n=unsafe {fat::os_fat32_remove_path_v1(1,p.as_ptr(),p.len(),recur,false,dir,1,Some(emit),ptr::from_mut(&mut out).cast())};
 (n,String::from_utf8(out).unwrap())
}
fn prepare(c:usize){
    reset(Existing);
    if c==5 {assert_eq!(cmd(0,"mkdir SUB"),"");}
    if c==2 {assert!(cmd(0,"edit A.TXT").contains(":wq"));}
    // A second VT draft must be cancelled on a volume-level uncertainty.
    assert!(cmd(1,"edit OTHER").contains(":wq"));
    clear();
}
fn perform(c:usize)->(bool,String){
    if c==7 {
        let (count,msg)=take(2);
        return (count==1,msg);
    }
    let msg=cmd(0,["touch NEW.TXT","write A.TXT hello",":wq","cp A.TXT NEW.TXT",
                  "mv A.TXT NEW.TXT","mv A.TXT SUB/NEW.TXT","mkdir SUB","unused"][c]);
    (msg==if c==2{SAVED}else{""},msg)
}
fn main(){
    let candidate=std::env::args().nth(1).as_deref()!=Some("before");
    let mut rejected=0;
    for c in 0..8 {
        prepare(c);
        assert!(perform(c).0);
        let trace=log();
        let writes:Vec<_>=trace.iter().filter(|s|!matches!(s,Read(_))).copied().collect();
        println!("c={c} mutating trace {writes:?}");
        let commits:Vec<(usize,u32)>=trace.windows(2).enumerate().filter_map(|(j,w)|
            if let [Write(lba),Flush]=*w { (lba>=DIR &&
                (lba==DIR || c==5 && lba==DIR+5)).then_some((j,lba)) } else {None}).collect();
        assert_eq!(commits.len(), if c==5{2}else{1},"c={c} {trace:?}");
        for &(i,lba) in &commits{
            if candidate {assert_eq!(trace[i+2],Read(lba));}
            for (j,fault) in [(i,Fault::Io),(i,Fault::Uncertain),(i+1,Fault::Io)] {
                prepare(c);
                bus(|d|d.fault=Some((j,fault)));
                let (ok,msg)=perform(c);
                assert!(!ok);assert_eq!(msg,OFFLINE);
                assert_eq!(log(),trace[..=j]);
                assert!(!fat::os_fat32_editing_v1(0));assert!(!fat::os_fat32_editing_v1(1));
                assert_eq!(cmd(1,"cat C.TXT"),"FAT32 DATA unavailable.\n");assert_eq!(log(),trace[..=j]);
                rejected+=1;
            }
            if candidate {
                for fault in [Fault::Io,Fault::WrongByte(0),Fault::WrongByte(32),Fault::WrongByte(511)]{
                    prepare(c);
                    bus(|d|d.fault=Some((i+2,fault)));
                    let (ok,msg)=perform(c);
                    assert!(!ok);assert_eq!(msg,OFFLINE);
                    assert_eq!(log(),trace[..=i+2]);
                    assert!(!fat::os_fat32_editing_v1(0));assert!(!fat::os_fat32_editing_v1(1));
                    assert_eq!(cmd(1,"cat C.TXT"),"FAT32 DATA unavailable.\n");assert_eq!(log(),trace[..=i+2]);
                    // The transfer may actually have succeeded. Before
                    // any later cleanup, both original FAT copies still
                    // contain the original file chain for operations that
                    // have not previously detached that file.
                    if matches!(c,1|2|5|7){
                        for fat in [A,B]{assert_eq!(get(&block(fat),12)&END,4);assert_eq!(get(&block(fat),16)&END,END);}
                    }
                    if c==5 && lba!=DIR {assert_eq!(block(DIR)[0],b'A');}
                    rejected+=1;
                }
            }
        }
        prepare(c);assert!(perform(c).0);
        fat::os_fat32_unmount_v1();mount();
        let original=[b'o';600];
        match c{
            0=>check("/NEW.TXT",Some(b"")),
            1=>check("/A.TXT",Some(b"hello\n")),
            2=>check("/A.TXT",Some(&original)),
            3=>{check("/A.TXT",Some(&original));check("/NEW.TXT",Some(&original));}
            4=>{check("/A.TXT",None);check("/NEW.TXT",Some(&original));}
            5=>{check("/A.TXT",None);check("/SUB/NEW.TXT",Some(&original));}
            6=>{assert_eq!(cmd(0,"cd SUB"),"");assert_eq!(cmd(0,"pwd"),"/SUB\n");}
            _=>check("/A.TXT",None),
        }
    }
    println!("PASS successful=8 fault_stops={rejected}");
}
