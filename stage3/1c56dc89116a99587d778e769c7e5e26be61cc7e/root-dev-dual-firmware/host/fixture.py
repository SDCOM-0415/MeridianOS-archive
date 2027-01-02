"""Host-only fresh, disposable MFAC + MLPV; no credential is printed or retained."""
import hashlib,os,struct,subprocess,tempfile,sys
from pathlib import Path
p=lambda f,*x: struct.pack('<'+f,*x)
dig=lambda b: hashlib.sha256(b).digest()
for layout in (1,2):
    ids=b''.join(bytes([i])*16 for i in range(1,2*layout+1)).ljust(64,b'\0')
    version=b'dev'
    d029=b'MRDROOT\0'+p("HHHBBB",1,256,0x8664,1,layout,len(version))+bytes(7)+version.ljust(48,b'\0')
    d029+=b''.join(p("Q",1024)+dig(tag) for tag in (b'kernel',b'early',b'manifest'))+ids
    name=b'mrdtest'.ljust(24,b'\0')
    claim,rev,prev=101,102,103
    seed=b'MFAC'+p('BBBBQIIH',1,layout,1,0,claim,1000,1000,0o700)+bytes(6)+ids+name
    prefix=b'MLPV'+p('BBBBIBBHQQQII',1,1,1,layout,600000,16,32,0,claim,rev,prev,1000,1000)+name+ids+os.urandom(16)
    record=prefix+hashlib.pbkdf2_hmac('sha256',os.urandom(32).hex().encode(),prefix,600000,32)
    assert len(d029)==256 and len(seed)==120 and len(record)==184
    receipt=(b'MRDDEV01'+p('QQQQQ',152,153,claim,rev,prev)+b'root-read-only\0\0'+d029+
             b''.join(dig(tag) for tag in [b'mrdsh',b'deviced',b'init',b'logind',b'mountd'])+dig(seed+record))
    data=receipt+p('QQQQ',1,2,3,4 if layout==2 else 0)+ids+seed+record
    assert len(data)==912
    with tempfile.NamedTemporaryFile(dir=sys.argv[1]) as f:
        f.write(data);f.flush()
        cases=[*range(47),*range(1000,1512),*range(2000,2304)]
        for case in cases:
            out=subprocess.run([str(Path(sys.argv[1])/'exercise'),f.name,str(case)])
            if out.returncode: raise RuntimeError((layout,case,out.returncode))
        print(f'layout {layout}: {len(cases)} / {len(cases)} (47 lifecycle, 512 receipt byte, 304 record byte)')
