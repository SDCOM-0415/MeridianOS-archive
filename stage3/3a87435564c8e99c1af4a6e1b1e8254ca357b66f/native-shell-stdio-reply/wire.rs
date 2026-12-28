#![no_std]
#[allow(dead_code)]
mod wire { include!(concat!(env!("DISTRIBUTION"), "/share/meridian/rust/native_v1.rs")); }
use wire::*;
const _: () = assert!(IO_BYTES==256 && READ==7 && WRITE==8 &&
    CLOSED==13 && CANCELLED==12 && RETRY==16);
#[no_mangle]
pub extern "C" fn rs_call(w:u32, n:u64) -> Call {
    Call::new(if w!=0 {WRITE} else {READ},3,4096,n,FOREVER)
}
