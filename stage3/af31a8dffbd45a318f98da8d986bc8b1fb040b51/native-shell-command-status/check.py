from pathlib import Path
import struct,stat,hashlib,pathlib,re
def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def inspect(f):
    b=f.read_bytes()
    fmt='<16sHHIQQQIHHHHHH'
    ident,t,isa,v,ep,ph,sh,flags,hsize,psize,nseg,ssize,nsec,sstr=struct.unpack_from(fmt,b)
    assert f.stat().st_mode&0o777==0o444
    assert ident.startswith(b'\x7fELF\x02\x01\x01') and (t,isa,v,ph,sh,hsize,psize,nseg,nsec)==(2,62,1,64,0,64,56,3,0)
    assert len(b)==20480
    seg=[struct.unpack_from('<II6Q',b,ph+i*psize) for i in range(nseg)]
    assert [s[0] for s in seg]==[1,1,1] and [s[1] for s in seg]==[4,5,6]
    assert [s[2] for s in seg]==[0,4096,20480]
    assert all(s[3]-s[2]==0x8000000000 and s[7]==4096 for s in seg)
    assert seg[1][3]<=ep<seg[1][3]+seg[1][5] and seg[1][5]<=16384
    assert seg[0][5]==seg[0][6]<=4096 and seg[1][5]==seg[1][6]
    assert seg[2][5]==0 and 0<seg[2][6]<=5*4096
    return seg[0][5],seg[1][5],seg[2][6]
files=sorted(Path('build').glob('native-mrdsh*/mrdsh'));assert len(files)==16
largest=0
for f in files:
    base=inspect(Path('../baseline')/f)
    after=inspect(f)
    assert after[2]==base[2] and base[0]==after[0]
    if f.parent.name=='native-mrdsh':
        assert base[1]==12477 and after[1]==12484
    else:
        assert after[1]<base[1]
    largest=max(largest,after[1])
    print(f.parent.name,base,after,sha(f))
for f in ['build/sdk-lines/out/lines-tail.o','build/sdk-lines/out/arguments.o']:
    assert (Path('../baseline')/f).read_bytes()==Path(f).read_bytes()
    print('unchanged',f,sha(Path(f)))
for f in [Path('src/user/shell/README.md'),Path('docs/native-process.md')]:
    texts=f.read_text()
    for link in re.findall(r'\]\(([^)]*)\)',texts):
        if not link.startswith(('http','mailto:','#')):
            name=link.split('#')[0]
            assert (f.parent/name).exists(),(f,name)
    assert texts.count('```')%2==0
print('PASS 16 unexecuted static ELF files, max RX',largest,'same R + RW; 2 SDK byte comparisons; Markdown links')
