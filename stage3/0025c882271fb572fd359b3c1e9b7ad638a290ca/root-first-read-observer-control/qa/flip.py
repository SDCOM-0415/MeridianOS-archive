"""Make exact low/dense PE test pair: a single byte of read-only QA data."""
from pathlib import Path
from struct import unpack_from
q=Path(__file__).resolve().parents[1]
mark=bytes([0x43,0x4f,0x4e,0x54,0x52,0x4f,0x4c,0x32,0xb6,0x7a,0x81,0x50,0x61,0x9f,0x20,1])
a=(q/'out/B/BOOTX64.EFI').read_bytes()
assert a.count(mark)==1 and a[:2]==b'MZ'
off=a.index(mark)+15
pe=unpack_from('<I',a,0x3c)[0]
assert a[pe:pe+4]==b'PE\0\0'
n=unpack_from('<H',a,pe+6)[0]
opt=unpack_from('<H',a,pe+20)[0]
sects=pe+24+opt
regions={}
for i in range(n):
    s=sects+40*i
    name=a[s:s+8].split(b'\0')[0]
    length,start=unpack_from('<II',a,s+16)
    flags=unpack_from('<I',a,s+36)[0]
    regions[name]=(start,length,flags)
start,length,flags=regions[b'.rdata']
assert start<=off<start+length and flags&0x40000000 and flags&0xa0000000==0
assert b'.mrdroot' not in regions
assert unpack_from('<I',a,pe+24+64)[0]==0 # unsigned EFI with no linked checksum
b=bytearray(a)
b[off]=0
assert sum(x!=y for x,y in zip(a,b))==1
for tag,data in [('dense',a),('low',b)]:
    (q/f'out/B/{tag}.efi').write_bytes(data)
print('single changed QA byte in non-writable .rdata; offset:',off)
