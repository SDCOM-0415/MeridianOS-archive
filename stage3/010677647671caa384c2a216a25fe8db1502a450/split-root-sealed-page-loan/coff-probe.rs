#![no_std]
// Cross-target reachability check only. Platform custody callbacks are
// intentionally external; this file supplies no source or approval.
use core::{ffi::c_void, num::NonZeroU64};
use meridian_provider::home_pair_watch::entry::split::{
    admission::{Admission, Plan, controller::{Controller, Protection, Sample}},
    root_loan::RootPages,
};

pub struct Driver;
pub struct Guard(NonZeroU64);

extern "Rust" {
    fn loan_fixture_current() -> Option<Sample>;
    fn loan_fixture_hold(system: bool) -> Option<NonZeroU64>;
    fn loan_fixture_release(guard: NonZeroU64);
}

impl Drop for Guard {
    fn drop(&mut self) { unsafe { loan_fixture_release(self.0) } }
}

unsafe impl Protection for Driver {
    type Guard = Guard;
    fn sample(&self) -> Option<Sample> { unsafe { loan_fixture_current() } }
    fn lock_system(&self) -> Option<(NonZeroU64, Self::Guard)> {
        let n = unsafe { loan_fixture_hold(true) }?;
        Some((n, Guard(n)))
    }
    fn lock_home(&self) -> Option<(NonZeroU64, Self::Guard)> {
        let n = unsafe { loan_fixture_hold(false) }?;
        Some((n, Guard(n)))
    }
}

#[no_mangle]
pub unsafe extern "Rust" fn root_loan_coff_probe(
    info: *const c_void, first: &'static Plan, station: &'static mut Controller<Driver>,
    lba: u32, out: &mut [u8;4096],
) -> bool {
    out.fill(0);
    unsafe {
        let Some(pending) = station.prepare() else { return false; };
        let Some(transport) = Admission::begin(first,pending.plan()) else { return false; };
        let Some(site) = first.bind() else { return false; };
        let Some(owner) = pending.bind() else { return false; };
        let Some(mut root) = RootPages::open(info, &site, owner, transport) else { return false; };
        root.read_page(lba,out)
    }
}
