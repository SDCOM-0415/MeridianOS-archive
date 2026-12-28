"""Run in a clean candidate tree built by build.sh. No installed inputs."""
from hashlib import sha256
from pathlib import Path
import struct
import sys

base = Path(sys.argv[1])
for prefix in ('sdk-dist', 'sdk-sysroot/usr'):
    root = Path('build') / prefix
    for src, dst in [('sdk/include/meridian/native.h', 'include/meridian/native.h'),
                     ('sdk/rust/native_v1.rs', 'share/meridian/rust/native_v1.rs'),
                     ('sdk/BUILDING.md', 'share/meridian/BUILDING.md')]:
        assert Path(src).read_bytes() == (root / dst).read_bytes()
    for a in (root / 'lib').glob('*.a'):
        assert a.read_bytes() == (base / a).read_bytes()
inputs = [*Path('build').glob('native-mrdsh*/mrdsh'),
          *Path('build').glob('native-mrdargs*/mrdargs'),
          *(Path(f'build/native-{n}/{n}') for n in ['init','deviced','mountd','logind'])]
assert len(set(inputs)) == len(inputs) == 22
unchanged = changed = 0
for p in sorted(inputs):
    raw = p.read_bytes()
    prior = (base / p).read_bytes()
    assert (p.stat().st_mode & 0o777) == 0o444
    if '-ipc' not in str(p):
        assert raw == prior
        unchanged += 1
        continue
    changed += 1
    assert raw != prior
    assert raw[:7] == b'\x7fELF\x02\x01\x01'
    assert struct.unpack_from('<HH',raw,16) == (2,62)
    assert struct.unpack_from('<QQ',raw,32) == (64,0)
    count = 3 if p.name == 'mrdsh' else 2
    assert struct.unpack_from('<HHHHHH',raw,52) == (64,56,count,0,0,0)
    loads = [struct.unpack_from('<IIQQQQQQ',raw,64+56*n) for n in range(count)]
    assert [row[1] for row in loads] == [4,5,6][:count]
    assert all(row[0] == 1 and row[7] == 4096 for row in loads)
    assert loads[0][5] <= 4096 and loads[1][2] == 4096
    assert loads[1][5] <= (16384 if count == 3 else 4096)
    if count == 3:
        assert len(raw) == 20480 and loads[2][5] == 0 and loads[2][6] <= 20480
    else:
        assert len(raw) <= 8192
    print(f'{p} bytes={len(raw)} R={loads[0][5]} RX={loads[1][5]} SHA256={sha256(raw).hexdigest()}')
assert unchanged == 17 and changed == 5
objs = list(Path('build').glob('abi-*.o'))
assert len(objs)==6
for obj in objs:
    assert obj.read_bytes()==(base/obj).read_bytes()
assert '## 普通前台子进程的单向收件箱' in Path('docs/installed-system.md').read_text()
assert '### 按值 IPC 的请求和长度' in Path('docs/native-process.md').read_text()
print('PASS clean: 17 unchanged ELF, 5 explicit IPC ELF, 6 identical ABI objects; SDK sources/docs, archives and doc anchor')
