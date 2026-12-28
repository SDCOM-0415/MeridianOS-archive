// Negative entry-point control. Empty ledger and uninhabited lock: there is
// no synthetic Grant, no record, no disk, no second source and no registration.
use meridian_home::{ordered::{Error, home::{Workspace,
    output::{Previous, Storage}}}, Status};
use meridian_provider::home_provider::{Device, Fence, Grant, Ledger, Lock, Observation, Outcome, Provider};
#[cfg(os_home_pair)] use meridian_provider::home_provider::{HomeIo, Permit, Side};
use std::cell::Cell;

struct Empty<'a>(&'a Cell<u32>);
impl Ledger for Empty<'_> {
    fn reserve(&mut self) -> Option<Grant> {
        self.0.set(self.0.get() + 1);
        std::hint::black_box(None)
    }
    fn current(&mut self) -> Option<Observation<'_>> { panic!("no reservation") }
    fn approve(&mut self, _: Option<Previous<'_>>, _: &[u8], _: u32) -> bool { panic!("no request") }
    fn release(&mut self, _: u64, _: Outcome) { panic!("no lease") }
}
struct Absent;
enum Never {}
impl Device for Absent {
    type Held<'a> = Never;
    fn lock(&mut self) -> Option<Never> { panic!("must reject before lock") }
}
#[cfg(not(os_home_pair))]
impl Lock for Never {
    fn observed(&mut self) -> Option<Fence> { match *self {} }
    fn read(&mut self, _: u32, _: &mut [u8]) -> bool { match *self {} }
    fn write(&mut self, _: u32, _: &[u8;4096]) -> bool { match *self {} }
    fn flush(&mut self) -> bool { match *self {} }
    fn isolate(&mut self) { match *self {} }
}
#[cfg(os_home_pair)]
impl Lock for Never {
    fn observed(&mut self) -> Option<(&Fence, Permit)> { match *self {} }
    fn read(&mut self, _: Side, _: u32, _: &mut [u8]) -> Option<usize> { match *self {} }
    fn write_home(&mut self, _: &HomeIo<'_>, _: u32, _: &[u8;4096]) -> Option<usize> { match *self {} }
    fn flush_home(&mut self, _: &HomeIo<'_>) -> bool { match *self {} }
    fn isolate(&mut self) { match *self {} }
}

fn main() {
    let count = Cell::new(0);
    let mut provider = Provider::new(Empty(&count), Absent);
    let mut storage = Box::new(Storage::EMPTY);
    let mut work = Box::new(Workspace::EMPTY);
    let error = provider.stage(&mut storage, &mut work).err();
    assert_eq!(error, Some(Error::Rejected(Status::NotPublic as u32)));
    assert_eq!(count.get(), 1);
    println!("provider pair={} reserve=1 grant=none {:?} lock=0 io=0", cfg!(os_home_pair), error.unwrap());
}
