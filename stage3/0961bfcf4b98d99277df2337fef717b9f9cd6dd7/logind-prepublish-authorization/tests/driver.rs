// Single-threaded value fixture. No real mappings, identity, credentials,
// firmware, disk or broker. Use production launch and IPC code with isolated fixture inputs.
#![allow(dead_code,unused_imports)]
#[cfg(not(target_os="linux"))]
compile_error!("host fixture only");
use std::{cell::{Cell,UnsafeCell},ffi::c_void};
use native_abi as native_values;
mod process_init;
use process_init::values::{Owner,Epoch,Identity};
const OK:u32=0; const NO_RETURN:u32=2; const SUPERVISOR:u64=0;
const CONTEXT:u32=1; const LIMIT:u32=3; const IDENTITY:u32=4; const IMAGE:u32=5; const THREAD:u32=6;
const PARK_WAKE:u32=1;
#[repr(C)]struct Start{pid:u64,status:u32,reserved:u32}
fn invariant()->!{panic!("invariant")}
#[repr(C)] #[derive(Clone,Copy)] struct Space{owner:*const c_void,token:u64}
fn key(i:usize)->*const c_void{(i+1) as *const c_void}
fn reaper(i:usize)->*const c_void{key(i+16)}
mod process_native {
    use super::*;
    pub fn sealed(i:usize,token:u64)->Space{Space{owner:key(i),token}}
    pub struct Input;
    impl Input{pub fn plain(_: *const u8,_:u32)->Self{Input}}
    pub mod builtin {pub unsafe extern "C" fn run()->u32{unreachable!()}}
    pub fn current(_: &mut Guard)->Option<(&Record,Space)>{unreachable!()}
}
#[derive(Clone,Copy)]
struct Record{
    pid:u64,parent:u64,task:u64,principal:u64,space:u64,entry:Option<unsafe extern "C" fn()->u32>,
    reason:u32,native_bytes:u32,initial:bool,clock:bool,worker:u32
}
impl Record {fn owned_by(&self,p:*const c_void)->bool{p.is_null()}}
const EMPTY:Record=Record{pid:0,parent:0,task:0,principal:0,space:0,entry:None,
    reason:0,native_bytes:0,initial:false,clock:false,worker:0};
