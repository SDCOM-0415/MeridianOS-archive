"""Pipe-only host inputs: no disk-resident verifier/secret, no firmware."""
import hashlib,os,struct,subprocess,sys
def fixture(layout,length):
    ids=bytes([1])*16+bytes([2])*16+(bytes([3])*16+bytes([4])*16 if layout==2 else bytes(32))
    name=b'specimen'.ljust(24,b'\0')
    password=b' '+bytes(33+x%93 for x in os.urandom(length-2))+b' '
    mfac=struct.pack('<4sBBBBQIIQ',b'MFAC',1,layout,1,0,73,1000,1000,0o700)+ids+name
    mlpv=struct.pack('<4sBBBBIBB2xQQQII',b'MLPV',1,1,1,layout,600000,16,32,73,24,39,1000,1000)
    mlpv+=name+ids+os.urandom(16)
    mlpv+=hashlib.pbkdf2_hmac('sha256',password,mlpv,600000,32)
    row=mfac+mlpv
    assert len(row)==304
    loan=struct.pack('<QQQQ',11,12,13,0 if layout==1 else 14)+ids+row
    return hashlib.sha256(row).digest()+loan+password

modes=list(map(int,sys.argv[2:])) or [*range(0,7),*range(9,25),*range(30,47),*range(50,60),*range(61,69),*range(80,84),*range(100,148),*range(200,279)]
if os.environ.get('PROBE')=='1' and not sys.argv[2:]: modes=list(range(160,172))
for layout in [int(os.environ['LAYOUT'])]:
    cases={n:fixture(layout,n) for n in (15,32,256)}
    for m in modes:
        n={1:15,2:256,7:256,8:15}.get(m,32)
        p=subprocess.run([sys.argv[1],str(m),str(layout),str(n)],input=cases[n],timeout=30)
        if p.returncode:
            sys.exit(f'FAIL layout={layout} case={m} rc={p.returncode}')
    print(f'layout={layout} worker/session {len(modes)} independent process scenarios passed')
