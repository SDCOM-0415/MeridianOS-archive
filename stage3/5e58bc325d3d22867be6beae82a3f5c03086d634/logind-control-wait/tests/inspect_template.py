import struct,hashlib
from pathlib import Path
d=Path('build/installed-root/kernel.base').read_bytes()
pe=struct.unpack_from('<I',d,60)[0]
assert d[pe:pe+4]==b'PE\0\0' and d[:2]==b'MZ'
n=struct.unpack_from('<H',d,pe+6)[0]
off=pe+24+struct.unpack_from('<H',d,pe+20)[0]
roots=[]
for i in range(n):
    sh=off+i*40
    if d[sh:sh+8]==b'.mrdroot':
        size,_,raw,pos=struct.unpack_from('<4I',d,sh+8)
        assert size==256 and raw==512 and d[pos:pos+raw]==bytes(512)
        roots.append((size,raw))
assert len(roots)==1
print('slot=zero',roots)
for f in ['installed-root/kernel.base','installed-root/boot/process.obj','native-logind/logind','native-init/init']:
    p=Path('build')/f
    print(f,len(p.read_bytes()),hashlib.sha256(p.read_bytes()).hexdigest(),oct(p.stat().st_mode&511))
