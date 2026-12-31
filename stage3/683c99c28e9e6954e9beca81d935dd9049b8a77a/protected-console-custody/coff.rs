#![no_std]
// Link-only forwarding adapter. No concrete authority, secret or caller.
use login_owner::{Approval, BackendV1, Boot, Lease, custody_v1::{self as vault, SourceV1, Window}};
use login_password::installed_v1::{AttemptId, Review, Loan, Scope};
use logind::{Request, Challenge, Verification, Result};
use core::num::NonZeroU64 as Serial;
pub struct Forward(&'static dyn SourceV1);
unsafe impl BackendV1 for Forward {
    fn active(&self)->Option<&'static Approval>{self.0.active()}
    fn reserve(&self, s:&Scope, b:&Boot)->Option<Serial>{self.0.reserve(s,b)}
    fn bind(&self, l:&Lease, r:&'static Review<'static>)->bool{self.0.bind(l,r)}
    fn current(&self)->Option<Lease>{self.0.current()}
    fn detach(&self,l:&Lease){self.0.detach(l)}
    fn release(&self,l:&Lease){self.0.release(l)}
}
unsafe impl SourceV1 for Forward {
    fn window(&self)->Option<Window>{self.0.window()}
    fn withdraw(&self,r:Request){self.0.withdraw(r)}
    fn verifier(&self)->Option<AttemptId>{self.0.verifier()}
    fn observe(&self,id:&AttemptId,l:&mut Loan)->Result<()>{self.0.observe(id,l)}
    fn draw(&self,id:&AttemptId,b:&mut [u8;16])->Result<()>{self.0.draw(id,b)}
}
#[no_mangle]
pub fn owner_link_only_v1(p:&'static Forward)->bool {
    vault::register(p).is_ok() && login_owner::review().is_ok()
}
#[no_mangle]
pub fn worker_link_only_v1(c:&Challenge)->Result<Verification> { vault::verify(c) }
