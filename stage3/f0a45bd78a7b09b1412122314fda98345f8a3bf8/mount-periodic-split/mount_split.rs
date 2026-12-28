mod native_values { pub mod wire { pub const TIMEOUT: u32 = 11; } }
use std::{ffi::{c_char,CStr},sync::Mutex};
static OUT: Mutex<String> = Mutex::new(String::new());
#[no_mangle] extern "C" fn os_log(s: *const c_char) { OUT.lock().unwrap().push_str(unsafe {CStr::from_ptr(s)}.to_str().unwrap()); }
#[no_mangle] extern "C" fn os_log_uint(n: u64) { OUT.lock().unwrap().push_str(&n.to_string()); }
#[no_mangle] extern "C" fn os_log_char(c: c_char) { OUT.lock().unwrap().push(c as u8 as char); }
mod production {
    include!(concat!(env!("MRD_SRC"),"/src/kernel/installed_mount_trace.rs"));
    fn reset() {
        clear_times();
        for f in [&STEP,&FAILURE,&ROUTE,&IO,&SPENT,&PRE,&POST,&TO_TURN,&TO_CHECK] { f.store(0,Relaxed); }
        OP.store(1,Relaxed);
        crate::OUT.lock().unwrap().clear();
    }
    fn expect(out: &str) {
        os_installed_mount_failure_v1();
        os_installed_mount_failure_v1();
        assert_eq!(&*crate::OUT.lock().unwrap(),out);
    }
    const TIMEOUT: u64 = crate::native_values::wire::TIMEOUT as u64;
    fn select(t: &mut Turn) { t.select(take_turn()); }
    fn pending(t: Turn,at:u64) { checking(); checked(at,t); }
    fn first(bind: bool) {
        clock(0); admit(bind,1,100);
        let mut t=queued(); os_installed_mount_park_v1(2,true); select(&mut t);
        pending(t,3); os_installed_mount_sample_v1(1,true); pending(t,4); returned(0); clock(5);
    }
    pub fn run() {
        reset(); first(true); clock(90); admit(false,92,100);
        let mut t=queued(); os_installed_mount_park_v1(95,true); select(&mut t);
        pending(t,100); returned(TIMEOUT);
        expect("INSTALLED QA: first mount 2 1 4 1 0 2 2 2\nINSTALLED QA: mount split 1 2\n");
        #[cfg(os_installed_mount_periodic_trace)] {
            let start=|| { reset(); first(true); first(false); assert_eq!(OP.load(Relaxed),PERIODIC); admit(false,0,100); queued() };
            let mut t=start(); os_installed_mount_park_v1(0,true); select(&mut t);
            pending(t,100); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 4\nINSTALLED QA: periodic mount split 1 1 7\n");
            let mut t=start(); os_installed_mount_park_v1(0,false); os_installed_mount_park_v1(90,true); select(&mut t);
            pending(t,100); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 4\nINSTALLED QA: periodic mount split 2 6 3\n");
            let mut t=start(); os_installed_mount_park_v1(0,true); let _older=take_turn(); another(); select(&mut t);
            pending(t,100); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 4\nINSTALLED QA: periodic mount split 5 0 0\n");
            let mut t=start(); os_installed_mount_park_v1(5,false); os_installed_mount_park_v1(4,true); select(&mut t);
            pending(t,100); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 4\nINSTALLED QA: periodic mount split 2 8 8\n");
            let mut t=start(); os_installed_mount_park_v1(0,true); select(&mut t); select(&mut t);
            pending(t,100); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 4\nINSTALLED QA: periodic mount split 1 9 9\n");
            let mut t=start();
            for status in [0,0,1] {
                os_installed_mount_park_v1(0,true); select(&mut t); pending(t,1);
                os_installed_mount_periodic_sampled_v1(); pending(t,2); returned(status);
                for f in [&STEP,&ROUTE,&POST,&TO_TURN,&TO_CHECK,&NOTED] { assert_eq!(f.load(Relaxed),0); }
                admit(false,0,100); t=queued();
            }
            select(&mut t); pending(t,100); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 4\n");
            let mut t=start(); os_installed_mount_park_v1(0,true); select(&mut t); pending(t,2);
            os_installed_mount_periodic_sampled_v1(); pending(t,100); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 7\nINSTALLED QA: periodic mount split 1 1 2\n");
            reset(); first(true); first(false); admit(false,100,100); another(); returned(TIMEOUT);
            expect("INSTALLED QA: periodic mount timeout 1\n");
        }
        #[cfg(not(os_installed_mount_periodic_trace))] {
            reset(); first(true); first(false); admit(false,100,100); another(); returned(TIMEOUT);
            expect("");
        }
    }
}
fn main(){production::run(); println!("PASS: host trace transitions only");}
