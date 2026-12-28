#![no_std]
pub mod native_v1 {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/native_v1.rs"));
}
pub mod start_data_v1 {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/start_data_v1.rs"));
}
pub mod native_args_v1 {
    include!(concat!(env!("MERIDIAN_SDK_DIR"), "/share/meridian/rust/native_args_v1.rs"));
}

#[repr(C)]
pub struct Span { data: *const u8, length: usize }
#[repr(C)]
pub struct Meta {
    value: Span, pid: u64, output: u64, hz: u32, status: u32, argc: u16, envc: u16,
}

// The host provides a valid immutable input span and disjoint space for
// 64 observations and one header. No kernel gate or process API is linked.
#[no_mangle]
pub unsafe extern "C" fn inspect(input: *const u8, n: usize, fields: *mut Span,
                                  meta: *mut Meta) -> i32 {
    let raw = core::slice::from_raw_parts(input, n);
    let Some(mut a) = native_args_v1::Arguments::open(raw) else { return 0 };
    if !(1..=64).contains(&a.argc()) || a.envc() > 64 { return -1; }
    let entry = a.entry();
    if entry as *const native_v1::Entry as *const u8 != input
        || entry.bytes as usize != n || entry.tag != native_v1::TAG { return -2; }
    let (status, value) = match a.environment(b"A") {
        Ok(v) => (0, Span {data: v.as_ptr(), length: v.len()}),
        Err(e) => (e, Span {data: core::ptr::null(), length: 0}),
    };
    if !matches!(a.environment(b"="), Err(start_data_v1::START_INVALID_V1))
        || !matches!(a.environment(b"Absent"), Err(start_data_v1::START_MISSING_V1)) {
        return -3;
    }
    for i in 0..a.argc() {
        let Some(field) = a.next() else { return -4 };
        fields.add(i as usize).write(Span {data: field.as_ptr(), length: field.len()});
    }
    if a.next().is_some() || a.next().is_some() { return -5; }
    meta.write(Meta {value, pid:entry.pid, output:entry.handles.output, hz:entry.tick_hz,
                     status, argc:a.argc(), envc:a.envc()});
    1
}
