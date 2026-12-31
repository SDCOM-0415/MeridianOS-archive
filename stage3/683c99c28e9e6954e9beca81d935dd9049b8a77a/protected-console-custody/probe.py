"""Observe zeroization in a temporary host-only copy; never export contents."""
import pathlib,sys
p=pathlib.Path(sys.argv[1]);s=p.read_text()
needle='''                unsafe { ptr::write_volatile(out, [0; MAX_BYTES]); }
                self.cancel();'''
assert s.count(needle)==1
s=s.replace(needle, '''                unsafe { ptr::write_volatile(out, [0; MAX_BYTES]); }
                assert!(out.iter().all(|v| *v == 0) && unsafe { os_thread_can_park_v1() });
                WIPED.store(true, Ordering::Release);
                self.cancel();''')
s+="""
static WIPED: AtomicBool = AtomicBool::new(false);
pub fn failed_copy_clean() -> bool { WIPED.load(Ordering::Acquire) }
pub fn stage() -> u8 {
    access(|s| {
        let all_zero = s.secret.iter().all(|v| *v == 0);
        if matches!(s.stage, Stage::Stored | Stage::Checking) {
            assert!(!all_zero && (15..=256).contains(&s.len));
        } else { assert!(all_zero && s.len==0); }
        match s.stage {
            Stage::Empty=>0,Stage::Captured=>1,Stage::Stored=>2,
            Stage::Checking=>3,Stage::Spent=>4,Stage::Checked=>5
        }
    }).unwrap()
}
"""
p.write_text(s)
