use meridian_pair_reader::View;
use meridian_installed_root::{Deployment, Volume};
use meridian_provider::home_pair_watch::entry::{Drive,Fence,Mount,Partition,Scope,Site};
use meridian_provider::home_pair_watch::entry::split::{admission::Admission, root_loan::RootPages};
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
static CASE:OnceLock<String>=OnceLock::new();
static R:OnceLock<File>=OnceLock::new();
static H:OnceLock<File>=OnceLock::new();
thread_local! {
 static ADMISSION:RefCell<Transport>=const { RefCell::new(Transport::empty()) };
 static SCOPE:Cell<Option<(Held,*const c_void)>>=const { Cell::new(None) };
 static READS:Cell<[u32;2]>=const {Cell::new([0,0])};
 static COUNTER:Cell<u32>=const {Cell::new(0)};
 static PEAK:Cell<u32>=const {Cell::new(0)};
 static BEFORE_ROOT:Cell<u32>=const { Cell::new(0) };
 static RECHECK:Cell<bool>=const {Cell::new(false)};
}
fn scenario(s:&str)->bool{CASE.get().is_some_and(|c|c==s)}
fn drive(dev:u32, ro:bool)->Drive{Drive{route:0x10000+u64::from(dev)*8,identity:u64::from(dev)*31,io_generation:u64::from(dev)*17,epoch:1,disk:[dev as u8;16],sectors:SECTORS,sector_bytes:512,read_only:ro,durable_flush:!ro}}
fn site(record:[u8;256])->Site{
 let r=Deployment::decode(&record).unwrap();let h=r.home.unwrap();
 let m=|v:Volume,mount|Mount{partition:Partition{id:v.partuuid,first:2048,slot:1,blocks:VOL/8},fs_uuid:v.fs_uuid,mount};
 Site{record,fence:Fence{approval:7,lease:0,view:10,inventory:11,root:m(r.root,12),home:Some(m(h,13)),esp:None,system:drive(3,true),data:drive(4,false),scope:Scope::SeparateHome}}
}
fn spend(n:u32)->bool{
 let x=COUNTER.get()+n;
 if x>512{return false;} COUNTER.set(x);PEAK.set(PEAK.get().max(x));true
}
fn ordered()->[Drive;2]{
 let f=SITE.get().unwrap().fence;
 let mut d=[f.system,f.data];
 if scenario("swap") || scenario("reorder") && RECHECK.get(){d.swap(0,1);}
 if (scenario("stale-queue") && READS.get()[1]>0) || (scenario("home-link-changed") && RECHECK.get()) {d[1].io_generation+=1;}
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
fn live()->bool {SCOPE.get().is_some_and(|(held,o)|meridian_pair_custody::locked()==3 && ADMISSION.with_borrow(|a| a.confirmed && !a.retired) && unsafe{held(o)})}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_links_v1(out:*mut [Link;2])->bool{if !live(){return false;}unsafe{out.write(links());}true}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_inventory_v1(out:*mut Inv)->bool{if !live()||!spend(11){return false;}unsafe{out.write(inventory());}true}
#[no_mangle] unsafe extern "C" fn os_boot_pair_record_v1(_: *const c_void, record:*const [u8;256])->bool{live()&&!scenario("bad-boot")&&!(scenario("post-record") && RECHECK.get() && READS.get()[0]>BEFORE_ROOT.get())&&unsafe{&*record}==&SITE.get().unwrap().record}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_step_v1(h:Held,o:*const c_void,f:Step,c:*mut c_void)->bool{
 if SCOPE.get().is_some(){return false;} SCOPE.set(Some((h,o))); COUNTER.set(0);
 let ok=live()&&unsafe{f(c)}&&live();
 SCOPE.set(None);
 if !ok {
   // Production can refuse queue admission while both physical guards
   // are still held; the Rust unwind must remain safe and idempotent.
   assert_eq!(meridian_pair_custody::locked(),3);
   ADMISSION.with_borrow_mut(|x| {
      if !x.retired { x.retired=true; x.retire_count+=1; }
   });
 }
 ok
}
struct Loan {side:usize,page:[u8;4096]}
unsafe extern "C" fn block(c:*mut c_void,peer:u32,index:u32)->*const u8{
 let l=unsafe{&mut *c.cast::<Loan>()};
 assert_eq!(peer,0);assert!(l.side==0 || index==0);assert!(index<VOL/8);
 if !live() || !spend(1){return core::ptr::null();}
 let mut r=READS.get();r[l.side]+=1;READS.set(r);
 if l.side==1 && scenario("short-home"){return core::ptr::null();}
 if l.side==0 && RECHECK.get() && scenario("short-root"){return core::ptr::null();}
 let f=if l.side==0 {R.get().unwrap()}else{H.get().unwrap()};
 if f.read_exact_at(&mut l.page,u64::from(index)*4096).is_err(){return core::ptr::null();}
 if l.side==1 && scenario("withdrawal"){meridian_pair_custody::revoke_fixture();}
 if l.side==1 && scenario("bad-crc"){l.page[1024+0x68]^=1;}
 if l.side==0 && RECHECK.get() && scenario("root-changed"){l.page[255]^=1;}
 if l.side==0 && RECHECK.get() && scenario("read-withdrawal"){meridian_pair_custody::revoke_fixture();}
 if !live(){return core::ptr::null();}
 l.page.as_ptr()
}
#[no_mangle] unsafe extern "C" fn os_disk_installed_pair_visit_v1(l:*const [Link;2],inv:*const Inv,ordinal:u32,v:Visit,out:*mut c_void)->bool{
 if !live() || !spend(11) || unsafe{*l}!=links() || unsafe{*inv}!=inventory() || !(1..=2).contains(&ordinal){return false;}
 let side=usize::from(!ordered()[ordinal as usize-1].read_only);
 let mut loan=Loan{side,page:[0;4096]};
 let view=BlockView{sectors:VOL,peers:1,ptr:(&mut loan as *mut Loan).cast(),read:block};
 unsafe{v((&view as *const BlockView).cast(),out);}
 if side==0 && RECHECK.get() && scenario("after-copy"){meridian_pair_custody::revoke_fixture();}
 live() && spend(11) && unsafe{*l}==links() && unsafe{*inv}==inventory() && !(side==1&&scenario("post-gpt"))
}
#[link(name="crypto")]
extern "C" { fn SHA256(data:*const u8,len:usize,out:*mut u8)->*mut u8; }
#[no_mangle] unsafe extern "C" fn os_installed_sha256_v1(data:*const u8,len:u32,out:*mut [u8;32])->bool {
    !unsafe { SHA256(data,len as usize,out.cast()) }.is_null()
}

