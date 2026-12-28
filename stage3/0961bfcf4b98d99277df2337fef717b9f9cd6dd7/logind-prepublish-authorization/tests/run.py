#!/usr/bin/env python3
"""Compile the real private issue/publish transaction against offline state fixtures."""
from pathlib import Path as P
import hashlib, subprocess, sys, tempfile
if not __debug__: sys.exit("Use Python with assertions enabled")
tests=P(__file__).resolve().parent
src=P(sys.argv[1]).resolve()
k=src/'src/kernel'
old=sys.argv[2:]==['--reference']
def read(name): return (k/name).read_text()
def cut(name,at):
    t=read(name)
    assert t.count(at)==1
    return t[:t.index(at)]
assert 'Service::open_installed(None,' in read('../user/logind/native.rs')
assert ('authority::committed_login(&grant)' in read('installed_children.rs')) != old
children=read('installed_children.rs')
issuer=read('installed_authority.rs')
assert children.count('if token != 0 && result.is_err() && !unsafe { crate::os_user_space_destroy_v1(staging(token)) }')==1
assert 'g.store().first.workers.source.is_some()' in children and 'g.store().first.source.is_some()' in read('process_init.rs')
assert issuer.count('b.installed = true')==1 and 'b.installed = false' not in issuer
assert issuer.index('os_process_init_source_v1(first) && os_process_installed_children_v1(children)') < issuer.index('b.installed = true')
assert 'if b.frozen { return false; }' in issuer
print('source: one-shot dual registration; staging abort before wake; login unassigned',flush=True)
for f in ['installed_children','installed_authority','installed_providers','ipc']:
    print(f,hashlib.sha256((k/(f+'.rs')).read_bytes()).hexdigest(),flush=True)
with tempfile.TemporaryDirectory(prefix='login-prereq-') as root:
    p=P(root)
    def put(name,t): (p/name).write_text(t)
    def run(*args): subprocess.run(args,cwd=p,check=True,timeout=120)
    for name in ['init_values','installed_storage_ipc','installed_supervisor']:
        put(name+'.rs',read(name+'.rs'))
    put('installed_child_io.rs',read('installed_child_io.rs')+'''
impl State { pub(super) fn host_empty(&self)->bool{self.login.is_none()} }
''')
    for name in ['installed_authority','installed_providers']:
        put(name+'.rs',read(name+'.rs')+'\n'+(tests/(name[10:]+'.rs')).read_text())
    put('installed_children.rs',cut('installed_children.rs','pub(super) fn poll() {')+'\n'+(tests/'checks.rs').read_text())
    # Only single-byte host samples; there is no boot program or real seal.
    rows=','.join('(%d,%s)'%(role,list(hashlib.sha256(bytes([role])).digest())) for role in [1,3,4,5,6])
    reader=read('../boot/installed/reader.c')
    a=reader.index('bool os_installed_sha256_v1(')
    b=reader.index('\n}',a)+2
    put('digest.c','#include <stdbool.h>\n#include "inner.h"\n'+reader[a:b]+'\n')
    put('process_init.rs',cut('process_init.rs','fn error(status: u32)').replace(
        '#[path = "../resources/installed_pins.rs"]\nmod pins;', '''mod pins {
            pub const PINS:[(u32,[u8;32]);5]=[%s];
        }'''%rows))
    put('process_init_calls.rs','''use super::*;
pub(super) fn read(_:Space,_:u64,_:usize)->Option<[u8;256]>{unreachable!()}
pub(crate) fn dispatch() {unreachable!()}
''' + '\n'.join(l for l in read('process_init_calls.rs').splitlines() if 'pub(super) fn err(' in l or 'pub(super) fn ok(' in l))
    put('ipc.rs',read('ipc.rs')+'''
#[no_mangle] pub extern "C" fn host_counts()->u64 {
    guarded(|s|Ok(100*s.principals.iter().filter(|&&p|p!=0).count() as u64 +
        s.endpoints.iter().filter(|e|e.token!=0).count() as u64)).unwrap()
}
''')
    put('driver.rs',(tests/'driver.rs').read_text())
    vendor=src/'src/vendor/bearssl'
    for opt,cc,level in [('2','gcc','-O2'),('z','clang','-Oz')]:
        run(cc,level,'-std=c17','-Wall','-Wextra','-Werror','-fPIC','-I',vendor,'-c',
            'digest.c',vendor/'dec32be.c',vendor/'enc32be.c',vendor/'sha2small.c')
        print('reference',old,'opt',opt,flush=True)
        rust=['rustc','--edition=2021','-Cpanic=abort','-Coverflow-checks=yes','-Copt-level='+opt,
              '--cfg','os_installed_init','--cfg','os_installed_authority','--cfg','os_installed_login_files']
        run(*rust,'--crate-type=rlib',k/'native_abi.rs')
        run(*rust,'--crate-type=lib','--emit=obj','ipc.rs','-o','ipc.o')
        run(*rust,*(['--cfg','reference'] if old else []),'-Dwarnings','--extern','native_abi=libnative_abi.rlib',
            *['-Clink-arg='+n+'.o' for n in ['ipc','digest','dec32be','enc32be','sha2small']],'driver.rs','-o','host')
        run('./host')
