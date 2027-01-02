fn main(){
    let info=7u64;
    let p=(&info as *const u64).cast();
    let err=unsafe{meridian_pair_boot::os_boot_pair_review_v1(p)};
    assert_eq!(unsafe{core::ffi::CStr::from_ptr(err)}.to_bytes(), b"independent pair sources unavailable");
    let err=unsafe{meridian_pair_boot::os_boot_pair_review_v1(p)};
    assert_eq!(unsafe{core::ffi::CStr::from_ptr(err)}.to_bytes(), b"pair review refused");
    println!("legacy no-source entry refused first and second call without disk backend");
}
