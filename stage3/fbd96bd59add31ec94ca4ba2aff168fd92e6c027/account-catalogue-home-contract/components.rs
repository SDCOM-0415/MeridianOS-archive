// Host fixture. Only value parsers: no files, reservations or device objects.
extern crate accounts;
extern crate registry;
use first::Name;
use home::ordered::home::output::{Mode, Target};

#[no_mangle]
pub extern "C" fn os_scheduler_service_context_v1() -> bool {
    true // This fixture is single-threaded.
}

// Both spans are private non-null C fixture arrays valid for their supplied lengths.
#[no_mangle]
unsafe extern "C" fn components(a: *const u8, al: usize, b: *const u8, bl: usize) -> u32 {
    let account = unsafe { std::slice::from_raw_parts(a, al) };
    let leaf = unsafe { std::slice::from_raw_parts(b, bl) };
    let mut src = account.to_vec();
    let mut base = leaf.to_vec();
    let parsed = Name::parse(&src).ok();
    let targets = [Mode::Replace, Mode::Append].map(|mode| Target::new(&src, &base, mode));
    src.fill(0xfe);
    base.fill(0xfe);

    let mut bits = 0;
    if let Some(name) = parsed {
        assert_eq!(name.as_bytes(), account);
        bits |= 1;
    }
    for (i, t) in targets.iter().enumerate() {
        if let Some(value) = t {
            assert_eq!(value.account(), account);
            assert_eq!(value.name(), leaf);
            assert_eq!(value.mode, [Mode::Replace, Mode::Append][i]);
            bits |= 2 << i;
        }
    }
    bits
}
