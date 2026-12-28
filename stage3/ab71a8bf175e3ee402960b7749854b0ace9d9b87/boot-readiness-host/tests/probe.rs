// Only absent providers. No registration or terminal, no storage or PID.
#![no_std]
#![allow(dead_code)]
use core::{mem::size_of, ptr};
#[path = "src/kernel/init_values.rs"] mod ids;
use ids::{Digest, Epoch, Identity};
#[path = "src/kernel/native_values.rs"] mod native_values;
#[path = "src/kernel/installed_mount_trace.rs"] mod trace;
#[path = "src/kernel/installed_providers.rs"] mod providers;

const NO_CONSOLE: u32 = 1;
const NO_CREDENTIALS: u32 = 2;
const PINS: [(u32,[u8;32]); 5] = [(0,[0;32]); 5]; // never consulted
struct Book { frozen: bool, terminal: Option<providers::Terminal>, credentials: Option<providers::Credentials> }
struct Slots { objects: [u64; 20] }
struct Mounts { root: u64, home: u64 }
extern "C" { fn abort() -> !; }
fn invariant() -> ! { unsafe { abort() } }
#[panic_handler] fn failed(_: &core::panic::PanicInfo) -> ! { invariant() }
fn console<T>(_: T, _: impl FnOnce(&mut Book) -> T) -> T { invariant() }
unsafe fn os_installed_init_source_open_v1() -> bool { invariant() }
unsafe fn os_installed_storage_mounts_v1(_: Epoch) -> Mounts { invariant() }

#[no_mangle]
pub extern "C" fn absent_terminal() -> u32 {
    let book = Book { frozen: true, terminal: None, credentials: None };
    // Identity is entirely plain unsigned integers and byte arrays.
    let empty: Identity = unsafe { core::mem::zeroed() };
    match providers::Security::acquire(&book, empty, 0, 0, &Slots { objects: [0;20] }) {
        Err(reason) => reason, Ok(_) => invariant(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn unavailable_login(entry: *const u8, n: u32) -> u32 {
    native_logind::mrd_logind_v1(entry.cast(), n, 0)
}

// Feed scalar events only to the existing diagnostic recorder. Not a BIND,
// read, service, or claim that any such event occurred on a target.
#[no_mangle]
pub extern "C" fn observer(case: u32) {
    use native_values::wire::{TIMEOUT, DENIED};
    if case == 0 { return; }
    trace::clock(0);
    if case == 1 {
        trace::admit(true, 100, 100);
        trace::returned(TIMEOUT.into());
        return;
    }
    trace::admit(true, 1, 100);
    trace::returned(0);
    if case == 6 { trace::clock(100); return; }
    trace::clock(2);
    trace::clock(3);
    trace::admit(false, 4, 103);
    let mut turn = trace::queued();
    trace::os_installed_mount_park_v1(5, true);
    turn.select(trace::take_turn());
    trace::checking();
    match case {
        2 | 3 => {
            trace::checked(if case == 2 { 103 } else { 8 }, turn);
            trace::returned(TIMEOUT.into());
        }
        4 => trace::returned(DENIED.into()),
        5 => (), // unresolved
        _ => invariant(),
    }
}
