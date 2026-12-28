"""Run from the candidate checkout after clean builds of both trees."""
import hashlib
from pathlib import Path
import struct
import sys
base=Path(sys.argv[1])
same=changed=0
for path in sorted(Path('build').glob('native-mrd*/mrd*')):
    new=path.read_bytes()
    old=(base/path).read_bytes()
    fields=struct.unpack_from('<HHIQQQIHHHHHH',new,16)
    assert new[:7]==b'\x7fELF\x02\x01\x01'
    assert fields[0:3]==(2,62,1) and fields[4]==64 and fields[5]==0
    count=fields[9]
    assert fields[10:]==(0,0,0)
    ph=[struct.unpack_from('<IIQQQQQQ',new,64+56*i) for i in range(count)]
    assert count in (2,3) and [p[1] for p in ph]==[4,5,6][:count]
    assert all(p[0]==1 and p[7]==4096 for p in ph)
    expected_change=any(f in path.parent.name for f in ('-command','-output','-ipc')) and path.name=='mrdsh'
    assert (new!=old)==expected_change
    if expected_change:
        assert len(new)==20480 and count==3 and ph[0][5]<=4096 and ph[1][5]<=16384
        assert ph[2][5]==0 and ph[2][6]<=20480
        changed+=1
    else:
        same+=1
    print(path,'changed' if expected_change else 'same',len(new),
          ph[0][5],ph[1][5],hashlib.sha256(new).hexdigest())
assert (same,changed)==(6,12)
print('PASS 6 default-or-independent artifacts byte-identical, 12 explicit Shell variants within original ELF limits')
