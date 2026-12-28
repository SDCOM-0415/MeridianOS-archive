// Single-threaded host driver. Synthetic process, mapping, park, clock and
// view only. No disk, firmware, real account, authorization or session.
#![allow(dead_code)]
use std::{cell::{Cell, UnsafeCell}, ffi::c_void, mem::size_of, ptr};
extern crate entry;
use native_abi::{wire,Plan,os_native_decode_v1};
mod init_values;
use init_values::{Owner,Identity,Epoch,Digest,Request,Perform};
use workers::io;
#[repr(C)]
#[derive(Clone,Copy)]
struct Space { owner:*const c_void, token:u64 }
fn sealed(i:usize, token:u64)->Space { Space{owner:(i+1) as *const c_void,token} }
fn ok(value:u64)->wire::Reply {wire::Reply{status:0,value}}
fn err(code:u32)->wire::Reply {wire::Reply{status:code.into(),value:0}}
fn invariant()->! {panic!("unexpected invariant loss")}
const PARK_WAKE:u32=1;
const PARK_CANCEL:u32=3;
const START:u64=30;
const END:u64=39;
const ADDR:u64=0x1000;
const ROLES:[u32;4]=[4,6,3,5];
#[derive(Clone,Copy)] struct Member {identity:Identity,children:[u64;3],ready:u32}
struct First {member:Option<Member>,workers:workers::State}
struct Store {first:First}
struct Bsp(UnsafeCell<Store>);
unsafe impl Sync for Bsp {} // Single-threaded, no reference spans a simulated park.
static BSP:Bsp=Bsp(UnsafeCell::new(Store{
    first:First{member:None,workers:workers::EMPTY}
}));
fn ledger<T>(f:impl FnOnce(&mut Store)->T)->T { unsafe {f(&mut *BSP.0.get())} }
#[derive(Clone,Copy)]
struct Record {worker:u32}
struct Guard {task:u64,supervisor:bool}
impl Guard {
    fn enter()->Option<Self> {Some(Self{task:0,supervisor:true})}
    fn store(&mut self)->&mut Store {unsafe {&mut *BSP.0.get()}}
    fn bound(&mut self)->Option<Record> {
        Some(Record{worker:*ROLES.get((self.task-1) as usize)?})
    }
}
#[derive(Clone,Copy,Default)]
struct Fx {
    tick:u64, parked:[bool;4], parks:[usize;4], wakes:[usize;4],
    passes:usize, checks:usize, copies:usize, bytes:[u8;8],
    missing:bool, mismatch:u32, lost:bool, bad_map:bool, bad_output:bool,
    end_on_pass:usize, lose_on_pass:usize, fail_on_pass:usize,
    receiver:usize, case:u32, invalid_text:bool, retired:bool,
    calls:u64, issued:[u64;4], original:u64, storage:bool,
}
thread_local!{static FX:Cell<Fx>=Cell::new(Fx::default());}
fn state()->Fx {FX.with(Cell::get)}
fn update(f:impl FnOnce(&mut Fx)) {FX.with(|v| {let mut x=v.get(); f(&mut x);v.set(x)})}
fn read(_:Space,addr:u64,n:usize)->Option<[u8;256]> {
    assert_eq!((addr,n),(ADDR,8));
    let mut data=[0;256];data[..8].copy_from_slice(b"ready-v1");
    if state().invalid_text {data[3]=0;}
    Some(data)
}
mod workers {
    use super::*;
    pub mod io;
    include!("decl.rs");
    pub(super) const EMPTY:State=State{
        source:None,last:0,jobs:[None;3],revoked:[false;3],
        seq:0,ticket:None,staged:0,result:None,io:io::State::EMPTY,supervised:false,
    };
    fn parent(s:&mut Store)->Option<Member> {
        if state().missing || state().lost {None} else {s.first.member}
    }
    fn mapped(_: &Store,g:Grant)->Option<Space> {
        let o=g.worker.owner;
        (!state().bad_map && g.role==ROLES[(o.task-1) as usize]).then(||sealed((o.task-1) as usize,o.space))
    }
    fn identity(i:usize)->Identity {
        let k=i as u64+1;
        Identity{epoch:Epoch{view:1,inventory:2},
            owner:Owner{pid:k+100,task:k,space:k+200,principal:state().issued[i]},
            digest:Digest([0;32]),generation:k+10,uid:996+i as u32,gid:996+i as u32}
    }
    unsafe extern "C" fn current(role:u32)->Grant {
        let i=number(role)+1;
        let mut worker=identity(i);
        if state().mismatch==role {worker.generation+=100;}
        let n=i as u64*10;
        let h=Five{input:n+1,output:n+2,error:n+3,send:n+4,recv:n+5};
        Grant{init:identity(0),worker,local:h,objects:h,image:0,reader:0,query:0,
              ready_recv:100+n,stop_send:101+n,role,reserved:0}
    }
    pub(super) fn setup() {
        ledger(|s|{
            s.first.member=Some(Member{identity:identity(0),children:[102,103,104],ready:3});
            let w=&mut s.first.workers;
            w.source=Some(Authority{version:1,size:48,reserve:None,current:Some(current),
                commit:None,release:None,write:None});
            for i in 0..3 {w.jobs[i]=Some(unsafe{current(ROLES[i+1])});}
            w.io.reserve(2,w.jobs[2].as_ref().unwrap()).unwrap();
        });
    }
    unsafe fn os_scheduler_installed_console_v1()->bool {true}
    pub(super) unsafe fn os_scheduler_installed_parked_v1(task:u64,space:Space,key:*const c_void)->bool {
        let i=(task-1) as usize;
        state().parked[i] && space.token==task+200 && space.owner as usize==i+1 && io::key(i)==key
    }
    unsafe fn os_installed_storage_committed_v1(epoch:Epoch)->bool {
        !state().lost && epoch==identity(0).epoch
    }
}
#[no_mangle] extern "C" fn os_ticks()->u64 {state().tick}
#[no_mangle] extern "C" fn os_preempt_disable_v1()->bool {true}
#[no_mangle] extern "C" fn os_preempt_enable_v1()->bool {true}
#[no_mangle] extern "C" fn os_panic(_: *const u8)->! {invariant()}
#[no_mangle] extern "C" fn os_boot_storage_step_v1()->bool {
    update(|f|{
        f.passes+=1;
        if f.passes==f.end_on_pass {f.tick=f.original;}
        if f.passes==f.lose_on_pass {f.lost=true;}
        if f.passes==f.fail_on_pass {f.bad_output=true;}
    });
    state().storage
}
#[no_mangle] extern "C" fn os_user_space_installed_output_v1(space:Space,task:u64,role:u32,
    key:*const c_void,addr:u64,cap:u32,n:u32,data:*const u8)->bool {
    let i=(task-1) as usize;
    assert_eq!((role,addr,cap),(ROLES[i],ADDR,64));
    assert!(unsafe {workers::os_scheduler_installed_parked_v1(task,space,key)});
    update(|f|f.checks+=1);
    if state().bad_output {return false;}
    if n==0 {assert!(data.is_null());return true;}
    assert!(n==7 || n==8);
    let b=unsafe {std::slice::from_raw_parts(data,n as usize)};
    update(|f|{f.copies+=1; f.bytes[..b.len()].copy_from_slice(b)});
    true
}
unsafe fn os_thread_wake_v1(task:u64,key:*const c_void,cancel:bool)->bool {
    assert!(!cancel);
    let i=(task-1) as usize;
    assert_eq!(key,io::key(i));
    update(|f|{assert!(f.parked[i]); f.wakes[i]+=1; f.parked[i]=false});
    true
}
unsafe fn os_thread_park_v1(key:*const c_void,d:u64)->u32 {
    assert_eq!(d,u64::MAX);
    let i=(0..4).find(|&i| io::key(i)==key).unwrap();
    update(|f|{assert!(!f.parked[i]);f.parks[i]+=1;f.parked[i]=true;});
    let r=io::park(i);
    assert!(!state().parked[i]);
    r
}
fn main(){io::test();}
