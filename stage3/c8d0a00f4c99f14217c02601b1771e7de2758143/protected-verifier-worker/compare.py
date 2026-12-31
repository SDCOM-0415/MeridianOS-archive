"""Check OFF roundtrip against an independent baseline of the same unsealed target."""
from pathlib import Path
from hashlib import sha256
from struct import unpack_from
import sys
base,off,on=map(Path,sys.argv[1:])
def h(b):return sha256(b).hexdigest()
def section(data,head):
    name=data[head:head+8].rstrip(b'\0')
    vs,rva,size,raw,reloc,_line,nreloc,_nl,flags=unpack_from('<IIIIIIHHI',data,head+8)
    return name,vs,rva,size,raw,reloc,nreloc,flags
def pe(d):
    b=(d/'kernel.base').read_bytes()
    pivot=unpack_from('<I',b,60)[0]
    assert b[pivot:pivot+4]==b'PE\0\0'
    n=unpack_from('<H',b,pivot+6)[0]
    size=unpack_from('<H',b,pivot+20)[0]
    opt=pivot+24
    assert unpack_from('<H',b,opt)[0]==0x20b
    dbg,nd=unpack_from('<II',b,opt+112+6*8)
    sections=[section(b,opt+size+40*i) for i in range(n)]
    debug=next(raw+dbg-rva for name,vs,rva,sz,raw,*_ in sections if rva<=dbg<rva+vs)
    assert nd and nd%28==0
    guid=[]
    for k in range(debug,debug+nd,28):
        kind,count,_addr,raw=unpack_from('<IIII',b,k+12)
        if kind==2:
            assert b[raw:raw+4]==b'RSDS' and count>=24
            guid+=list(range(raw+4,raw+20))
    assert len(guid)==16
    return b,sections,set(guid)
x,s,g=pe(base);y,t,f=pe(off)
assert len(x)==len(y) and s==t and g==f
diff={i for i,(a,b) in enumerate(zip(x,y)) if a!=b}
print(f'PE baseline={h(x)} OFF={h(y)} raw_delta={len(diff)} outside_codeview_guid={len(diff-g)}')
assert diff<=g,sorted(diff-g)[:16]
for name,vs,rva,size,raw,*_ in s:
    delta={i for i in diff if raw<=i<raw+size}
    print(f'{name.decode()} raw_bytes={size} changed={len(delta)} sha256={h(y[raw:raw+size])}')
def coff(d,obj):
    data=(d/'boot'/obj).read_bytes()
    machine,n,_ts,_sym,_num,opt,_flags=unpack_from('<HHIIIHH',data)
    assert machine==0x8664 and opt==0
    parts=[]
    for i in range(n):
        name,vs,rva,size,raw,rel,rc,fl=section(data,20+i*40)
        if name.startswith(b'.debug'):continue
        parts.append((name,vs,rva,size,fl,data[raw:raw+size] if raw else b'',data[rel:rel+rc*10]))
    return data,parts
for obj in ('scheduler.obj','main.obj','process.obj'):
    a,sa=coff(base,obj);b,sb=coff(off,obj)
    print(f'{obj} full_equal={int(a==b)} non_debug_sections={len(sa)} contents_relocations_equal={int(sa==sb)}')
    assert sa==sb
symbols=('os_scheduler_verifier_start_v1','os_scheduler_verifier_current_v1',
         'os_scheduler_verifier_collect_v1','os_installed_verifier_entry_v1',
         'os_installed_verifier_poll_v1','os_installed_verifier_record_v1',
         'verifier_v17reserve','verifier_v16submit','verifier_v14take')
for path,enabled in ((base/'kernel.map',False),(off/'kernel.map',False),(on,True)):
    text=path.read_text()
    assert all((sym in text)==enabled for sym in symbols)
print(f'map symbols checked={len(symbols)} baseline=absent OFF=absent ON=present')
