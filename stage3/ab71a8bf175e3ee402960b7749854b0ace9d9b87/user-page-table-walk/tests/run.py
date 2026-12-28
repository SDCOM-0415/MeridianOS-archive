#!/usr/bin/env python3
"""Run the same inert page-table fixtures against two source trees. Linux/x86-64."""
from hashlib import sha256
from pathlib import Path
from subprocess import run, check_output
from tempfile import TemporaryDirectory
import sys
import re

test = Path(__file__).resolve().parent
old, new = [Path(x).resolve() for x in sys.argv[1:]]
tables = "src/arch/x86_64/user_tables.rs"
core = "src/kernel/user_space.rs"
elf = "src/arch/x86_64/early_elf.rs"
def digest(path):
    return sha256(path.read_bytes()).hexdigest()

assert digest(old/tables) == 'e2e119cfe5a73b431a7fc56e0e9aa4aba7604a38b0a9274dc0acf1dca67e3610'
assert digest(new/tables) == '5550b8abf44b586badb90012c0515ac5a92f7e5e136cf3352279467572a84a42'
for name in [core, elf, "src/kernel/early_plan.rs", "src/kernel/user_copy.rs"]:
    assert digest(old/name) == digest(new/name)
    print(name, digest(new/name))

def extract(src, start, end):
    a = src.index(start)
    return src[a:src.index(end, a)]

orig, updated = (r.joinpath(tables).read_text() for r in (old, new))
signature = '    pub(super) unsafe fn intact('
stop = '    // Store::find'
oracle, current = (extract(s,signature,stop) for s in (orig,updated))
assert orig.replace(oracle, current) == updated
assert extract(oracle, signature, '        // The validated') == extract(current, signature, '        // The ELF')
decl = (new/core).read_text()
preamble = extract(decl,'const IMAGE_PAGES:', 'const _: () = assert!(size_of::<Buffer>')
preamble += extract(decl,'#[repr(C)]\n#[derive(Clone, Copy, Default)]\npub struct Info', 'const _: () = assert!(size_of::<Handle>')
programs = []
for name in ['mountd', 'init', 'deviced', 'logind', 'mrdsh']:
    path = f'build/native-{name}/{name}'
    assert digest(new/path)==digest(old/path)
    programs.append(new/path)
    print(name, digest(new/path))
print(check_output(['rustc','--version'], text=True).strip())

with TemporaryDirectory() as td:
    tmp = Path(td)
    for name in ('early_plan.rs','user_copy.rs'):
        (tmp/name).write_bytes((new/'src/kernel'/name).read_bytes())
    (tmp/'types.rs').write_text(preamble)
    (tmp/'fixture.rs').write_bytes((test/'fixture.rs').read_bytes())
    body = updated.replace(current, current+oracle.replace('fn intact(', 'fn before('))
    load = '    ptr::read_volatile((frame as *const u64).add(index))'
    assert body.count(load) == 1
    (tmp/'tables.rs').write_text(body.replace(load,'    #[cfg(trace)] super::record(frame, index);\n'+load))
    flags = ['rustc','--edition=2021','-Dwarnings','-Cpanic=abort',
             '-Cno-vectorize-loops','-Cno-vectorize-slp']
    run(flags + ['-Copt-level=2','--emit=obj','--crate-type=lib',elf,'-o',tmp/'parser.o'],
        cwd=new,check=True)
    for profile in ['s', 'z', '2']:
        # The first profile below matches installed-root-programs (authority off).
        opts = flags + ['-Copt-level='+profile]
        for label, root in [('before', old), ('after',new)]:
            obj = tmp/f'{label}.obj'
            run(opts+['--crate-type=lib','--emit=obj','--target','x86_64-unknown-uefi',
                      '-Cno-redzone=yes','--cfg','os_installed_init','--cfg','os_native_context',
                      '--cfg','os_native_gate','--cfg','os_service_tasks',core,'-o',obj],
                cwd=root,check=True)
            if profile=='s':
                assert obj.read_bytes() == (root/'build/installed-root/boot/space.obj').read_bytes()
                assert any('3Map6intact' in s and 'space.obj' in s for s in
                           (root/'build/installed-root/kernel.map').read_text().splitlines())
            code = check_output(['llvm-objdump','--disassemble','--demangle','--reloc',
                                 '--no-show-raw-insn',obj],text=True)
            part = extract(code,'<user_space::arch::Map::intact::','\n\n')
            size = check_output(['llvm-size',obj],text=True).splitlines()[1].split()[0]
            print('COFF', profile,label,'text='+size,'next_if=' + str('next_if' in part),digest(obj))
            # Only the pinned rustc output below has had these exact instruction
            # paths reviewed. This is not a timing or total instruction count.
            paths = {
                '6f60e7aef015679b245303363448cb6bd0be43f603f050f20142162be2aef51d':
                    (25, [(0x1f2,0x20c),(0x22a,0x233),(0x25b,0x25e),(0x267,0x289)]),
                'fd52f5bad29d6625e77ae03edebd53c79fa85bc4404469ffae2e2c2cfd1584e8':
                    (5, [(0x243,0x254)]),
            }
            if digest(obj) in paths:
                count, ranges = paths[digest(obj)]
                body = re.findall(r'^\s*([0-9a-f]+):\s+([a-z]+)',part,re.M)
                ops = [op for pc,op in body if any(a<=int(pc,16)<=b for a,b in ranges)]
                assert len(ops)==count
                print('steady empty slot with later leaf',count,' '.join(ops))
        for mode in ['trace','plain']:
            extra = (['--cfg','trace','-Coverflow-checks=yes','-Cdebug-assertions=yes']
                     if mode == 'trace' else [])
            print('host',profile,mode,flush=True)
            run(opts+extra+['-Clink-arg=parser.o','fixture.rs','-o','run'],cwd=tmp,check=True)
            run([tmp/'run']+programs,cwd=tmp,check=True)
