#!/usr/bin/env python3
from pathlib import Path
import re, subprocess, tempfile, sys, hashlib
T=Path(sys.argv[1]).resolve()
def run(cmd,**kwargs):
    return subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,input=b'',**kwargs)
def digest(p): return hashlib.sha256(p.read_bytes()).hexdigest()
cases=((),('verify-system',),('verify-system','--root-image'),('verify','--root-image'),('check-system','--root-image'),('seal','--root-image'),('manifest','--root-image'),('verify-system','--target-layout','--root-image'),('verify-system','--root-image','--target-layout'),('check',),('pack',),('manifest',))
n_reject=0
n_eq=0
n_change=0
with tempfile.TemporaryDirectory(prefix='empty-',dir=T) as empty:
    for ab in ('00','01','11','10','00b'):
        x=T/('before-'+ab)
        y=T/('candidate-'+ab)
        for name in ('kernel.base','early.img','mrd-installed-root','mrd-installed-programs'):
            changed=(x/name).read_bytes()!=(y/name).read_bytes()
            assert changed==bool(ab[1]=='1' and name=='mrd-installed-programs')
            n_change+=changed; n_eq+=not changed
            if not name.startswith('mrd-'):continue
            for args in cases:
                a,b=[run([str(path/name),*args],cwd=empty) for path in (x,y)]
                assert a.returncode==b.returncode==1 and a.stdout==b.stdout==b'' and a.stderr==b.stderr and len(a.stderr)>0
                n_reject+=1
        assert not list(Path(empty).iterdir())
        print('ab='+ab,'programs='+digest(y/'mrd-installed-programs'),'generic='+digest(y/'mrd-installed-root'))
        if ab not in ('01','11'):continue
        report=run(['llvm-readobj','--sections',str(y/'kernel.base')],check=True).stdout.decode()
        assert report.count('Name: .early (')==report.count('Name: .mrdroot (')==1
        row=report.split('Name: .early (')[1].split('  }')[0]
        def value(field): return int(re.search(re.escape(field)+r'([0-9A-Fa-fx]+)',row)[1],0)
        size,raw,offset,rva,flags=[value(k) for k in ('VirtualSize: ','RawDataSize: ','PointerToRawData: ','VirtualAddress: ','Characteristics [ (')]
        assert 0<size<=65536 and size<=raw and offset!=rva and flags==0x40000040
        assert (y/'kernel.base').read_bytes()[offset:offset+size]==(y/'early.img').read_bytes()
        print('llvm-readobj',ab,'size',size,'raw',raw,'offset',hex(offset),'rva',hex(rva),'flags',hex(flags),'exact')
for arb in ('before','candidate'):
    for n in ('kernel.base','early.img','mrd-installed-root','mrd-installed-programs'):
        assert (T/(arb+'-00')/n).read_bytes()==(T/(arb+'-00b')/n).read_bytes()
print('same=',n_eq,'changed=',n_change,'guard_pairs=',n_reject,'guard_runs=',2*n_reject,'unwanted_files=0')
