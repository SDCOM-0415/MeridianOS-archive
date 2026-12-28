"""Compare the verified x86-64 Linux receiver, separating Rust source
line numbers from the ELF build ID. No inputs are supplied to the receiver."""
import hashlib, sys, struct, collections
from pathlib import Path
def split(d):
    assert d[:5]==b"\x7fELF\x02"
    off=struct.unpack_from("<Q",d,40)[0]
    size,n,idx=struct.unpack_from("<HHH",d,58)
    sh=[struct.unpack_from("<IIQQQQIIQQ",d,off+i*size) for i in range(n)]
    st=sh[idx][4]
    areas={}
    for name,t,flags,addr,start,span,*_ in sh:
        if t==8: continue
        ident=d[st+name:].split(b"\0",1)[0].decode()
        areas[ident]=(start,start+span)
    return areas
a,b=(Path(x).read_bytes() for x in sys.argv[1:3])
assert len(a)==len(b) and split(a)==split(b)
slots=split(a)
text=slice(*slots[".text"])
assert a[text]==b[text]
def between(name,i):
    lo,hi=slots[name]
    return lo<=i<hi
line_changes=collections.Counter()
buildid=0
for i,(x,y) in enumerate(zip(a,b)):
    if x==y: continue
    if between(".note.gnu.build-id",i):
        buildid+=1
        continue
    assert between(".data.rel.ro",i),i
    before=struct.unpack_from("<QQII",a,i-i%8-16)
    after=struct.unpack_from("<QQII",b,i-i%8-16)
    assert before[:2]==after[:2] and before[3]==after[3]
    ptr,n,old,col=before
    file=a[ptr:ptr+n]
    assert file in (b"src/resources/root_image.rs",b"src/resources/system_package.rs"),(i,file)
    assert b[ptr:ptr+n]==file
    new=after[2]
    assert old!=new and (Path("src/resources")/file.split(b"/")[-1].decode()).read_text().splitlines()[new-1]==(Path(sys.argv[3])/file.decode()).read_text().splitlines()[old-1]
    line_changes[(file.decode(),new-old)]+=1
print("identical .text",hashlib.sha256(a[text]).hexdigest(),"bytes",len(a[text]),"total",len(a),"build-id bytes",buildid,"source line bytes",dict(line_changes))
