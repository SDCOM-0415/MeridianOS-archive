from pathlib import Path
from struct import unpack_from
from hashlib import sha256
for path in sorted(Path('build').glob('native-*/*')):
    if path.name in ['init','deviced','mountd','logind','mrdsh','mrdargs']:
        b=path.read_bytes()
        assert b[:4]==b'\x7fELF'
        assert int.from_bytes(b[16:18],'little')==2
        assert len(b) <= (8192 if path.name=='mrdargs' else 65536)
        print(f'{path} {len(b)} {sha256(b).hexdigest()}')
for name in ['early.img','live-resources/MERIDIAN.RSC','installed-root/mrd-installed-programs','installed-root/kernel.base']:
    p=Path('build')/name
    b=p.read_bytes()
    print(f'{p} {len(b)} {sha256(b).hexdigest()}')
p=unpack_from('<I',b,0x3c)[0]
assert b[p:p+4]==b'PE\0\0'
n=unpack_from('<H',b,p+6)[0]
h=unpack_from('<H',b,p+20)[0]
sections=[p+24+h+40*i for i in range(n)]
s,=[x for x in sections if b[x:x+8]==b'.mrdroot']
sz,addr,raw,offset=unpack_from('<IIII',b,s+8)
flags=unpack_from('<I',b,s+36)[0]
assert sz==256 and raw==512 and flags==0x40000040 and b[offset:offset+raw]==bytes(raw)
print('unsealed PE: .mrdroot logical=256 raw=512 all zero flags=0x40000040')