struct Scratch;
impl Scratch {
    fn stage_bound(&mut self,img:Space,pid:u64,_:process_native::Input,_:native_values::wire::Handles)->Result<u32,u32>{
        assert_eq!(img.token,pid+200);
        if fx().fault==4 {Err(IMAGE)} else {Ok(160)}
    }
}
struct Store{issued:u64,first:process_init::Ledger,slots:[Record;8],scratch:Scratch}
impl Store{const EMPTY:Self=Self{issued:0,first:process_init::Ledger::EMPTY,slots:[EMPTY;8],scratch:Scratch};}
struct Bsp(UnsafeCell<Store>);
unsafe impl Sync for Bsp{}
static BSP:Bsp=Bsp(UnsafeCell::new(Store::EMPTY));
struct Guard{task:u64,supervisor:bool}
impl Guard{
    fn enter()->Option<Self>{Some(Self{task:0,supervisor:true})}
    fn store(&mut self)->&mut Store{unsafe{&mut *BSP.0.get()}}
    fn bound(&mut self)->Option<Record>{unreachable!()}
}
#[derive(Default,Clone,Copy)]
struct Fx{
    guard_key:usize,staging:usize,created:u32,destroyed:u32,wakes:u32,loans:u32,
    fault:u32,post:bool,pending:u64,role:u32,live:[bool;5],sealed:bool,
    finishes:u32,published:u32,commits:u32,releases:u32,early:bool,
    tty_detach:u32,cred_detach:u32,tty_released:u32,cred_released:u32,
    tty_checks:u32,cred_checks:u32,attempts:u32,owner:Option<Owner>,
}
thread_local!{static FX:Cell<Fx>=Cell::new(Fx::default());}
fn fx()->Fx{FX.with(Cell::get)}
fn change(f:impl FnOnce(&mut Fx)){FX.with(|v|{let mut s=v.get();f(&mut s);v.set(s)})}
fn post(n:u32)->bool{fx().post&&fx().fault==n}
#[repr(C)] struct Token{token:u64,status:u32,reserved:u32}
extern "C" {fn os_ipc_register_v1()->Token;fn os_ipc_retire_v1(p:u64)->u32;fn host_counts()->u64;}
fn retire(p:u64){assert_eq!(unsafe{os_ipc_retire_v1(p)},0)}
fn counts()->u64{unsafe{host_counts()}}
unsafe fn os_thread_can_park_v1()->bool{true}
unsafe fn os_thread_wake_v1(id:u64,q:*const c_void,cancel:bool)->bool{
    change(|x|{
        assert_eq!(id,101);assert_ne!(x.guard_key,0);assert_eq!(q as usize,x.guard_key);
        assert!(!cancel);assert_eq!(x.pending,0);
        assert_eq!(x.created,x.destroyed+u32::from(x.sealed));
        assert_eq!(x.staging,0);assert_eq!(x.wakes,0);x.wakes=1;
    });true
}
unsafe fn os_thread_park_v1(q:*const c_void,deadline:u64)->u32{
    assert_eq!(deadline,u64::MAX);assert!(!q.is_null());
    change(|x|{assert_eq!(x.guard_key,0);x.guard_key=q as usize;});
    process_init::children::console_step();
    assert_eq!(fx().wakes,1);PARK_WAKE
}
struct Made{status:u32,space:Space}
unsafe fn os_user_space_create_v1(owner:*const c_void,p:*const u8,len:usize)->Made{
    assert!(!owner.is_null());assert_eq!(len,1);
    let token=match *p{6=>202,3=>203,5=>204,_=>unreachable!()};
    change(|x|{assert_eq!(x.staging,0);x.created+=1;x.staging=owner as usize;});
    Made{status:0,space:Space{owner,token}}
}
unsafe fn os_user_space_destroy_v1(s:Space)->bool{
    change(|x|{
        assert!(!x.sealed);assert_eq!(s.token,204);assert_eq!(s.owner as usize,x.staging);
        assert_ne!(x.staging,0);assert_eq!((x.pending,x.wakes,x.destroyed),(0,0,0));
        x.destroyed+=1;x.staging=0;
    });true
}
#[no_mangle] static os_process_tick_hz_v1:u32=100;
#[no_mangle] extern "C" fn os_ticks()->u64{1000}
#[no_mangle] unsafe extern "C" fn os_installed_borrow_child_v1(epoch:Epoch,parent:u64,role:u32,
    stage:unsafe extern "C" fn(Epoch,u32,*const u8,usize)->bool)->bool{
    assert_eq!(parent,1);assert_eq!((epoch.view,epoch.inventory),(1,2));
    change(|x|{assert_ne!(x.guard_key,0);assert_eq!(x.loans,0);x.loans=1;});
    match fx().fault{
        80=>false,
        81=>{assert!(stage(epoch,role,&(role as u8),1));false},
        82=>true, // no staging record
        83=>{assert!(!stage(epoch,role,&0xff,1));false},
        _=>stage(epoch,role,&(role as u8),1),
    }
}
#[no_mangle] extern "C" fn os_preempt_disable_v1()->bool{true}
#[no_mangle] extern "C" fn os_preempt_enable_v1()->bool{true}
#[no_mangle] extern "C" fn os_panic(_:*const u8)->!{invariant()}
#[no_mangle] extern "C" fn os_scheduler_installed_console_v1()->bool{true}
#[no_mangle] extern "C" fn os_scheduler_installed_parked_v1(id:u64,s:Space,k:*const c_void)->bool{
    !post(10) && id==101 && s.token==201 && s.owner==key(0) && !k.is_null() &&
        (fx().guard_key==0 || fx().guard_key==k as usize)
}
#[no_mangle] extern "C" fn os_scheduler_process_live_v1(id:u64)->bool{
    fx().live[(id-100) as usize] && !post((id-100) as u32+10)
}
#[no_mangle] extern "C" fn os_user_space_installed_live_v1(s:Space,id:u64,r:u32)->bool{
    s.token==id+100 && s.owner==key((id-101) as usize) && r==[4,6,3,5][(id-101) as usize]
}
#[no_mangle] extern "C" fn os_scheduler_installed_reserve_v1(s:Space,r:u32)->u64{
    let id=s.token-100;
    change(|x|{assert_eq!(x.pending,0);x.pending=id;x.role=r;});
    id
}
#[no_mangle] extern "C" fn os_scheduler_installed_reserved_v1(id:u64,s:Space,r:u32)->bool{
    fx().pending==id && fx().role==r && s.token==id+100 && s.owner==key((id-101) as usize) && !post(14)
}
#[no_mangle] extern "C" fn os_user_space_installed_seal_v1(s:Space,o:*const c_void,_:*const c_void,id:u64,r:u32)->bool{
    assert!(os_scheduler_installed_reserved_v1(id,Space{owner:o,token:s.token},r));
    assert_ne!(o,s.owner);
    change(|x|{
        x.attempts+=1;x.sealed=x.fault!=5;
        if x.guard_key!=0{assert_eq!(x.staging,s.owner as usize);if x.sealed{x.staging=0;}}
    });fx().sealed
}
#[no_mangle] extern "C" fn os_scheduler_init_finish_v1(id:u64,s:Space,yes:bool){
    assert_eq!(s.token,id+100);assert_eq!(s.owner,key((id-101) as usize));
    change(|x|{
        assert_eq!(x.pending,id);assert_eq!(x.sealed,yes);
        x.pending=0;x.finishes+=1;x.live[(id-100) as usize]=yes;
        if yes{x.published+=1;}
    })
}
#[no_mangle] extern "C" fn os_installed_storage_committed_v1(_:Epoch)->bool{!post(15)}
#[repr(C)]struct Mounts{root:u64,home:u64}
#[no_mangle] extern "C" fn os_installed_storage_mounts_v1(_:Epoch)->Mounts{Mounts{root:if post(16){99}else{3},home:4}}
fn main(){process_init::children::tests();}
