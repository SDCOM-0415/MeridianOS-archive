#![no_std]
// x86-64 COFF reachability only. Platform states remain external; no
// implementation or authority is linked from this test object.
use meridian_home::ordered::home::output::Previous;
use meridian_provider::home_provider::{
    registration::{self, Control, HomeSource, LivePublication, Publication, Resident, RootSource, Site, Stamp},
    Device, Fence, Grant, HomeIo, Ledger, Lock, Observation, Outcome, Permit, Side,
};

struct Driver(u8);
extern "Rust" { fn probe_current_mount(side: u8) -> Option<Stamp>; }
impl RootSource for Driver { fn sealed_root(&self) -> Option<Stamp> { unsafe { probe_current_mount(self.0) } } }
impl HomeSource for Driver { fn writable_home(&self) -> Option<Stamp> { unsafe { probe_current_mount(self.0) } } }
static R:Driver=Driver(0);
static H:Driver=Driver(1);
static WITNESS:LivePublication=LivePublication::new(&R,&H);
pub struct Disk(&'static Site);
pub struct ControlPlane(&'static Site);
pub struct Absent;
impl Lock for Absent {
    fn observed(&mut self)->Option<(&Fence,Permit)>{None}
    fn read(&mut self,_:Side,_:u32,_:&mut[u8])->Option<usize>{None}
    fn write_home(&mut self,_:&HomeIo<'_>,_:u32,_:&[u8;4096])->Option<usize>{None}
    fn flush_home(&mut self,_:&HomeIo<'_>)->bool{false}
    fn isolate(&mut self){}
    fn bound_root_seal(&mut self,_:&Fence)->bool{false}
    fn read_sealed_root(&mut self,_:&Fence,_:u32,_:&mut[u8;4096])->Option<usize>{None}
}
impl Device for Disk {
    type Held<'a>=Absent;
    fn lock(&mut self)->Option<Absent>{None}
}
impl Resident for Disk {
    type Control=ControlPlane;
    fn enroll(&mut self)->Option<Self::Control>{Some(ControlPlane(self.0))}
}
impl Control for ControlPlane {
    fn enrolled(&self)->Option<&Site>{Some(self.0)}
    fn publication_witness(&self)->Option<&'static LivePublication>{Some(&WITNESS)}
    fn retain(&mut self)->bool{false}
    fn held(&self)->Option<(&Fence,Permit)>{None}
    fn release(&mut self,_:Outcome){}
    fn retire(&mut self){}
}
struct NoIssuer;
impl Ledger for NoIssuer {
    fn reserve(&mut self)->Option<Grant>{None}
    fn current(&mut self)->Option<Observation<'_>>{None}
    fn approve(&mut self,_:Option<Previous<'_>>,_:&[u8],_:u32)->bool{false}
    fn release(&mut self,_:u64,_:Outcome){}
}

#[no_mangle]
pub extern "Rust" fn split_publication_coff_probe(site:&Site, disk:Disk, expected:&Publication)->bool{
    let Some(mut paired)=registration::register(site,NoIssuer,disk,expected) else { return false; };
    paired.retire();
    true
}

use meridian_provider::home_callbacks::{self, Authority, Claim, Job, Station};

pub struct ProtectedIssuer;
static STATION:Station<ProtectedIssuer>=Station::vacant();
extern "Rust" { fn probe_issuer_bound() -> bool; }
impl Authority for ProtectedIssuer {
    type Disk=Disk;
    fn station()->&'static Station<Self>{&STATION}
    fn enrolled(&self)->bool{unsafe{probe_issuer_bound()}}
    fn offer(&self,_:&Claim)->bool{false}
    fn reserve(&mut self,_:&Job)->Option<Grant>{None}
    fn active(&mut self,_:&Job,_:meridian_provider::home_provider::Action)->Option<(&Grant,u64)>{None}
    fn close_time(&mut self,_:&Job)->Option<u32>{None}
}

/// Compilation only: instantiate the original process-ledger registration,
/// not a linked runtime driver or a provider that authorizes writes.
#[no_mangle]
pub unsafe extern "Rust" fn split_station_coff_probe(site:&'static Site, disk:Disk,
                                                    expected:&'static Publication)->bool{
    unsafe { home_callbacks::register_pair(site,ProtectedIssuer,disk,expected) }
}
