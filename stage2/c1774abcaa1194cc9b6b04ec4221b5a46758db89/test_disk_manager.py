#!/usr/bin/env python3
"""Run the ASCII disk manager through QEMU, using file-backed disks only."""
import argparse
from pathlib import Path
import sys
import tempfile
p=argparse.ArgumentParser()
p.add_argument("--build",type=Path,required=True)
p.add_argument("--tools",type=Path,required=True)
p.add_argument("--out",type=Path,required=True)
p.add_argument("--firmware",choices=["bios","uefi"],required=True)
p.add_argument("--bus",choices=["sata","virtio"],required=True)
p.add_argument("--input",choices=["ps2","serial"],required=True)
a=p.parse_args()
sys.argv=[sys.argv[0],"--build",str(a.build),"--tools",str(a.tools),"--out",str(a.out),
          "--firmware",a.firmware,"--language","en","--installed-language","en",
          "--input",a.input,"--bus",a.bus,"--size","256"]
from test_install_menu import Guest,new_disk,digest,q
PROMPT=r"TTY1 OS> "
ID="sd0" if a.bus=="sata" else "vd0"
PART=ID+"p1"

def disk(g):
    if a.input=="ps2":
        q.type_keys(g.qmp,"disk\n")
    else:
        g.send("disk\r")
    g.expect("Select a disk")
    g.keys("enter")

def cancel(g):
    if a.input=="ps2":
        q.press(g.qmp,"ctrl","c")
    else:
        g.send("\x03")
    g.expect(PROMPT)

def head(path):
    with path.open("rb") as f:
        return f.read(512)

def pick(g,label,key="enter"):
    g.keys(key)
    g.expect(r"> "+label)

def accept(g,label):
    g.expect(r"> Back")
    pick(g,r"(?:Continue: )?"+label,"down")
    g.keys("enter")

def writable_workflow(g, dst):
    disk(g)
    g.expect(r"> Create partition")
    g.shot("empty-layout")
    g.keys("enter")
    accept(g,"Create partition")
    g.expect("Partition created",180)
    g.expect(r"> "+PART)
    pick(g,"Create partition","down")
    g.keys("enter")
    accept(g,"Create partition")
    g.expect("Partition created",180)
    g.expect(r"> "+ID+r"p2 - 62 MiB")
    pick(g,PART,"up")
    with dst.open("rb") as f:
        f.seek(462)
        part2=f.read(16)
        assert part2[4]==0xda and int.from_bytes(part2[8:12],"little")==133120
    g.keys("enter")
    g.expect(r"> Format as FAT32")
    g.keys("enter")
    g.expect("All data on this partition will be lost")
    accept(g,"Format as FAT32")
    g.expect("All data on this partition will be lost")
    g.expect(r"> Back")
    g.shot("format-second-confirmation")
    # Default Enter after first affirmative ends the transaction without formatting.
    g.keys("enter")
    g.expect("All data on this partition will be lost")
    with dst.open("rb") as f:
        f.seek(2048*512)
        assert f.read(512)==bytes(512)
    accept(g,"Format as FAT32")
    g.expect("All data on this partition will be lost")
    accept(g,"Format as FAT32")
    g.expect("Partition formatted",180)
    g.expect(r"> "+PART)
    g.keys("enter")
    g.expect(r"> Mount")
    g.keys("enter")
    g.expect("Partition mounted")
    g.shot("mounted")
    cancel(g)
    g.cmd("df","FAT32")
    g.cmd("write proof.txt diskmanager")
    g.cmd("cat proof.txt",r"\ndiskmanager\n")
    g.shot("mounted-file")

with tempfile.TemporaryDirectory(prefix="meridian-diskmgr-") as tmp:
    d=Path(tmp)
    target=new_disk(d/"blank.img",256)
    non_target=new_disk(d/"other.img",256,0,b"do-not-change")
    other_hash=digest(non_target)
    live=a.build.resolve()/"MeridianOS-x86_64.iso"
    live_hash=digest(live)
    with Guest(d,"manage-1",[(target,False),(non_target,False)]) as g:
        writable_workflow(g,target)
    mbr=head(target)
    assert mbr[510:]==b"\x55\xaa" and mbr[450]==0x0c and int.from_bytes(mbr[454:458],"little")==2048
    with Guest(d,"manage-2",[(target,False),(non_target,False)]) as g:
        disk(g)
        g.expect(r"> "+PART)
        g.keys("enter")
        g.expect(r"> Mount")
        g.keys("enter")
        g.expect("Partition mounted")
        cancel(g)
        g.cmd("cat proof.txt",r"\ndiskmanager\n")
        g.shot("cold-remount")
        disk(g)
        g.expect(r"> "+PART)
        g.keys("enter")
        g.expect(r"> Unmount")
        g.keys("enter")
        g.expect("Partition unmounted")
        g.expect(r"> "+PART)
        g.keys("enter")
        g.expect(r"> Mount")
        pick(g,"Format as FAT32","down")
        pick(g,"Delete partition","down")
        g.keys("enter")
        for _ in range(2):
            g.expect("All data on this partition will be lost")
            accept(g,"Delete partition")
        g.expect("Partition deleted")
        g.shot("deleted")
        cancel(g)
        g.cmd("df","RAMFS")
    assert head(target)[446:462]==bytes(16) and head(target)[462:478]==mbr[462:478]
    assert digest(non_target)==other_hash and digest(live)==live_hash
    print(f"PASS {a.firmware} {a.input} {a.bus}: create, cancel format, format, mount, persist, unmount, delete; unselected disk and ISO unchanged",flush=True)
