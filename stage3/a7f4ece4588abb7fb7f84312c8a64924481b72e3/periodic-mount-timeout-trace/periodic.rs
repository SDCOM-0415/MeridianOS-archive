// Static observer state-machine exercise, not hardware/credential emulation.
use std::sync::Mutex;
use std::ffi::{c_char,CStr};
static LOG: Mutex<String> = Mutex::new(String::new());
#[no_mangle]
extern "C" fn os_log(message:*const c_char) {
    LOG.lock().unwrap().push_str(unsafe { CStr::from_ptr(message) }.to_str().unwrap());
}
#[no_mangle]
extern "C" fn os_log_char(c:c_char) { LOG.lock().unwrap().push(c as u8 as char); }
#[no_mangle]
extern "C" fn os_log_uint(n:u64) { LOG.lock().unwrap().push_str(&n.to_string()); }
mod native_values { pub mod wire { pub const TIMEOUT: u32 = 11; } }
mod observer {
    include!(env!("OBSERVER"));
    pub fn reset() {
        OP.store(1,Relaxed);
        for x in [&STEP,&FAILURE,&ROUTE,&IO,&SPENT,&PRE,&POST,&TO_TURN,&TO_CHECK] { x.store(0,Relaxed); }
        clear_times();
        crate::LOG.lock().unwrap().clear();
    }
}
use observer::*;
const OK:u64=0;
const TIMEOUT:u64=11;
const CANCELLED:u64=12;
const CLOSED:u64=13;
fn flush() -> String {
    os_installed_mount_failure_v1();
    std::mem::take(&mut *LOG.lock().unwrap())
}
fn prime(bind:bool, start:u64, deadline:u64, until:u8, status:u64) {
    clock(start);
    admit(bind,start+1,deadline);
    if until != 1 {
        let mut turn=queued();
        assert!(matches!(turn, Turn::Waiting));
        os_installed_mount_park_v1(start+2,true);
        turn.select(take_turn());
        checking();
        checked(if until==4 {deadline} else {start+3},turn);
        if until>=7 {
            os_installed_mount_sample_v1(2,true);
            checking();
            checked(if until==7 {deadline} else {start+4},turn);
        }
    }
    returned(status);
}
fn bind() { prime(true,1,40,8,OK); clock(10); }
fn legacy_cases() {
    for is_bind in [true,false] { for phase in [1,4,5,7,8] {
        reset();
        if !is_bind { bind(); }
        prime(is_bind,20,80,phase,TIMEOUT);
        let line=flush();
        assert!(line.starts_with(&format!("INSTALLED QA: first mount {} 1 {} ",if is_bind {1}else{2},phase)));
        assert!(flush().is_empty());
        print!("{}",line);
    }}
    for timing in [19,80] {
        reset(); bind(); prime(false,20,80,8,OK); clock(timing);
        let msg=flush();
        assert!(msg.starts_with("INSTALLED QA: first mount 2 3 9 "));
        print!("{}",msg);
    }
    reset(); bind(); prime(false,20,80,8,OK);
    let msg=flush();
    assert!(msg.starts_with("INSTALLED QA: first mount 2 4 9 "));
    print!("{}",msg);
    reset(); bind(); prime(false,20,80,8,OK); clock(30);
    assert!(flush().is_empty());
}
#[cfg(os_installed_mount_periodic_trace)]
fn periodic_cases() {
    for phase in [1,4,5,6,7,8] {
        for status in [OK,TIMEOUT,CANCELLED,CLOSED,3] {
            for repeat in 0..3 {
                reset(); bind(); prime(false,20,80,8,OK); clock(30);
                // Prior successful/failed events must not contaminate this request.
                for j in 0..repeat {
                    admit(false,35+j,90+j);
                    assert!(matches!(queued(),Turn::Untracked));
                    checking(); checked(40+j,Turn::Untracked);
                    returned(if j==0 {OK}else{CLOSED});
                }
                admit(false,50,100);
                assert!(matches!(queued(),Turn::Untracked));
                if phase>=4 {
                    // No legacy park, NOTIFY or split capture for this phase.
                    os_installed_mount_park_v1(51,true);
                    assert!(matches!(take_turn(),Turn::Missing));
                    checking();
                    checked(if phase==4 {100}else{52},Turn::Untracked);
                }
                if phase>=6 { os_installed_mount_periodic_sampled_v1(); }
                if phase>=7 {
                    checking();
                    checked(if phase==7 {100}else{53},Turn::Untracked);
                }
                returned(status);
                assert!(LOG.lock().unwrap().is_empty());
                let msg=flush();
                if status==TIMEOUT {
                    let expected=if phase==6 {0}else{phase};
                    assert_eq!(msg,format!("INSTALLED QA: periodic mount timeout {}\n",expected));
                } else { assert!(msg.is_empty()); }
                assert!(flush().is_empty());
            }
        }
    }
    reset(); bind(); prime(false,20,80,8,OK); clock(30);
    // A callback out of order or an unfinished stored observation does not imply a caught timeout.
    os_installed_mount_periodic_sampled_v1();
    returned(TIMEOUT);
    assert!(flush().is_empty());
    reset(); bind(); prime(false,20,80,8,OK); clock(30);
    admit(false,50,100); break_record();
    assert!(flush().is_empty());
    eprintln!("PASS periodic state machine: 90 combinations plus out-of-order and unfinished");
}
#[cfg(os_installed_mount_periodic_trace)]
fn break_record() { checking(); checked(52,Turn::Untracked); os_installed_mount_periodic_sampled_v1(); }
fn main() {
    legacy_cases();
    #[cfg(os_installed_mount_periodic_trace)]
    periodic_cases();
}
