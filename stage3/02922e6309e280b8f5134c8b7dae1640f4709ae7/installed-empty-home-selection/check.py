#!/usr/bin/env python3
"""Pure bare-directory and isolated selector tests. No deployment records, authority or media."""
from pathlib import Path
from subprocess import check_call, check_output, run
from tempfile import TemporaryDirectory
from hashlib import sha256, md5
from struct import unpack_from
import sys

if not __debug__:
    raise SystemExit("run without -O")
here = Path(__file__).resolve().parent
base = '3a87435564c8e99c1af4a6e1b1e8254ca357b66f'
kernel = Path('src/kernel')
selection = Path('src/boot/installed/selection.rs').read_text()
view = (kernel/'installed_view.rs').read_text()
mount = (kernel/'ext4_mount.rs').read_text()
probe = (kernel/'ext4_probe.rs').read_text()
module = (kernel/'module_services.c').read_text()
header = Path('include/os/installed_selection.h').read_text()
def before(path):
    return check_output(['git', 'show', f'{base}:{path}'])
def extract(text, start, end):
    i = text.index(start)
    return text[i:text.index(end, i)]
def ordered(text, *snippets):
    for snippet in snippets:
        text = text[text.index(snippet) + len(snippet):]

# Distinguish actual C/Rust wiring from the synthetic provider test below.
assert before(kernel/'ext4_probe.rs').decode() == probe
assert before('include/os/ext4_probe.h') == Path('include/os/ext4_probe.h').read_bytes()
assert before('src/resources/system_package.rs') == Path('src/resources/system_package.rs').read_bytes()
assert before('src/resources/install_bundle.rs') == Path('src/resources/install_bundle.rs').read_bytes()
assert before('include/os/installed_selection.h').decode().split('void os_installed_stop_v1')[0].rstrip() == \
       header.split('/* Private v2 callbacks')[0].rstrip()
scope = '#if OS_INSTALLED_SELECTION\n_Static_assert(OS_INSTALL_DISK_LIMIT'
assert before(kernel/'module_services.c').decode().split(scope)[0] == module.split(scope)[0]
assert module.split(scope)[1].strip().endswith('#endif')
ordered(module.split(scope)[1], 'sizeof(struct installed_ext4_v1)', 'deps[1]->version != OS_MODULE_ABI_V1',
        'deps[1]->size < sizeof(struct installed_ext4_v1)', '!v->base.inspect || !v->inspect_home || !v->check || !v->visit',
        'mounted_ext4 = v;', 'os_ext4_probe_installed_home_v1(view, p->expected, &p->result.report)',
        'probe_storage->inspect(key, length, visit_installed_home, &tmp)', 'if (rc == OS_PARTUUID_OK)',
        'if (tmp.result.status == OS_EXT4_OK) *out = tmp.result.report;',
        '.inspect = inspect_ext4', '.inspect_home = inspect_installed_home',
        'os_installed_select_v2(expected, d->inventory, v->base.inspect, v->inspect_home,',
        'system_read_only(d, &selected->root)', 'system_read_only(d, &selected->home)',
        'os_installed_confirm_v2(record, selected, d->inventory, v->base.inspect,', 'v->inspect_home, v->check)',
        'os_installed_publish_v2(record, selected, probe_storage->inventory,',
        'mounted_ext4->base.inspect, mounted_ext4->inspect_home,')
for action, content in [('select', selection), ('confirm', selection), ('publish', view)]:
    ordered(content, f'fn os_installed_{action}_v1(', 'Probes::v1(inspect)',
            f'fn os_installed_{action}_v2(', 'Probes::v2(inspect, home)')
ordered(selection, 'unsafe fn confirm(', 'Deployment::decode(record)',
        '!matches_selection(&before, inspect, &item, selected)', 'check(text.as_ptr()',
        '!matches_selection(&before, inspect, &item, selected)',
        '!unsafe { inventory(&mut after) }', '!before.same(&after)')
