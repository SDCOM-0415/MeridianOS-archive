#!/usr/bin/env python3
"""Isolated host check. Never runs a target ELF or registers a deployment provider."""
import hashlib, pathlib, subprocess, sys, tempfile
if not __debug__:
    sys.exit("Use Python with assertions enabled")
P = pathlib.Path
src = P(sys.argv[1]).resolve()
tests = P(__file__).resolve().parent
kernel = src / "src/kernel"
def read(path):
    return (kernel/path).read_text()
def section(path, begin, end):
    text=read(path)
    assert text.count(begin)==1 and text.count(end)==1
    return text[text.index(begin):text.index(end)]
# The fixture provides a synthetic ledger, not a counterfeit login backend.
# IPC and the entire worker I/O unit are built unchanged; accessors are
# appended to its isolated temporary module for assertions and park steps.
decl = section('installed_children.rs', '#[repr(C)]\n#[derive(Clone, Copy, PartialEq)]\nstruct Five', 'type Stage =')
decl += section('installed_children.rs', 'fn role(n: usize)', 'fn digest(n:')
decl += section('installed_children.rs', '#[derive(Clone, Copy, PartialEq)]\nstruct Ticket', 'impl State {')
decl += section('installed_children.rs', 'pub(super) fn live(s:', 'pub(crate) fn active(g:')
io=read('installed_child_io.rs')
base=len(sys.argv)==3 and sys.argv[2]=='--reference'
if base:
    assert hashlib.sha256(io.encode()).hexdigest()=="285376d47ac3493114e54331fa5a610fd4d9ca3de984ebfadd6c19cc76311264"

for name in ['installed_child_io.rs','installed_children.rs','installed_storage_ipc.rs','ipc.rs',
             'native_abi.rs','../user/logind/native.rs']:
    print(name,hashlib.sha256((kernel/name).read_bytes()).hexdigest(),flush=True)
assert 'Service::open_installed(None,' in read('../user/logind/native.rs')
with tempfile.TemporaryDirectory(prefix='control-wait-') as t:
    tmp=P(t)
    def run(*args):
        subprocess.run(args, cwd=t, check=True, timeout=90)
    (tmp/'decl.rs').write_text(decl)
    (tmp/'workers').mkdir()
    (tmp/'workers/io.rs').write_text(io+'\ninclude!("checks.rs");\n')
    (tmp/'workers/installed_storage_ipc.rs').write_text(read('installed_storage_ipc.rs'))
    for file in ['driver.rs','checks.rs']:
        (tmp/('workers' if file=='checks.rs' else '.')/file).write_text((tests/file).read_text())
    (tmp/'init_values.rs').write_text(read('init_values.rs'))
    for cc,opt,ropt,san in [('gcc','-O2','2',['-fsanitize=undefined','-fno-sanitize-recover=all']),
                             ('clang','-Oz','z',[])]:
        print('profile',cc,opt,'ubsan='+str(bool(san)), 'rust',ropt,flush=True)
        for mod in ['bytes','start_data']:
            run(cc,opt,*san,'-std=c17','-fPIC','-Wall','-Wextra','-Werror','-I',src/'sdk/include',
                '-c',src/f'sdk/src/{mod}.c','-o',mod+'.o')
        rust=['rustc','--edition=2021','-Cpanic=abort','-Coverflow-checks=yes',
              '-Crelocation-model=pic','-Copt-level='+ropt,'-L','dependency=.']
        lib=[*rust,'--crate-type=rlib']
        run(*lib,kernel/'native_abi.rs')
        run(*lib,'--crate-name=first_account',src/'src/user/first_account/lib.rs')
        run(*lib,'--crate-name=logind','--extern','first_account=libfirst_account.rlib',
            src/'src/user/logind/lib.rs')
        run(*lib,'--crate-name=entry','--extern','logind=liblogind.rlib',src/'src/user/logind/native.rs')
        for authority in [False, True]:
            cfg=['--cfg','os_installed_init']
            if base: cfg+=['--cfg','old_code']
            if authority: cfg+=['--cfg','os_installed_authority']
            run(*rust,*cfg,'--crate-type=lib','--emit=obj',kernel/'ipc.rs','-o','ipc.o')
            run(*rust,*cfg,'-Dwarnings','--extern','native_abi=libnative_abi.rlib',
                '--extern','entry=libentry.rlib','-Clink-arg=ipc.o',
                '-Clink-arg=bytes.o','-Clink-arg=start_data.o',
                *(['-Clink-arg=-lubsan'] if san else []),'driver.rs','-o','host')
            run('./host')
