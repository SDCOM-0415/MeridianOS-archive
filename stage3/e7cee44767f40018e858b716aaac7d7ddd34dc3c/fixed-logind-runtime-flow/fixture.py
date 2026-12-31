"""Ephemeral host-only record preflight; no real account or secret."""
import hashlib, os, struct, subprocess, sys
layout=int(sys.argv[1])
ids=bytes([12])*16+bytes([13])*16+(bytes([14])*16+bytes([15])*16 if layout==2 else bytes(32))
name=b'specimen'.ljust(24,b'\0')
mfac=struct.pack('<4sBBBBQIIQ',b'MFAC',1,layout,1,0,73,1000,1000,0o700)+ids+name
mlpv=struct.pack('<4sBBBBIBB2xQQQII',b'MLPV',1,1,1,layout,600000,16,32,73,24,39,1000,1000)
mlpv+=name+ids+os.urandom(16)
secret=b' '+bytes(33+x%93 for x in os.urandom(30))+b' '
mlpv+=hashlib.pbkdf2_hmac('sha256',secret,mlpv,600000,32)
rows=mfac+mlpv
assert len(rows)==304
loan=struct.pack('<QQQQ',1,2,3,0 if layout==1 else 4)+ids+rows
item=hashlib.sha256(rows).digest()+loan+secret
for scenario in sys.argv[3:]:
    proc=subprocess.run([sys.argv[2],scenario],input=item,timeout=20)
    if proc.returncode:
        sys.exit(f'host FAIL layout={layout} case={scenario} rc={proc.returncode}')
print(f'layout={layout} service driver {len(sys.argv)-3} independent processes PASS')
