"""Compare closed builds or independent replicas. Never alter, seal, or approve a file."""
from hashlib import sha256
from pathlib import Path
from struct import unpack_from
import sys

def guid(pe):
    def u32(at): return unpack_from('<I',pe,at)[0]
    def u16(at): return unpack_from('<H',pe,at)[0]
    p=u32(60)
    assert pe[p:p+4]==b'PE\0\0' and u16(p+4)==0x8664
    opt=p+24
    assert u16(opt)==0x20b and u32(opt+108)>6
    rva,n=unpack_from('<II',pe,opt+112+6*8)
    assert n and n%28==0
    table=opt+u16(p+20)
    found=[]
    for i in range(u16(p+6)):
        _,start,size,raw=unpack_from('<IIII',pe,table+i*40+8)
        if rva<start or rva+n>start+size:continue
        debug=raw+rva-start
        for entry in range(debug,debug+n,28):
            if u32(entry+12)!=2:continue
            data=u32(entry+24)
            assert pe[data:data+4]==b'RSDS'
            assert pe[data+24:data+u32(entry+16)]==b'kernel.pdb\0'
            found.append(data+4)
    assert len(found)==1
    return found[0]

def coff(obj):
    machine,count,_,syms,total,optional,flags=unpack_from('<HHIIIHH',obj)
    assert machine==0x8664 and optional==0
    def area(pos,length):
        assert 0<=pos<=len(obj) and pos+length<=len(obj)
        return obj[pos:pos+length]
    kept=[]
    names=[]
    for i in range(count):
        name,vsz,va,n,raw,rel,line,r,l,attrs=unpack_from('<8sIIIIIIHHI',obj,20+i*40)
        names.append((name,attrs))
        if name in (b'.debug$S',b'.debug$T'):
            assert attrs & 0x02000000 # explicitly discardable
            continue
        assert raw or not n or attrs&0x80 # zero-filled .bss has no payload
        kept.append((name,vsz,va,n,r,l,attrs,area(raw,n if raw else 0),area(rel,10*r),area(line,6*l)))
    records=[]
    for i in range(total):
        item=area(syms+18*i,18)
        if i:
            prev=area(syms+18*(i-1),18)
            if prev[:8] in (b'.debug$S',b'.debug$T'):
                assert prev[16:]==b'\x03\x01'
                assert names[unpack_from('<h',prev,12)[0]-1][0]==prev[:8]
                # Exclude only debug section auxiliary length/checksum.
                item=item[4:8]+item[12:]
        records.append(item)
    strings=obj[syms+18*total:]
    assert len(strings)==unpack_from('<I',strings)[0]
    return (machine,count,flags,names,kept,records,strings)

def compare(src):
    left,right=(Path(base,'build',src).read_bytes() for base in sys.argv[1:])
    if src.endswith('scheduler.obj'):
        a=coff(left)
        b=coff(right)
        assert a==b
        print(f'{src} raw bytes={len(left)}/{len(right)}; nondebug sections={len(a[4])}/{a[1]} equal')
        print('All nondebug attributes, data, relocation targets, line records, symbols and strings matched')
        print('Nondebug data+relocations+lines diagnostic',sha256(b''.join(
            data+rel+lines for *_,data,rel,lines in a[4])).hexdigest())
    else:
        assert len(left)==len(right)
        offsets=[i for i,(a,b) in enumerate(zip(left,right)) if a!=b]
        label='identical'
        if src.endswith('kernel.base'):
            off=guid(left)
            assert off==guid(right) and all(off<=i<off+16 for i in offsets)
            if offsets:label='CodeView RSDS GUID'
        else:assert not offsets
        print(f'{src} {len(left)}B differing bytes={len(offsets)} ({label})')
    if left!=right:
        print('raw A',sha256(left).hexdigest())
        print('raw B',sha256(right).hexdigest())

if not __debug__ or len(sys.argv)!=3:
    sys.exit('run without -O: python3 compare.py REPOSITORY_A REPOSITORY_B')
for f in ('installed-root/kernel.base','installed-root/boot/scheduler.obj'):
    compare(f)
for n in ('init','mountd','deviced','logind','mrdsh'):
    compare('native-'+n+'/'+n)
