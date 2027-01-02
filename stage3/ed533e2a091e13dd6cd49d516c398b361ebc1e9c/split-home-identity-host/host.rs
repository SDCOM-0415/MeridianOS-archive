use meridian_pair_reader::View;
use meridian_installed_root::{Deployment, Volume};
use meridian_provider::home_pair_watch::entry::{Drive,Fence,Mount,Partition,Scope,Site};
use meridian_provider::home_pair_watch::entry::split::{Authority,Observation};
use core::ffi::c_void;
use std::cell::{Cell,RefCell};
use std::os::unix::fs::FileExt;
use std::fs::File;
use std::sync::OnceLock;
const ROOT_FS:[u8;16]=0xdaa2f219878654e080ca6310d16f0934u128.to_be_bytes();
const HOME_FS:[u8;16]=0x93148d2a736947f7a3de19198121c450u128.to_be_bytes();
const LINUX:[u8;16]=0x0fc63daf848347728e793d69d8477de4u128.to_be_bytes();
const SECTORS:u32=163840;
const VOL:u32=131072;

#[repr(C)]
#[derive(Clone,Copy,PartialEq,Eq)]
struct Link { route:u64,identity:u64,io_generation:u64,epoch:u32,sectors:u32,capabilities:u32,reserved:u32 }
#[repr(C)]
#[derive(Clone,Copy,PartialEq,Eq)]
struct Disk{identity:u64,epoch:u32,sectors:u32,bus:u8,device:u8,function:u8,port:u8,transport:u8,reserved:[u8;3]}
#[repr(C)]
#[derive(Clone,Copy,PartialEq,Eq)]
struct Row{first:u64,sectors:u64,ordinal:u32,number:u32,id:[u8;16],kind:[u8;16]}
#[repr(C)]
#[derive(Clone,Copy,PartialEq,Eq)]
struct Inv{total:u32,shown:u32,count:u32,transport:[u8;4],disks:[[u8;16];4],rows:[Row;16],devs:[Disk;4]}
#[repr(C)]
struct BlockView{sectors:u32,peers:u32,ptr:*mut c_void,read:unsafe extern "C" fn(*mut c_void,u32,u32)->*const u8}
type Held=unsafe extern "C" fn(*const c_void)->bool;
type Step=unsafe extern "C" fn(*mut c_void)->bool;
type Visit=unsafe extern "C" fn(*const View,*mut c_void);
const _:()=assert!(size_of::<Inv>()==1072 && size_of::<BlockView>()==24);
static SITE:OnceLock<Site>=OnceLock::new();
static APPROVED:OnceLock<Site>=OnceLock::new();
static CASE:OnceLock<String>=OnceLock::new();
static R:OnceLock<File>=OnceLock::new();
static H:OnceLock<File>=OnceLock::new();
thread_local! {
 static EVENTS:RefCell<Vec<&'static str>>=const { RefCell::new(Vec::new()) };
 static LOCKS:Cell<u8>=const { Cell::new(0) };
 static SCOPE:Cell<Option<(Held,*const c_void)>>=const { Cell::new(None) };
 static READS:Cell<[u32;2]>=const {Cell::new([0,0])};
 static COUNTER:Cell<u32>=const {Cell::new(0)};
 static PEAK:Cell<u32>=const {Cell::new(0)};
 static RECHECK:Cell<bool>=const {Cell::new(false)};
}
fn scenario(s:&str)->bool{CASE.get().is_some_and(|c|c==s)}
fn logged(s:&'static str){EVENTS.with_borrow_mut(|q|q.push(s));}
fn drive(dev:u32, ro:bool)->Drive{Drive{route:0x10000+u64::from(dev)*8,identity:u64::from(dev)*31,io_generation:u64::from(dev)*17,epoch:1,disk:[dev as u8;16],sectors:SECTORS,sector_bytes:512,read_only:ro,durable_flush:!ro}}
fn site(record:[u8;256])->Site{
 let r=Deployment::decode(&record).unwrap();let h=r.home.unwrap();
 let m=|v:Volume,mount|Mount{partition:Partition{id:v.partuuid,first:2048,slot:1,blocks:VOL/8},fs_uuid:v.fs_uuid,mount};
 Site{record,fence:Fence{approval:7,lease:0,view:10,inventory:11,root:m(r.root,12),home:Some(m(h,13)),esp:None,system:drive(3,true),data:drive(4,false),scope:Scope::SeparateHome}}
}
struct Owner;
struct Guard{bit:u8}
impl Drop for Guard{fn drop(&mut self){assert_ne!(LOCKS.get() & self.bit,0);LOCKS.set(LOCKS.get() & !self.bit);logged(if self.bit==1{"drop-root"}else{"drop-home"});}}
impl Drop for Owner{fn drop(&mut self){assert_eq!(LOCKS.get(),0);logged("drop-owner");}}
unsafe impl Authority for Owner{
 type Lock=Guard;
 fn approved(&self)->Option<&Site>{
   if scenario("revoked") && READS.get()[1]>0 || scenario("expired-recheck") && RECHECK.get() {return None;}
   if scenario("same-source") {return SITE.get();}
   APPROVED.get()
 }
 fn lock_system(&self)->Option<Guard>{assert_eq!(LOCKS.get(),0);LOCKS.set(1);logged("lock-root");Some(Guard{bit:1})}
 fn lock_home(&self)->Option<Guard>{assert_eq!(LOCKS.get(),1);if scenario("lock-home") {return None;}LOCKS.set(3);logged("lock-home");Some(Guard{bit:2})}
}
fn spend(n:u32)->bool {
 let x=COUNTER.get()+n;
 if x>512{return false;}
 COUNTER.set(x);PEAK.set(PEAK.get().max(x));true
}
fn ordered()->[Drive;2]{
 let f=SITE.get().unwrap().fence;
 let mut d=[f.system,f.data];
 if scenario("swap") || scenario("reorder") && RECHECK.get(){d.swap(0,1);}
 if scenario("stale-queue") && READS.get()[1]>0{d[1].io_generation+=1;}
 d
}
fn links()->[Link;2] {
 ordered().map(|d| Link{route:d.route,identity:d.identity,io_generation:d.io_generation,epoch:d.epoch,sectors:d.sectors,capabilities:if d.read_only {16}else{32},reserved:0})
}
fn inventory()->Inv{
 let d=ordered();let f=SITE.get().unwrap().fence;
 let mut inv:Inv=unsafe{std::mem::zeroed()};
 inv.total=2;inv.shown=2;inv.count=2;inv.transport=[1,1,0,0];
 for (i,x) in d.into_iter().enumerate(){
  let p=if x.read_only{f.root.partition}else{f.home.unwrap().partition};
  inv.disks[i]=x.disk;
  inv.devs[i]=Disk{identity:x.identity,epoch:x.epoch,sectors:x.sectors,bus:0,device:((x.route&0xff)>>3) as u8,function:0,port:0,transport:1,reserved:[0;3]};
  inv.rows[i]=Row{first:p.first.into(),sectors:u64::from(p.blocks)*8,ordinal:i as u32+1,number:p.slot,id:p.id,kind:LINUX};
  if !x.read_only && scenario("bad-gpt") {inv.rows[i].first+=8;}
 }
 inv
}
fn live()->bool {SCOPE.get().is_some_and(|(held,o)|LOCKS.get()==3 && unsafe{held(o)})}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_links_v1(out:*mut [Link;2])->bool{if !live(){return false;}unsafe{out.write(links());}true}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_inventory_v1(out:*mut Inv)->bool{if !live()||!spend(11){return false;}unsafe{out.write(inventory());}true}
#[no_mangle] unsafe extern "C" fn os_boot_pair_record_v1(_: *const c_void, record:*const [u8;256])->bool{live()&&!scenario("bad-boot")&&unsafe{&*record}==&SITE.get().unwrap().record}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_step_v1(h:Held,o:*const c_void,f:Step,c:*mut c_void)->bool{
 if SCOPE.get().is_some(){return false;} SCOPE.set(Some((h,o))); COUNTER.set(0);
 let ok=live()&&unsafe{f(c)}&&live();
 SCOPE.set(None);ok
}
struct Loan {side:usize,page:[u8;4096]}
unsafe extern "C" fn block(c:*mut c_void,peer:u32,index:u32)->*const u8{
 let l=unsafe{&mut *c.cast::<Loan>()};
 assert_eq!(peer,0);assert!(l.side==0 || index==0);assert!(index<VOL/8);
 if !live() || !spend(1){return core::ptr::null();}
 let mut r=READS.get();r[l.side]+=1;READS.set(r);
 if l.side==1 && scenario("short-home"){return core::ptr::null();}
 let f=if l.side==0 {R.get().unwrap()}else{H.get().unwrap()};
 if f.read_exact_at(&mut l.page,u64::from(index)*4096).is_err(){return core::ptr::null();}
 if l.side==1 && scenario("bad-crc"){l.page[1024+0x68]^=1;}
 if l.side==0 && RECHECK.get() && scenario("root-changed") && index==2{l.page[255]^=1;}
 if !live(){return core::ptr::null();}
 l.page.as_ptr()
}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_visit_v1(l:*const [Link;2],inv:*const Inv,ordinal:u32,v:Visit,out:*mut c_void)->bool{
 if !live() || !spend(11) || unsafe{*l}!=links() || unsafe{*inv}!=inventory() || !(1..=2).contains(&ordinal){return false;}
 let side=usize::from(!ordered()[ordinal as usize-1].read_only);
 let mut loan=Loan{side,page:[0;4096]};
 let view=BlockView{sectors:VOL,peers:1,ptr:(&mut loan as *mut Loan).cast(),read:block};
 unsafe{v((&view as *const BlockView).cast(),out);}
 live() && spend(11) && unsafe{*l}==links() && unsafe{*inv}==inventory() && !(side==1&&scenario("post-gpt"))
}
#[link(name="crypto")]
extern "C" { fn SHA256(data:*const u8,len:usize,out:*mut u8)->*mut u8; }
#[no_mangle] unsafe extern "C" fn os_installed_sha256_v1(data:*const u8,len:u32,out:*mut [u8;32])->bool {
    !unsafe { SHA256(data,len as usize,out.cast()) }.is_null()
}
fn main(){
 CASE.set(std::env::args().nth(1).unwrap()).unwrap();
 let mut record=Deployment::decode(include_bytes!("development-record.v1")).unwrap();
 assert_eq!(record.root.fs_uuid,ROOT_FS);
 record.home=Some(Volume{partuuid:[23;16],fs_uuid:if scenario("wrong-uuid"){[25;16]}else{HOME_FS}});
 let record=record.encode().unwrap();
 let mut expected=site(record);let mut approved=site(record);
 if scenario("aliased-drive"){expected.fence.data.identity=expected.fence.system.identity;approved.fence.data.identity=approved.fence.system.identity;}
 if scenario("same-generation"){expected.fence.data.io_generation=expected.fence.system.io_generation;approved.fence.data.io_generation=approved.fence.system.io_generation;}
 SITE.set(expected).ok().unwrap();APPROVED.set(approved).ok().unwrap();
 R.set(File::open("root.ext4").unwrap()).ok().unwrap();
 H.set(File::open(if scenario("short-geometry"){"home-short.ext4"}else if scenario("home-contents"){"home-mutated.ext4"}else{"home.ext4"}).unwrap()).ok().unwrap();
 let info=7u64;
 let open=unsafe{Observation::open((&info as *const u64).cast(),SITE.get().unwrap(),Owner)};
 let initial=["good","swap","root-changed","expired-recheck","reorder","home-contents"].iter().any(|s|scenario(s));
 assert_eq!(open.is_some(),initial);
 if let Some(o)=open{
   assert_eq!(LOCKS.get(),3);
   RECHECK.set(true);
   assert_eq!(o.recheck_and_retire(),scenario("good")||scenario("swap")||scenario("home-contents"));
 }
 assert_eq!(LOCKS.get(),0);
 assert!(unsafe{Observation::open((&info as *const u64).cast(),SITE.get().unwrap(),Owner)}.is_none());
 println!("{} accepted={} reads={:?} peak_charged_reads={} sequence={:?}",CASE.get().unwrap(),initial,READS.get(),PEAK.get(),EVENTS.with_borrow(|v|v.clone()));
}
