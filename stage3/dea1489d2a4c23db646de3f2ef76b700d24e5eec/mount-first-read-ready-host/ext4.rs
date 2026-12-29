
// Test-only access to the actual allocation walker. No PREPARE publication.
// The caller owns a fresh disjoint test Seal, not an installed system slot.
pub(crate) unsafe fn qa_pin(view: *const View, uuid: Guid, seal: *mut c_void) {
    assert!(pin(&mut volume(view).ok().unwrap(), uuid,
                 &mut *seal.cast::<Seal>()).is_ok());
}
