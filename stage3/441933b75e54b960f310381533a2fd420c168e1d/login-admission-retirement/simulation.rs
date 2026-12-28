#![forbid(unsafe_code)]
#![allow(dead_code)]
use std::sync::{Mutex, MutexGuard, atomic::{AtomicBool,AtomicU8,Ordering::SeqCst}};
mod real_values { include!(concat!(env!("MRD_SRC"),"/src/kernel/init_values.rs")); }
use real_values::{Digest,Epoch,Identity,Owner};
include!(env!("MRD_EXTRACT"));

const INIT: Identity = Identity{epoch:Epoch{view:91,inventory:98},
    owner:Owner{pid:7,task:35,space:38,principal:21},uid:0,gid:0,digest:Digest([7;32]),generation:48};
#[derive(Clone,Copy)]
struct Proof {init:Identity,input:u64,output:u64,error:u64}
#[derive(Clone,Copy)]
struct Member {identity:Identity}
struct Workers {supervised:bool,untouched:u32}
struct First {workers:Workers,member:Option<Member>}
struct Store {first:First,proof:Option<Proof>}
static STORE:Mutex<Store>=Mutex::new(Store{first:First{workers:Workers{supervised:false,untouched:0},member:None},proof:None});
static MODE:AtomicU8=AtomicU8::new(0);
static BLOCK:AtomicBool=AtomicBool::new(false);
static IN_BOOK:AtomicBool=AtomicBool::new(false);
static IN_GUARD:AtomicBool=AtomicBool::new(false);
struct Guard{supervisor:bool,data:MutexGuard<'static,Store>}
impl Guard {
 fn enter()->Option<Self> {
  let m=MODE.load(SeqCst);
  if m==1{return None;}
  assert!(!IN_GUARD.swap(true,SeqCst));
  Some(Self{supervisor:m!=2,data:STORE.lock().unwrap()})
 }
 fn store(&mut self)->&mut Store {
  assert!(IN_GUARD.load(SeqCst));assert!(!IN_BOOK.load(SeqCst));&mut self.data
 }
}
impl Drop for Guard {fn drop(&mut self){assert!(!IN_BOOK.load(SeqCst));IN_GUARD.store(false,SeqCst);}}
fn ready_login(s:&mut Store)->Option<Proof>{s.first.workers.supervised.then_some(s.proof).flatten()}
#[derive(Clone,Copy,Default)]
struct Pipe { open:bool, queued:bool, fail:bool, calls:u32 }
impl Pipe {
 fn open_for_send(&self)->bool{self.open}
 fn queued(&self)->bool{self.queued}
 fn receive(&mut self)->Result<(),()>{if self.fail{return Err(());}self.queued=false; Ok(())}
 fn send(&mut self,n:u32,b:[u8;8])->Result<(),()>{
  assert_eq!((n,b),(7,*b"stop-v1\0"));self.calls+=1;
  if self.fail{return Err(());}self.queued=true;Ok(())
 }
}
struct Pipes{ready:Pipe,stop:Pipe}
struct Control{pipes:Pipes}
struct Slots{objects:[u64;3]}
struct Init {id:Identity}
struct Group{init:Init,control:Control,slots:Slots}
struct Book {status:u32,group:Option<Group>,current_ok:bool,retired:u32}
impl Book {
 fn current(&mut self)->Option<&mut Group>{if self.current_ok{self.group.as_mut()}else{None}}
 fn retire(&mut self){self.status=REVOKED;self.group=None;self.retired+=1;}
}
static BOOK:Mutex<Book>=Mutex::new(Book{status:ABSENT,group:None,current_ok:false,retired:0});
fn access<T>(fallback:T,f:impl FnOnce(&mut Book)->T)->T{
 assert!(IN_GUARD.load(SeqCst));
 if BLOCK.load(SeqCst){return fallback;}
 assert!(!IN_BOOK.swap(true,SeqCst));
 let r=f(&mut BOOK.lock().unwrap());
 IN_BOOK.store(false,SeqCst);r
}

fn reset(){
 MODE.store(0,SeqCst);BLOCK.store(false,SeqCst);
 let mut s=STORE.lock().unwrap();
 s.first=First{workers:Workers{supervised:true,untouched:17},member:Some(Member{identity:INIT})};
 s.proof=Some(Proof{init:INIT,input:88,output:89,error:90});
 *BOOK.lock().unwrap()=Book{status:READY,current_ok:true,retired:0,
   group:Some(Group{init:Init{id:INIT},control:Control{pipes:Pipes{ready:Pipe::default(),stop:Pipe::default()}},
                    slots:Slots{objects:[88,89,90]}})};
}
fn check(expected:u32, stop:bool, bit:bool, retired:u32, calls:Option<u32>){
 assert_eq!(supervise(stop),expected);
 let s=STORE.lock().unwrap();
 assert_eq!(s.first.workers.supervised,bit);
 assert_eq!(s.first.workers.untouched,17);
 let b=BOOK.lock().unwrap();assert_eq!(b.retired,retired);
 if let Some(n)=calls {assert_eq!(b.group.as_ref().unwrap().control.pipes.stop.calls,n);}
 assert!(!IN_GUARD.load(SeqCst));assert!(!IN_BOOK.load(SeqCst));
}
fn main(){
 let mut count=0;
 for mode in 1..=2 {
  reset();MODE.store(mode,SeqCst);check(ABSENT,true,true,0,Some(0));count+=1;
 }
 reset();BLOCK.store(true,SeqCst);check(ABSENT,true,true,0,Some(0));count+=1;
 for code in [ABSENT,STARTING,READY,STOPPING,REVOKED] {
  reset();{let mut b=BOOK.lock().unwrap();b.group=None;b.status=code;}
  check(code,true,true,0,None);count+=1;
 }
 reset();BOOK.lock().unwrap().group.as_mut().unwrap().control.pipes.ready.open=true;
 check(STARTING,false,true,0,Some(0));count+=1;
 reset();check(READY,false,true,0,Some(0));count+=1;
 reset();check(STOPPING,true,false,0,Some(1));check(STOPPING,true,false,0,Some(1));count+=2;
 for i in 0..4 {
  reset();
  if i==1 {STORE.lock().unwrap().proof.as_mut().unwrap().input^=1;}
  else{
   let mut b=BOOK.lock().unwrap();
   if i==0 {b.current_ok=false;}
   else if i==2 {let ready=&mut b.group.as_mut().unwrap().control.pipes.ready;ready.queued=true;ready.fail=true;}
   else{b.group.as_mut().unwrap().control.pipes.stop.fail=true;}
  }
  check(REVOKED,true,false,1,None);count+=1;
 }
 for i in 0..10 {
  reset();{
   let mut s=STORE.lock().unwrap();
   let member=&mut s.first.member.as_mut().unwrap().identity;
   match i{0=>member.owner.pid^=1,1=>member.owner.task^=1,2=>member.owner.space^=1,
    3=>member.owner.principal^=1,4=>member.epoch.view^=1,5=>member.epoch.inventory^=1,
    6=>member.generation^=1,7=>member.digest.0[5]^=1,8=>member.uid^=1,_=>member.gid^=1}
  }
  check(STOPPING,true,true,0,Some(1));count+=1;
 }
 reset();STORE.lock().unwrap().first.member=None;check(STOPPING,true,true,0,Some(1));count+=1;
 assert_eq!(count,27);
 println!("PASS supervisor routing, retirement and exact init identity: {count}");
}
