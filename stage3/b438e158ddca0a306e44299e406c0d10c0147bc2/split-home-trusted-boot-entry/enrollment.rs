#![no_std]
use meridian_provider::home_pair_watch::entry::{Site, split::admission::Plan};
use core::{mem::MaybeUninit, ptr};
static mut APPROVAL:MaybeUninit<Plan>=MaybeUninit::uninit();
static mut BOUND:MaybeUninit<Site>=MaybeUninit::uninit();
static mut MODE:u8=0;
// Host fixture only. Single caller and initialized before entering boot.
pub unsafe fn fixture(site:Site,mode:u8){
    unsafe {ptr::addr_of_mut!(APPROVAL).write(MaybeUninit::new(Plan::new(site)));MODE=mode;}
}
pub fn plan_v1()->Option<&'static Plan>{
    unsafe { if MODE==1 {None} else { Some(&*ptr::addr_of!(APPROVAL).cast()) } }
}
pub fn site_v1()->Option<&'static Site>{
    if unsafe{MODE}==2{return None;}
    let plan=plan_v1()?;
    let bound=unsafe{plan.bind()}?;
    unsafe {ptr::addr_of_mut!(BOUND).write(MaybeUninit::new(bound));Some(&*ptr::addr_of!(BOUND).cast())}
}
