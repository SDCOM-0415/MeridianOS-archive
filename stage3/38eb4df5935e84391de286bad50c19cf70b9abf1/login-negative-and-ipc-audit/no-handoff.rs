#[cfg(test)]
mod no_handoff {
    use super::*;
    use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
    static CASE: AtomicU32 = AtomicU32::new(0);
    static COUNT: AtomicU32 = AtomicU32::new(0);
    static TRACE: AtomicU64 = AtomicU64::new(0);

    #[export_name = "mrd_logind_call_v1"]
    unsafe extern "C" fn mock_wire(p: *const Call) -> Reply {
        let c = unsafe { &*p };
        let op = c.selector as u32;
        let ix = COUNT.fetch_add(1, Relaxed);
        if ix < 8 { TRACE.fetch_or(u64::from(op.wrapping_add(1)) << (8 * ix), Relaxed); }
        match (op, CASE.load(Relaxed)) {
            (native::RECV, 0) if c.a == 5 && c.b != 0 && c.c == 64 && c.d == 0 => {
                unsafe { core::ptr::copy_nonoverlapping(b"stop-v1".as_ptr(), c.b as *mut u8, 7); }
                Reply { status: 0, value: 7 }
            }
            (native::RECV, _) if c.a == 5 && c.b != 0 && c.c == 64 && c.d == 0 => {
                Reply { status: u64::from(native::AGAIN), value: 0 }
            }
            (native::TICKS, 1) if (c.a, c.b, c.c, c.d) == (0,0,0,0) => Reply { status: 0, value: 100 },
            (native::TICKS, 2) if (c.a, c.b, c.c, c.d) == (0,0,0,0) => Reply { status: 0, value: u64::MAX },
            _ => Reply { status: u64::from(native::DENIED), value: 0 },
        }
    }

    #[test]
    fn native_has_no_installed_handoff() {
        let entry = Entry { tag: native::TAG, bytes: 0, tick_hz: 100, pid: 1,
            handles: Handles { input: 1, output: 2, error: 3, send: 4, recv: 5 } };
        // Direct private run(): entry ABI/argv and error-output aren't tested here.
        let recv = u64::from(native::RECV + 1);
        let recv_ticks = recv | (u64::from(native::TICKS + 1) << 8);
        for (case, expected, calls, trace) in [(0, CANCELLED, 1, recv),
             (1, PROVIDER, 2, recv_ticks), (2, CLOCK, 2, recv_ticks)] {
            CASE.store(case, Relaxed);
            COUNT.store(0, Relaxed);
            TRACE.store(0, Relaxed);
            assert_eq!(run(&entry), Err(expected));
            assert_eq!(COUNT.load(Relaxed), calls);
            assert_eq!(TRACE.load(Relaxed), trace);
        }
    }
}
