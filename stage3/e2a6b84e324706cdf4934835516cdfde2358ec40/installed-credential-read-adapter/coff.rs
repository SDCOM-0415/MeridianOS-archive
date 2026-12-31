#![no_std]
// Link-only, no provider or credentials. Exercise the private Rust ABI
// through native COFF records, verifier and the same dependent rlibs.
use first_account::Deployment;
use logind::{Binding, Challenge, Lookup, Result, Unavailable, Verification};
use login_password::installed_v1::{preflight, LoginV1, OwnerV1};

#[no_mangle]
pub fn mrd_owner_coff_probe(d: Deployment, owner: &dyn OwnerV1, pin: Binding,
                            live: &mut dyn LoginV1, challenge: &Challenge)
        -> Result<Verification> {
    let review = preflight(d, Some(owner))?;
    let mut attempt = review.lookup(pin, challenge.request, challenge.account.name,
                                Some(live))?.ok_or(Unavailable)?;
    if attempt.subject()? != Lookup::Enabled(challenge.account) ||
        attempt.password(challenge.account.claim)? != Some(challenge.password)
    {
        return Ok(Verification::Denied);
    }
    attempt.check(challenge)
}