ordered(view, 'unsafe fn publish(', 'Deployment::decode(&record)', 'let view = Mounted',
        'inventory, observe, inspect, read_only, visit', 'view.stable()', 'PREPARE',
        'CONFIRM', 'view.stable()', 'state.mounted = Some(view)')
ordered(mount, 'fn anchors(', 'begin(source, Some(uuid))?', '(root.uid, root.gid, root.mode) != (0, 0, 0o755)',
        'if role == HOME', '&mut ids, None, None, true)?;', 'return Ok((sb, root));',
        'if name == b"home" && role == ROOT_B && ids[2] != 0', 'fn os_ext4_probe_installed_home_v1',
        'out.write_bytes(0, 1)', 'anchors(&mut source, *uuid, HOME)?', 'recheck(&mut source, &sb)?',
        'out.write(report)', 'if req.action == PREPARE', 'anchors(&mut source, uuid, req.role)?',
        'RECHECK =>', 'anchors(&mut source, uuid, req.role)?')
ordered(probe, 'fn lookup(', 'ids, name, None, false)', 'fn inspect(', 'walk_file(volume',
        'lookup(volume, &sb, &gd, &route, &root, None)', 'fn walk_file(', 'lookup(volume, sb, gd, route, &dir, Some(name))?')
assert '[挂载阶段的卷根检查](../src/kernel/ext4_mount.rs)' in Path('docs/installed-system.md').read_text()
print('source: unchanged ordinary inspector and public v1 prefix; deployed provider, selection, confirmation and recheck order OK')


# The read-only one-disk budget is a necessary bound, NOT a filesystem.
import re
package = Path('src/resources/system_package.rs').read_text()
layout = Path('src/resources/system_manifest.rs').read_text()
transport = (kernel/'installed_io.rs').read_text()
assert 'let limit = if role == 2 { 1024 } else { 65536 };' in package
assert 'if !(1..=8192).contains(&size)' in package
assert 'const CAP: usize = 512;' in transport and 'pub const IMAGE_LIMIT: usize = 65536;' in transport
assert 'const HEADER: usize = 144;' in layout and 'const ROW: usize = 96;' in layout
assert 'pub const SIZE: usize = HEADER + ROW * LAYOUT.len();' in layout
assert 'let table_end = 4 + inodes / 16;' in probe and 'u16le(sb, 0x58)? != 256' in probe
assert 'u32le(sb, 0x20)? != 32768' in probe and 'size.div_ceil(4096)' in probe
rows = extract(layout, 'pub const LAYOUT:', '];')
assert rows.count('dir("') == 8
assert re.findall(r'file\(.+?, .+?, "([a-z]+)"\)', rows) == \
    ['shell','defaults','device','init','login','mount','license','tty']
