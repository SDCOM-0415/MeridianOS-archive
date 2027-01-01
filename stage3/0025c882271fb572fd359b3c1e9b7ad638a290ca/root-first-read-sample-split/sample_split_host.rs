use std::ffi::{c_char, CStr};
mod native_values { pub mod wire { pub const TIMEOUT: u32 = 11; } }
#[cfg(prior)] #[path="baseline.rs"] mod trace;
#[cfg(not(prior))] #[path="trace.rs"] mod trace;
#[no_mangle] pub unsafe extern "C" fn os_log(s:*const c_char) {
    print!("{}",CStr::from_ptr(s).to_str().unwrap())
}
#[no_mangle] pub extern "C" fn os_log_uint(n:u64) { print!("{n}"); }
#[no_mangle] pub extern "C" fn os_log_char(c:c_char) { print!("{}",c as u8 as char); }
fn observation(notice: u8, ok: bool, stamp: u64) {
    #[cfg(prior)] { let _=stamp; trace::os_installed_mount_sample_v1(notice,ok); }
    #[cfg(not(prior))] trace::os_installed_mount_sample_v1(notice,ok,stamp);
}
fn start(bind:bool, at:u64,end:u64,which:u64) -> trace::Turn {
    trace::clock(at); trace::admit(bind,at,end);
    let mut t=trace::queued();
    trace::os_installed_mount_park_v1(at,which!=1);
    if which==2 { trace::os_installed_mount_park_v1(at,true); }
    t.select(trace::take_turn()); t
}
fn check(t:&mut trace::Turn,n:u64) { trace::checking(); t.pending(n); trace::checked(n,*t); }
fn bind() {
    let mut t=start(true,0,100,0);
    check(&mut t,0); observation(2,true,98); check(&mut t,0);
    trace::returned(0); trace::clock(0);
}
fn main() {
    let n:Vec<u64>=std::env::args().skip(1).map(|s|s.parse().unwrap()).collect();
    let (first,stamp,second,end,mode,route)=(n[0],n[1],n[2],n[3],n[4],n[5]);
    if mode==9 {
        bind();
        let mut t=start(false,0,100,0);
        check(&mut t,1); observation(2,true,2); check(&mut t,3);
        trace::returned(0); trace::clock(4);
        #[cfg(os_installed_mount_periodic_trace)] {
            let mut q=start(false,100,200,route);
            check(&mut q,101); trace::os_installed_mount_periodic_sampled_v1();
            check(&mut q,200); trace::returned(11);
        }
        trace::os_installed_mount_failure_v1(); return;
    }
    if mode!=6 { bind(); }
    let mut t=start(mode==6,0,end,route);
    if mode==8 { trace::another(); }
    check(&mut t,first);
    observation(2,mode!=1,stamp);
    if mode!=2 { check(&mut t,second); }
    if mode==4 {
        trace::returned(0); trace::clock(second);
    } else if mode==3 { trace::returned(14); }
    else if mode!=7 { trace::returned(11); }
    trace::os_installed_mount_failure_v1();
    trace::os_installed_mount_failure_v1();
}
