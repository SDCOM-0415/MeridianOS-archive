"""Compare two sets of compiled native shells. Does not run target artifacts."""
from pathlib import Path
import hashlib, struct, sys

def check(path, manifest):
    result = {}
    for row in Path(manifest).read_text().splitlines():
        sha, name = row.split()
        elf = (Path(path) / name).read_bytes()
        assert hashlib.sha256(elf).hexdigest() == sha
        offset = struct.unpack_from('<Q', elf, 32)[0]
        rw = struct.unpack_from('<II6Q', elf, offset + 2 * 56)
        assert rw[0:2] == (1, 6) and rw[5] == 0 and rw[6] <= 5 * 4096
        result[name] = (len(elf), rw[6])
    assert len(result) == 16
    return result

base_path, base_hashes, new_path, new_hashes = sys.argv[1:]
old = check(base_path, base_hashes)
new = check(new_path, new_hashes)
assert old.keys() == new.keys()
for name in old:
    assert old[name][1] == new[name][1]
    print(name, old[name][0], '->', new[name][0], 'RW unchanged', old[name][1])
print('grew 4 KiB:', sum(new[n][0] == old[n][0]+4096 for n in old),
      'unchanged file size:', sum(new[n][0] == old[n][0] for n in old))
