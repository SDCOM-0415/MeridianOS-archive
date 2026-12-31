#![no_std]
// Link-only Rust caller; no implementation, input, enrollment or device.
#[no_mangle]
pub fn owner_link_only_v1(p: &'static dyn login_owner::BackendV1) -> bool {
    login_owner::register(p).is_ok() && login_owner::review().is_ok()
}
