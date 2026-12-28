"""Ensure the selected template and tool each contain just the current shell digest."""
from pathlib import Path
import hashlib, struct, sys
base, updated, name = sys.argv[1:]
digests = set()
for folder in base, updated:
    for line in (Path(folder) / 'profiles.sha256').read_text().splitlines():
        digests.add(bytes.fromhex(line.split()[0]))
assert len(digests) == 32
chosen = hashlib.sha256(Path(name).read_bytes()).digest()
assert chosen in digests
pe = Path('build/installed-root/kernel.base').read_bytes()
tool = Path('build/installed-root/mrd-installed-programs').read_bytes()
assert pe[:2] == b'MZ'
p = struct.unpack_from('<I', pe, 60)[0]
assert pe[p:p+4] == b'PE\0\0'
n = struct.unpack_from('<H', pe, p+6)[0]
offset = p+24+struct.unpack_from('<H', pe, p+20)[0]
entries = [struct.unpack_from('<8sIIII', pe, offset+40*i) for i in range(n)]
(_, logical, _, raw, at), = [s for s in entries if s[0] == b'.mrdroot']
assert (logical, raw) == (256, 512) and pe[at:at+raw] == bytes(raw)
for artifact in pe, tool:
    assert {h for h in digests if h in artifact} == {chosen}
print(name, 'current shell digest 1/32 in both template and tool, empty template slot, size',
      len(pe), hashlib.sha256(pe).hexdigest())
