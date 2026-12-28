#![no_std]
#[allow(dead_code)]
#[path = "mrd/src/kernel/native_values.rs"]
mod native_values;
#[path = "mrd/src/kernel/installed_monotonic.rs"]
mod installed_monotonic;

#[no_mangle]
pub extern "C" fn sample_now() -> native_values::wire::Reply {
    installed_monotonic::read(native_values::wire::MONOTONIC_NOW)
}