#[repr(C)]
struct Route {route:u64,sectors:u32,epoch:u32}
#[repr(C)]
struct Routes {system:Route,home:Route}
#[repr(C)]
#[derive(Clone,Copy,PartialEq,Eq)]
struct Stamp {identity:u64,generation:u64}
#[repr(C)]
#[derive(PartialEq,Eq)]
struct Stamps {system:Stamp,home:Stamp}
const ISSUED:Stamps=Stamps{system:Stamp{identity:93,generation:51},home:Stamp{identity:124,generation:68}};
struct Transport {
 sources:[usize;2], claimed:u8, confirmed:bool, retired:bool, retire_count:u8, started:u8,
}
impl Transport {
 const fn empty()->Self {Self{sources:[0,0],claimed:0,confirmed:false,retired:false,retire_count:0,started:0}}
}
#[no_mangle] unsafe extern "C" fn os_disk_pair_admit_v1(r:*const Routes,a:*const c_void,b:*const c_void)->bool{
 ADMISSION.with_borrow_mut(|x|{
    if x.started!=0 || x.retired || a==b || a.is_null() || b.is_null() || r.is_null(){return false;}
    let r=unsafe{&*r};
    if r.system.route!=0x10018 || r.home.route!=0x10020 ||
       r.system.sectors!=SECTORS || r.home.sectors!=SECTORS || r.system.epoch!=1 || r.home.epoch!=1 {return false;}
    if scenario("driver-reject"){return false;}
    assert_eq!(meridian_pair_custody::locked(),0);
    x.sources=[a as usize,b as usize];x.started=1;true
 })
}
#[no_mangle] unsafe extern "C" fn os_disk_pair_issue_v1(source:*const c_void,out:*mut Stamps)->bool{
 ADMISSION.with_borrow_mut(|x|{
    if x.started!=1 || x.retired || x.confirmed || out.is_null(){return false;}
    let Some(i)=x.sources.iter().position(|&id|id==source as usize) else{return false;};
    if (i==0 && x.claimed!=0) || (i==1 && x.claimed!=1){return false;}
    x.claimed|=1<<i;
    let mut stamps=ISSUED;
    if scenario("bad-stamps") {stamps.home.generation+=1;}
    unsafe{out.write(stamps);}
    true
 })
}
#[no_mangle] unsafe extern "C" fn os_disk_pair_confirm_v1(stamps:*const Stamps)->bool{
 ADMISSION.with_borrow_mut(|x|{
    if x.started!=1 || x.retired || x.confirmed || x.claimed!=3 || stamps.is_null(){return false;}
    assert_eq!(meridian_pair_custody::locked(),0);
    if unsafe{&*stamps}!=&ISSUED{return false;}
    x.confirmed=true;true
 })
}
#[no_mangle] unsafe extern "C" fn os_disk_pair_retire_v1()->bool {
 ADMISSION.with_borrow_mut(|x|{
     assert_eq!(meridian_pair_custody::locked(),0);
     if x.started!=1 || x.retired {return false;}
     x.retired=true;x.retire_count+=1;
     x.confirmed && !scenario("late-withdrawal") && !scenario("withdrawal")
 })
}
fn main(){
 CASE.set(std::env::args().nth(1).unwrap()).unwrap();
 let mut record=Deployment::decode(include_bytes!("development-record.v1")).unwrap();
 assert_eq!(record.root.fs_uuid,ROOT_FS);
 record.home=Some(Volume{partuuid:[23;16],fs_uuid:if scenario("wrong-uuid"){[25;16]}else{HOME_FS}});
 let record=record.encode().unwrap();
 SITE.set(site(record)).ok().unwrap();
 let pre=|custody:bool|{
     let mut s=site(record);
     s.fence.system.identity=0;s.fence.system.io_generation=0;
     s.fence.data.identity=0;s.fence.data.io_generation=0;
     if custody && scenario("independent-plans-disagree"){s.fence.approval+=1;}
     s
 };
 unsafe {
    meridian_pair_enrollment::fixture(pre(false), if scenario("no-plan"){1}else if scenario("no-enrollment-site"){2}else{0});
    meridian_pair_custody::fixture(pre(true),if scenario("no-custody"){1}else if scenario("lock-home"){2}else{0});
 }
 R.set(File::open("root.ext4").unwrap()).ok().unwrap();
 H.set(File::open("home.ext4").unwrap()).ok().unwrap();
 let info=7u64;
 let p=(&info as *const u64).cast();
 let open=|| {
     let first=meridian_pair_enrollment::plan_v1()?;
     let pending=unsafe{meridian_pair_custody::controller_v1()?.prepare()}?;
     let admission=unsafe{Admission::begin(first,pending.plan())}?;
     let site=meridian_pair_enrollment::site_v1()?;
     let owner=unsafe{pending.bind()}?;
     unsafe{RootPages::open(p,site,owner,admission)}
 };
 let mut entry=open();
 let open_refusal=["no-plan","no-custody","independent-plans-disagree","driver-reject","no-enrollment-site",
                    "bad-stamps","lock-home","bad-gpt","bad-boot","wrong-uuid","short-home","bad-crc",
                    "withdrawal","post-gpt","stale-queue"].iter().any(|s|scenario(s));
 assert_eq!(entry.is_none(),open_refusal);
 if let Some(ref mut loan)=entry {
     assert_eq!(meridian_pair_custody::locked(),3);
     let before=READS.get();
     assert_eq!(before[1],2);
     BEFORE_ROOT.set(before[0]);
     RECHECK.set(true);
     if scenario("gate-loss"){meridian_pair_custody::revoke_fixture();}
     let first=SITE.get().unwrap().fence.root.partition.first;
     let mut bitmap=[0u8;4096];
     R.get().unwrap().read_exact_at(&mut bitmap,8192).unwrap();
     let free_bit=(0..VOL/8).find(|&i| bitmap[(i/8) as usize]&(1<<(i%8))==0).unwrap();
     let lba=match CASE.get().unwrap().as_str() {
         "backwards"=>first-8, "unaligned"=>first+1, "end"=>first+VOL,
         "free-page"=>first+8*free_bit, _=>first
     };
     let mut out=[0xaa;4096];
     let good=scenario("good")||scenario("swap")||scenario("two-reads");
     assert_eq!(loan.read_page(lba,&mut out),good);
     assert_eq!(READS.get()[1],before[1]);
     if good {
         assert_eq!(READS.get()[0],before[0]+1);
         let mut actual=[0u8;4096];R.get().unwrap().read_exact_at(&mut actual,0).unwrap();
         assert_eq!(out,actual);
         if scenario("two-reads") {
             assert!(loan.read_page(first+16,&mut out));
             assert_eq!(out,bitmap);
             assert_eq!(READS.get()[0],before[0]+2);
         }
         assert_eq!(meridian_pair_custody::locked(),3);
     } else {
         if ["backwards","unaligned","end","free-page","gate-loss","home-link-changed"].iter().any(|s|scenario(s)) {
             assert_eq!(READS.get(),before);
         } else { assert_eq!(READS.get()[0],before[0]+1); }
         assert_eq!(out,[0;4096]);
         assert_eq!(meridian_pair_custody::locked(),0);
         let after=READS.get();
         out.fill(0x55);
         assert!(!loan.read_page(first,&mut out));
         assert_eq!(out,[0;4096]);
         assert_eq!(READS.get(),after);
     }
 }
 drop(entry);
 assert_eq!(meridian_pair_custody::locked(),0);
 let no_queue=["no-plan","no-custody","independent-plans-disagree","driver-reject"].iter().any(|s|scenario(s));
 let no_read=no_queue||["no-enrollment-site","bad-stamps","lock-home","bad-gpt","bad-boot"].iter().any(|s|scenario(s));
 if no_read {assert_eq!(READS.get(),[0,0]);}
 let (started, retired)=ADMISSION.with_borrow(|x|(x.started,x.retire_count));
 assert_eq!(started,u8::from(!no_queue));
 assert_eq!(retired,started);
 let reads=READS.get();
 assert!(open().is_none());
 assert_eq!(reads,READS.get());
 println!("{}: verified reads={:?} peak_charged={} admissions={} closed={}",CASE.get().unwrap(),reads,PEAK.get(),started,retired);
}
