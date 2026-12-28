#![no_std]

#[allow(dead_code)]
mod wire {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/native_v1.rs"));
}
use wire::{Call, Reply, SEND, RECV, FOREVER};

const _: () = {
    assert!(Call::ipc(SEND, 1, 2, 64, FOREVER).is_some());
    assert!(Call::ipc(RECV, 1, 2, 63, 0).is_none());
    let reply = Reply { status: 0, value: 1 };
    assert!(reply.unpack_ipc(Call::new(SEND, 1, 2, 2, 0)).is_none());
    assert!(matches!(reply.unpack_ipc(Call::new(RECV, 1, 2, 64, 0)), Some(1)));
};

// All-zero Call and byte count 0 are reserved fixture sentinels for None.
#[no_mangle]
pub extern "C" fn rust_request(op: u32, h: u64, va: u64, n: u64, d: u64) -> Call {
    Call::ipc(op, h, va, n, d).unwrap_or(Call { selector: 0, a: 0, b: 0, c: 0, d: 0 })
}

#[no_mangle]
pub extern "C" fn rust_unpack(call: Call, reply: Reply) -> u32 {
    reply.unpack_ipc(call).unwrap_or(0)
}
