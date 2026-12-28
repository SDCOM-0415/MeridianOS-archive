"""Run input rejection checks using real production binaries, no plan or receipt."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
if not __debug__ or os.geteuid()==0 or len(sys.argv)!=4:
    raise RuntimeError("use three host tools and ordinary user")
files=[Path(x).resolve(strict=True) for x in sys.argv[1:]]
flags=["--uefi-image","391a2b3c-2745-4162-8536-6a7b9c0def10","84b08f67-81fe-4e53-a829-39ae487c2de3","262144","129024"]
bad=[flags[:k]+flags[k+1:] for k in range(len(flags))]
bad += [flags+["--target-layout"],flags+["extra"],flags+["--root-image"],["--target-layout"]+flags,
        ["--root-image"]+flags,[*flags[:4],"129025"],[*flags[:4],"133120"],
        [flags[0],flags[1].upper(),*flags[2:]],[*flags[:3],"0262144",flags[4]],
        [*flags[:3],"18446744073709551616",flags[4]]]
with tempfile.TemporaryDirectory() as td:
    wd=Path(td)
    for i,tool in enumerate(files):
        count=0
        for extra in [flags,*bad]:
            for action in ("verify-system","verify"):
                r=subprocess.run([tool,action,"COUNT","HASH",*extra],cwd=wd,stdin=subprocess.DEVNULL,capture_output=True)
                assert r.returncode==1 and not r.stdout and not list(wd.iterdir())
                specific=i==0 and action=="verify-system" and extra in bad[-5:]
                expected=b"expected independent" if specific else b"usage:"
                assert expected in r.stderr,(i,action,extra,r.stderr)
                count+=1
        print(("strict-image","strict-off","generic")[i],"reject",count,"no output or files")
