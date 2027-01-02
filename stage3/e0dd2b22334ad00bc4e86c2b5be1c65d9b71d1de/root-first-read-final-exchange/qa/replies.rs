use std::ffi::{c_char,CStr};
mod native_values { pub mod wire { pub const TIMEOUT: u32=11; } }
#[path="../repo/src/kernel/installed_mount_trace.rs"] mod trace;
#[no_mangle] extern "C" fn os_log(s:*const c_char) { print!("{}",unsafe { CStr::from_ptr(s) }.to_str().unwrap()); }
#[no_mangle] extern "C" fn os_log_uint(n:u64) { print!("{n}"); }
#[no_mangle] extern "C" fn os_log_char(c:c_char) { print!("{}",c as u8 as char); }
fn bind() {
    trace::clock(10);
    trace::admit(true,11,110);
    let mut turn=trace::queued();
    trace::os_installed_mount_park_v1(11,true);
    turn.select(trace::take_turn());
    trace::checking(); trace::checked(12,turn);
    trace::os_installed_mount_sample_v1(2,true,13);
    trace::checking(); trace::checked(14,turn);
    trace::returned(0); trace::clock(15);
}
fn read(h:bool, status:u64) {
    trace::clock(16);
    trace::admit(false,17,116);
    let mut turn=trace::queued();
    trace::os_installed_mount_park_v1(17,true);
    turn.select(trace::take_turn());
    trace::checking(); turn.pending(18); trace::checked(18,turn);
    trace::os_installed_mount_sample_v1(2,true,19);
    trace::checking(); let t2=if status==0 {20} else {116};
    turn.pending(t2); trace::checked(t2,turn);
    if h { seen(0); }
    trace::returned(status);
}
#[cfg(candidate)]
fn seen(i:u8) {
    use trace::MountReply::*;
    trace::reply_seen(match i { 0=>FirstRead, 1=>ReadySend, 2=>InitReceive, _=>panic!() });
}
#[cfg(not(candidate))]
fn seen(_i:u8) {}
fn main() {
    let n=std::env::args().nth(1).unwrap().parse::<u8>().unwrap();
    match n {
        0=>{},
        1=>{seen(0);seen(1);seen(2);},
        2=>{bind();seen(1);seen(2);},
        3=>{bind();read(false,11);seen(1);seen(2);},
        4=>{bind();read(true,0);},
        5=>{bind();read(true,0);trace::clock(21);seen(1);seen(1);},
        6=>{bind();read(true,0);trace::clock(21);seen(2);},
        7=>{bind();read(true,0);trace::clock(21);seen(2);seen(1);},
        8=>{bind();read(true,0);trace::clock(116);},
        9=>{bind();read(true,0);trace::clock(21);seen(0);seen(2);seen(1);seen(2);},
        _=>panic!(),
    }
    trace::os_installed_mount_failure_v1();
    trace::os_installed_mount_failure_v1(); // no second replies output
}
