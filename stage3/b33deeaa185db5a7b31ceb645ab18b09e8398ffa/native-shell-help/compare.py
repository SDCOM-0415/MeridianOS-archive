"""Compare two clean builds from the candidate directory. Never run a target ELF."""
from pathlib import Path
import hashlib, stat, struct, sys

base, updated = map(Path, sys.argv[1:])
other = (base / 'other.sha256').read_bytes()
assert len(other.splitlines()) == 29
assert other == (updated / 'other.sha256').read_bytes()
assert (base / 'component.sha256').read_bytes() != (updated / 'component.sha256').read_bytes()

def hashes(folder):
    rows = (folder / 'profiles.sha256').read_text().splitlines()
    by_name = {name: digest for digest, name in (r.split() for r in rows)}
    assert len(rows) == len(by_name) == len(set(by_name.values())) == 16
    return by_name

old = hashes(base)
new = hashes(updated)
assert set(old) == set(new) and set(old.values()).isdisjoint(new.values())
for name, digest in new.items():
    path = Path(name)
    elf = path.read_bytes()
    assert stat.S_IMODE(path.stat().st_mode) == 0o444 and 0 < len(elf) <= 65536
    assert hashlib.sha256(elf).hexdigest() == digest
    assert elf[:7] == b'\x7fELF\x02\x01\x01'
    assert struct.unpack_from('<HHI', elf, 16) == (2, 62, 1)
    pc, phdr, shdr = struct.unpack_from('<QQQ', elf, 24)
    assert (phdr, shdr) == (64, 0)
    assert struct.unpack_from('<6H', elf, 52) == (64, 56, 3, 0, 0, 0)
    segs = [struct.unpack_from('<II6Q', elf, phdr + 56*i) for i in range(3)]
    for (kind, mode, offset, vaddr, paddr, nbytes, mem, align), perm in zip(segs, (4, 5, 6)):
        assert (kind, mode, paddr, align) == (1, perm, 0, 4096)
        assert 0 < mem and nbytes <= mem and offset + nbytes <= len(elf)
        assert offset % 4096 == 0 and vaddr == 0x8000000000 + offset
    text, rw = segs[1:]
    assert segs[0][2] == 0 and segs[0][6] <= text[2]
    assert text[3] <= pc < text[3] + text[5]
    assert text[2] + text[6] <= rw[2]
    assert rw[2] == len(elf) and rw[5] == 0 and rw[6] <= 5 * 4096
    assert b'help  echo  history  exit\n' in elf[:segs[0][5]]
    assert (b'mrdsh: hostname unavailable\n' in elf) == ('-hostname' in name)
    assert (b'mrdsh: uptime unavailable\n' in elf) == ('-uptime' in name)
    print(name, len(elf), 'RX', text[6], 'RW', rw[6], 'OK')
print('29 identical non-Shell artifacts, 16 different mrdsh profiles, 1 updated component: OK')
