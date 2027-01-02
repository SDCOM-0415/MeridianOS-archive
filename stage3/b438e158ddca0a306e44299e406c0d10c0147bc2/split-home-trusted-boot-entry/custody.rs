#![no_std]
use meridian_provider::home_pair_watch::entry::{Site, split::admission::{
    Plan, controller::{Controller,Pin,Protection,Sample}}};
use core::{mem::MaybeUninit,num::NonZeroU64,ptr,sync::atomic::{AtomicU8,AtomicBool,Ordering::Relaxed}};
static mut PLAN:MaybeUninit<Plan>=MaybeUninit::uninit();
static mut STATION:MaybeUninit<Controller<Test>>=MaybeUninit::uninit();
static MODE:AtomicU8=AtomicU8::new(0);
static LOCKS:AtomicU8=AtomicU8::new(0);
static TAKEN:AtomicBool=AtomicBool::new(false);
static REVOKED:AtomicBool=AtomicBool::new(false);
pub struct Test;
pub struct Guard(u8);
impl Drop for Guard{fn drop(&mut self){
    let previous=LOCKS.fetch_and(!self.0,Relaxed);
    assert_eq!(previous,if self.0==2 {3} else {1});
}}
pub fn locked()->u8{LOCKS.load(Relaxed)}
pub fn revoke_fixture(){REVOKED.store(true,Relaxed);}
pub unsafe fn fixture(site:Site,mode:u8){
    MODE.store(mode,Relaxed);
    unsafe{
        ptr::addr_of_mut!(PLAN).write(MaybeUninit::new(Plan::new(site)));
        ptr::addr_of_mut!(STATION).write(MaybeUninit::new(Controller::new(Test)));
    }
}
pub fn controller_v1()->Option<&'static mut Controller<Test>>{
    if MODE.load(Relaxed)==1 || TAKEN.swap(true,Relaxed) {None}
    else {unsafe {Some(&mut *ptr::addr_of_mut!(STATION).cast())}}
}
fn n(i:u8)->NonZeroU64{NonZeroU64::new((i*17).into()).unwrap()}
unsafe impl Protection for Test{
 type Guard=Guard;
 fn sample(&self)->Option<Sample>{
    if REVOKED.load(Relaxed){return None;}
    let h=LOCKS.load(Relaxed);
    let observed=|mask,route| (h&mask!=0).then(||Pin{route,epoch:1,serial:n(mask)});
    Some(Sample{plan:unsafe{&*ptr::addr_of!(PLAN).cast()},deadline:300,now:1,
        system:observed(1,0x10018),home:observed(2,0x10020)})
 }
 fn lock_system(&self)->Option<(NonZeroU64,Guard)>{
    LOCKS.compare_exchange(0,1,Relaxed,Relaxed).ok().map(|_|(n(1),Guard(1)))
 }
 fn lock_home(&self)->Option<(NonZeroU64,Guard)>{
    if MODE.load(Relaxed)==2{return None;}
    LOCKS.compare_exchange(1,3,Relaxed,Relaxed).ok().map(|_|(n(2),Guard(2)))
 }
}
