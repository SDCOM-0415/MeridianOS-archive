"""Substitute only the upstream service fact. Never build a guest from this tree."""
from pathlib import Path
from shutil import copytree
import sys
d=Path(sys.argv[1])
copytree('src/kernel',d/'src/kernel')
for path in ('src/arch','src/resources','sdk'):
    (d/path).symlink_to(Path(path).resolve(),target_is_directory=True)
p=d/'src/kernel/installed_children.rs'
s=p.read_text()
key='pub(crate) fn ready_login(s: &mut Store) -> Option<Login> {'
assert s.count(key)==1
s=s.replace(key,key+'''
    extern "C" {
        fn service(out: &mut [u8;240]) -> bool;
    }
    let mut raw = [0u8;240];
    // The host supplies only the synthetic service/volume boundary,
    // not the ordinary session, leader, mapped space, streams or PTY.
    if unsafe { service(&mut raw) } {
        if raw[232]==0 { return None; }
        let ids = |i: usize| unsafe {
            core::ptr::read_unaligned(raw.as_ptr().add(i).cast::<Identity>())
        };
        let word = |i: usize| u64::from_ne_bytes(raw[i..i+8].try_into().unwrap());
        return Some(Login { init:ids(0), worker:ids(96), input:word(192), output:word(200),
                            error:word(208), root:word(216), home:word(224) });
    }''')
p.write_text(s)
# Match the four existing services' occupied process slots without
# assigning any ordinary identity, role, task or credential.
p=d/'src/kernel/process.rs'
p.write_text(p.read_text()+'''
#[no_mangle]
extern "C" fn reserve_service_pids() {
    let mut g = Guard::enter().unwrap();
    assert!(g.supervisor);
    let s=g.store();
    assert!(s.issued==0);
    for i in 0..4 {s.slots[i].pid=i as u64+1;}
    s.issued=4;
}
#[no_mangle]
extern "C" fn shell_poll() {
    native_sessions::pty::installed::poll()
}
''')
