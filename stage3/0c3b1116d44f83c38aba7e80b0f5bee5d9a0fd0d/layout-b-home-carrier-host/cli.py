"""Production receiver CLI negative checks. No valid plans or receipts."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
if not __debug__ or os.geteuid() == 0 or len(sys.argv) != 4:
    raise RuntimeError("use three host tools and ordinary user")
files = [Path(x).resolve(strict=True) for x in sys.argv[1:]]
prefix = ["--uefi-image", "391a2b3c-2745-4162-8536-6a7b9c0def10", "84b08f67-81fe-4e53-a829-39ae487c2de3"]
a = [*prefix,"262144","129024"]
b = [*prefix,"393216","129024","260096"]
tests = []
for flags in (a, b):
    tests.append((flags,False))
    for i in range(len(flags)):
        tests.append((flags[:i]+flags[i+1:], len(flags) == 6 and i > 0))
    for arg in ("--target-layout","extra","--root-image",flags[-1]):
        tests.append((flags+[arg],True))
        tests.append(([arg]+flags,False))
    for i,alts in {
        1:[flags[1].upper(), "", " " + flags[1]],
        2:[flags[2].replace("-",""),"z"],
        3:["0"+flags[3],"18446744073709551616","391168","391201","262143","393215","393217"],
        4:["129025","129023","133120","0129024"],
        5:["260095","260097","260096 ","0260096","+260096","-260096","262111","391168","4295227392"],
    }.items():
        if i<len(flags):
            tests.extend((flags[:i]+[v]+flags[i+1:],True) for v in alts)
tests.extend([(a+["260096"],True), (b+["extra","extra"],True), ([*prefix,"262144","129024","260096"],True)])
with tempfile.TemporaryDirectory() as td:
    wd=Path(td)
    for i,tool in enumerate(files):
        count=0
        for extra,bad_geometry in tests:
            for action in ("verify-system","verify"):
                r=subprocess.run([tool,action,"COUNT","HASH",*extra],cwd=wd,stdin=subprocess.DEVNULL,capture_output=True)
                assert r.returncode==1 and not r.stdout and not list(wd.iterdir())
                expected=b"expected independent" if i==0 and action=="verify-system" and bad_geometry else b"usage:"
                assert expected in r.stderr,(i,action,extra,r.stderr)
                count+=1
        print(("strict-image","strict-off","generic")[i],"reject",count,"no output or files")
