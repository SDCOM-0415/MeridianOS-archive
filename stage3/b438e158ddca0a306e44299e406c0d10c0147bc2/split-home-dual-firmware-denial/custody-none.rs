#![no_std]
use core::num::NonZeroU64;
use meridian_provider::home_pair_watch::entry::split::admission::controller::{Controller,Protection,Sample};
// Sample/locks cannot be called: no inhabitant and no controller.
pub enum NoDevice {}
unsafe impl Protection for NoDevice {
    type Guard = NoDevice;
    fn sample(&self)->Option<Sample>{match *self{}}
    fn lock_system(&self)->Option<(NonZeroU64,Self::Guard)>{match *self{}}
    fn lock_home(&self)->Option<(NonZeroU64,Self::Guard)>{match *self{}}
}
pub fn controller_v1()->Option<&'static mut Controller<NoDevice>> {None}