for cmd in (False, True):
    limits = [65536]*8 + [144+96*16] + ([8192] if cmd else [])
    limits[1] = 1024
    blocks = sum((n+4095)//4096 for n in limits)
    estimate = 4+4096//16+10+blocks
    assert (len(limits),sum(limits),blocks,estimate) == ((10,469648,116,386) if cmd else (9,461456,114,384))
    print(f'source-bound hypothetical ROOT: command={int(cmd)} body={sum(limits)}, data blocks={blocks}, '
          f'base allocated={estimate}/512 assuming one group, 4096 inodes, 10 dirs and no extras')

# Same production parser and selector functions, but only IDs and a bare
# directory in memory. Do not call FFI boot wrappers or construct Deployment.
roles = (here/'roles.rs').read_text()
locator = extract(selection, 'type Guid =', '/// # Safety') + \
          extract(selection, 'unsafe fn select(', 'type SystemCheck =') + \
          extract(selection, 'fn matches_selection(', '/// # Safety')
roles = roles.replace('/*LOCATOR*/', locator).replace('/*RECHECK*/', extract(view,'fn recheck(', 'fn request('))
directory = (here/'directory.rs').read_text()
for name in ['entries', 'accepts']:
    directory = directory.replace('    fn '+name+'(', '    pub(super) fn '+name+'(')
with TemporaryDirectory() as wd:
    work = Path(wd)
    (work/'vfs_read_abi.rs').write_bytes((kernel/'vfs_read_abi.rs').read_bytes())
    (work/'test.rs').write_text(probe + '\n' + directory + '\n' + roles)
    for opt in [0,2]:
        check_call(['rustc','--edition=2021','--test','-Dwarnings',f'-Copt-level={opt}',
                    work/'test.rs','-o',work/'test'])
        check_call([work/'test','--test-threads=1'])
        print(f'O{opt}: 84 bare parser checks; 94 isolated selector scenarios; no device')

# C callback prototypes. No link, no call. Both original interfaces and v2,
# then a deliberately wrong callback type in each direction per v2 symbol.
old = {'select':'0,0,root,0', 'confirm':'0,0,0,root,0', 'publish':'0,0,0,root,0,0'}
for cc in ['clang','gcc']:
    rejects = 0
    for action, args in old.items():
        for version, pair in [(1,'root'),(2,'root,home'),(2,'root,root'),(2,'home,home')]:
            case = args.replace('root',pair)
            text = '#include <os/installed_selection.h>\nvoid check(os_installed_inspect_root_v1 root, os_installed_inspect_home_v1 home) {\n' + \
                   f' (void)os_installed_{action}_v{version}({case});\n' + '}\n'
            r = run([cc,'-std=c17','-Werror','-Wall','-Iinclude','-fsyntax-only','-x','c','-'],
                    text=True,input=text,capture_output=True)
            if pair in ['root,root','home,home']:
                assert r.returncode != 0 and 'incompatible' in r.stderr, r.stderr
                rejects += 1
            else:
                assert r.returncode == 0, r.stderr
    assert rejects == 6
    print(f'{cc}: v1/v2 signatures accepted 6; intentional type mismatches rejected {rejects}')

# Optional direct COFF comparison. Both sets must be compiled at the same
# paths, flags and toolchain. Compare all bytes, not just symbols or lengths.
def compare(old_dir, obj, c_name, rs_name):
    assert (old_dir/rs_name).read_bytes() == (obj/rs_name).read_bytes()
    previous = (old_dir/c_name).read_bytes()
    actual = (obj/c_name).read_bytes()
    assert len(previous) == len(actual)
    nsec, _, symbols, nsyms = unpack_from('<HIII',actual,2)
    sections = {}
    for i in range(nsec):
        at = 20 + i * 40
        name = actual[at:at+8].rstrip(b'\0')
        size, start = unpack_from('<II',actual,at+16)
        if name == b'.text':
            assert actual[start:start+size] == previous[start:start+size]
            print(f'ordinary .text {size} bytes: {sha256(actual[start:start+size]).hexdigest()}')
        if name == b'.debug$S':
            sections[name] = (start, start+size)
    first, last = sections[b'.debug$S']
    buf = bytearray(previous)
    buf[4:8] = actual[4:8] # COFF TimeDateStamp
    old_digest, new_digest = md5(before(kernel/'module_services.c')).digest(), md5(module.encode()).digest()
    d = actual.index(new_digest, first, last)
    assert buf[d:d+16] == old_digest
    buf[d:d+16] = new_digest
    matches = 0
    at = symbols
    while at < symbols + nsyms * 18:
        aux = actual[at+17]
        if aux == 1 and actual[at:at+8] == b'.debug$S':
            matches += 1
            buf[at+26:at+30] = actual[at+26:at+30] # section's auxiliary checksum
        at += 18 * (1+aux)
    assert matches == 1 and buf == actual
    print('ordinary COFF diff limited to timestamp, CodeView source digest and .debug$S auxiliary checksum; ordinary ext4 identical')
if len(sys.argv) == 2:
    old_dir = Path(sys.argv[1])
    compare(old_dir, Path('build/obj/src/kernel'), 'module_services.c.obj', 'ext4_probe.rs.obj')
    if (old_dir/'ext4_probe.obj').exists():
        print('additional Live diagnostic COFF comparison:')
        compare(old_dir, Path('build/live'), 'module_services.obj', 'ext4_probe.obj')
print('PASS host-only tests. No deployment approval, full verification, image, mount, service, login or boot.')
