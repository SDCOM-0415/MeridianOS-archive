#![no_std]
#[allow(dead_code)]
mod sdk {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/native_v1.rs"));
}
use sdk::{Call, Exit, Reply};

const _: () = {
    let info = Reply {status: 0, value: 47}; // WAIT without SPAWN
    let t = Reply {status: 0, value: u64::MAX - 2};
    assert!(info.wait_request(1, 0).is_some());
    assert!(t.deadline_after_ticks(1).is_some());
    assert!(t.deadline_after_ticks(2).is_none());
};

#[no_mangle]
pub extern "C" fn rs_deadline(t: Reply, span: u64, out: &mut u64) -> i32 {
    let Some(d) = t.deadline_after_ticks(span) else { return 0 };
    *out = d;
    1
}
#[no_mangle]
pub extern "C" fn rs_request(i: Reply, child: u64, deadline: u64, out: &mut Call) -> i32 {
    let Some(q) = i.wait_request(child, deadline) else { return 0 };
    *out = q;
    1
}
#[no_mangle]
pub extern "C" fn rs_result(r: Reply, out: &mut Exit) -> i32 {
    let Some(e) = r.unpack_wait() else { return 0 };
    *out = e;
    1
}
