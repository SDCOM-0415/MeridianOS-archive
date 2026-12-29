# Verify every changed byte in the unsealed default and Live PE without editing either.
import sys,struct,subprocess,hashlib
from pathlib import Path
a,b=map(Path,sys.argv[1:3])
def peek(pe):
    u32=lambda n:struct.unpack_from('<I',pe,n)[0]
    u16=lambda n:struct.unpack_from('<H',pe,n)[0]
    nt=u32(60);opt=nt+24;assert pe[nt:nt+4]==b'PE\0\0' and u16(opt)==0x20b
    base=opt+u16(nt+20)
    sections=[struct.unpack_from('<8sIIII',pe,base+40*i) for i in range(u16(nt+6))]
    rva=u32(opt+112+6*8)
    idx=next(pos+rva-start for _,_,start,raw,pos in sections if start<=rva<start+raw)
    assert u32(idx+12)==2
    rs=u32(idx+24);assert pe[rs:rs+4]==b'RSDS' and pe[rs+12:rs+20]==b'LLD PDB.'
    code=next(pe[pos:pos+raw] for name,_,_,raw,pos in sections if name.rstrip(b'\0')==b'.text')
    return rs+4,hashlib.sha256(code).hexdigest()
def digest(blob):return hashlib.sha256(blob).hexdigest()
def cksum(blob):return struct.pack('<I',int(subprocess.check_output(['cksum'],input=blob).split()[0]))
def compare(label,baseline,current,allowed):
    assert len(baseline)==len(current)
    delta={i for i,(x,y) in enumerate(zip(baseline,current)) if x!=y}
    assert delta<=allowed,sorted(delta-allowed)
    print(f'{label}: bytes={len(current)}, delta_bytes={len(delta)} sha256={digest(baseline)} -> {digest(current)}')
    return delta
def both(path):return tuple((p/path).read_bytes() for p in (a,b))
regular=both('esp/EFI/BOOT/BOOTX64.EFI'); live=both('live/BOOTX64.EFI')
for label,pair in [('regular',regular),('live',live)]:
    debug,text=peek(pair[0]);assert (debug,text)==peek(pair[1])
    allowed=set(range(debug,debug+8))
    print(label,'.text SHA256',text,'codeview offset',debug)
    if label=='live':
        i,j=[pe.index(emb) for pe,emb in zip(live,regular)]
        assert i==j
        allowed.update(i+o for o in changed)
        m,n=[pe.index(cksum(emb)) for pe,emb in zip(live,regular)]
        assert m==n;allowed.update(range(m,m+4))
        print('embedded PE offset',i,'embedded PE cksum offset',m)
    changed=compare(label,*pair,allowed)
for filename in ['bios-mbr.bin','live/stage2.bin','early.img','live/mbr-b.bin','live/mbr-c.bin','live/stage-b.bin','live/stage-c.bin']:
    compare(filename,*both(filename),set())
print('PASS: no changes outside PDB IDs and embedded PE checksum')
