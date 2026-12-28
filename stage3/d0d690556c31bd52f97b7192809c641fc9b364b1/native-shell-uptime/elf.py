"""Check deterministic deployment inputs and layout. Never execute ELF."""
import hashlib, pathlib, stat, struct, sys
shell, host, clock, template = sys.argv[1:]
p = pathlib.Path(shell)
assert not p.is_symlink() and p.stat().st_nlink == 1 and stat.S_IMODE(p.stat().st_mode) == 0o444
elf = p.read_bytes()
assert 0 < len(elf) <= 65536
assert elf[:7] == b'\x7fELF\x02\x01\x01'
assert struct.unpack_from('<HHI',elf,16) == (2,62,1)
entry, phoff, shoff = struct.unpack_from('<QQQ',elf,24)
assert (phoff,shoff) == (64,0)
assert struct.unpack_from('<6H',elf,52) == (64,56,3,0,0,0)
segs = [struct.unpack_from('<II6Q',elf,phoff + i*56) for i in range(3)]
for seg, flags in zip(segs, (4,5,6)):
    kind, perm, off, va, pa, files, mem, align = seg
    assert kind == 1 and perm == flags and not pa and align == 4096
    assert 0 < mem and files <= mem and off + files <= len(elf)
    assert va == 0x8000000000 + off and off % align == 0
assert segs[0][2] == 0 and segs[0][6] <= segs[1][2]
assert segs[1][3] <= entry < segs[1][3] + segs[1][5]
assert segs[1][2] + segs[1][6] <= segs[2][2]
assert segs[2][2] == len(elf) and segs[2][5] == 0 and segs[2][6] <= 5 * 4096
assert (b'mrdsh: hostname unavailable\n' in elf) == bool(int(host))
assert (b'mrdsh: uptime unavailable\n' in elf) == bool(int(clock))
pe = pathlib.Path(template).read_bytes()
assert pe[:2] == b'MZ'
poff = struct.unpack_from('<I',pe,60)[0]
assert pe[poff:poff+4] == b'PE\0\0'
sections = struct.unpack_from('<H',pe,poff+6)[0]
start = poff + 24 + struct.unpack_from('<H',pe,poff+20)[0]
slots = [struct.unpack_from('<8sIIII',pe,start+i*40) for i in range(sections)]
(_, logical, _, raw, origin), = [s for s in slots if s[0]==b'.mrdroot']
assert (logical, raw) == (256,512) and pe[origin:origin+raw]==bytes(raw)
print('checked', shell, len(elf), hashlib.sha256(elf).hexdigest(), 'template', len(pe))
# Independent shell byte baseline from the prior candidate's identical
# shell sources. All 16 hashes must differ; choose exactly one per build.
known = {}
for row in (pathlib.Path(__file__).parent/'shells.sha256').read_text().splitlines():
    digest, name = row.split()
    known[name]=bytes.fromhex(digest)
assert len(known) == len(set(known.values())) == 16
assert known[shell] == hashlib.sha256(elf).digest()
offline = pathlib.Path('build/installed-root/mrd-installed-programs').read_bytes()
for artifact in pe,offline:
    matches=[name for name,d in known.items() if d in artifact]
    assert matches == [shell], (shell,matches)
print('digest-match',shell,'template + packer 1/16')
