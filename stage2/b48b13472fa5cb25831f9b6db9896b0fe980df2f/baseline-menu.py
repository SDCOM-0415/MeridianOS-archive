"""Reproduce the old numbered picker under SeaBIOS without writing the disk."""
from pathlib import Path
import argparse
import tempfile
from types import SimpleNamespace
p=argparse.ArgumentParser()
p.add_argument("--build",type=Path,required=True)
p.add_argument("--tools",type=Path,required=True)
p.add_argument("--out",type=Path,required=True)
a=p.parse_args()
import sys
sys.argv=[sys.argv[0],"--build",str(a.build),"--tools",str(a.tools),"--out",str(a.out),"--firmware","bios","--language","en","--installed-language","en","--input","serial"]
from test_install_menu import Guest, new_disk, digest
with tempfile.TemporaryDirectory() as tmp:
    d=Path(tmp)
    target=new_disk(d/"empty.img",128)
    orig=digest(target)
    with Guest(d,"old",[(target,False)]) as g:
        g.cmd("install","Select a disk number")
        g.shot("requires-number")
        g.keys("down")
        g.keys("enter")
        g.expect("Installation cancelled")
    assert digest(target)==orig
print("OLD BEHAVIOR: Down and Enter cannot select the visible disk. Target unchanged.")
