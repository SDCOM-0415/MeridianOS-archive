from pathlib import Path
from struct import unpack_from
import sys
p=Path(sys.argv[1])
data=p.read_bytes()
sector=2048
for lba in range(16,64):
    d=data[lba*sector:(lba+1)*sector]
    assert d[1:6]==b'CD001'
    if d[0]==0 and d[7:30]==b'EL TORITO SPECIFICATION':
        break
else:
    raise ValueError("El Torito boot record missing")
clba=unpack_from('<I',d,71)[0]
cat=data[clba*sector:(clba+1)*sector]
assert len(cat)==sector and cat[:2]==b'\x01\x00'
assert cat[30:32]==b'\x55\xaa' and sum(unpack_from('<16H',cat))&0xffff==0
assert cat[64:68]==b'\x91\xef\x01\x00'
for name,offset,wanted in [('BIOS',32,4),('UEFI',96,32768)]:
    assert cat[offset:offset+2]==b'\x88\x00'
    count, start=unpack_from('<HI',cat,offset+6)
    assert count==wanted and start>0 and start*sector+count*512<=len(data)
    payload=data[start*sector:]
    if name=='BIOS':
        pvd, image, length=unpack_from('<III',payload,8)
        assert pvd==16 and image==start and length>=9*sector and length%sector==0
        assert payload[510:512]==b'\x55\xaa'
    else:
        assert payload[510:512]==b'\x55\xaa' and payload[54:62]==b'FAT16   '
    print(name, 'bootable no-emulation, count512 =',count,'image LBA =',start)
print('Catalog validation checksum, EFI final-section header, BIOS Boot Info Table and FAT16 boot sector: PASS')
