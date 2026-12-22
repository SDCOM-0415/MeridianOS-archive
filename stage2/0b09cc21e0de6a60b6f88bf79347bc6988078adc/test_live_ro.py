#!/usr/bin/env python3
"""Isolated Live CD writable-target regression. Uses only new temporary file images.
Prerequisites: checked scripts/qemu.py via make tools, Pillow, QEMU + BIOS/OVMF.
Pass --build /path/to/normal/build; optionally --minimal /path/to/INSTALLER=0/build.
"""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from PIL import Image

p = argparse.ArgumentParser()
p.add_argument("--build", type=Path, required=True)
p.add_argument("--minimal", type=Path)
p.add_argument("--out", type=Path, required=True)
p.add_argument("--firmware", choices=["bios","uefi"], required=True)
p.add_argument("--bus", choices=["sata","virtio"], default="sata")
opt = p.parse_args()
out = opt.out.resolve()
out.mkdir(parents=True, exist_ok=True)
tools, = (opt.build / "meridian-tools").glob("*/scripts")
sys.path.insert(0, str(tools.resolve()))
import qemu as q

PROMPT = r"TTY1 OS:/> "

def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest()

class Guest:
    def __init__(self, name, drives, media=None):
        self.log = out / f"{name}-com1.log"
        self.name = name
        self.drives = drives
        self.pos = 0
        fifo = work / (name + "-fifo")
        os.mkfifo(fifo,0o600)
        self.uart=fifo.open("r+b",buffering=0)
        self.err=(out/(name+"-stderr.log")).open("wb")
        self.trace=(out/(name+"-qmp.log")).open("w")
        self.accel, why=q.choose_accelerator()
        cmd=[os.environ.get("QEMU","qemu-system-x86_64"),"-machine",f"q35,accel={self.accel}",
             "-m","256M","-smp","1","-nic","none","-monitor","none","-boot","strict=on",
             "-qmp","stdio","-S","-display","none",
             "-chardev",f"file,id=com,path={self.log},input-path={fifo}","-serial","chardev:com",
             "-serial",f"file:{out}/{name}-com2.log"]
        if opt.firmware=="uefi":
            code,variables=q.ovmf_files()
            nvram=shutil.copyfile(variables,work/(name+"-vars.fd"))
            cmd+=["-drive",f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                  "-drive",f"if=pflash,format=raw,unit=1,file={nvram}"]
        if media:
            image=media.resolve()/"MeridianOS-x86_64.iso"
            cmd+=["-drive",f"if=none,id=boot,format=raw,media=cdrom,readonly=on,file={image}",
                  "-device","ide-cd,bus=ide.5,drive=boot,bootindex=1"]
        for i, path in enumerate(drives):
            dev=(f"ide-hd,bus=ide.{i},drive=d{i}" if opt.bus=="sata" else
                 f"virtio-blk-pci,drive=d{i},disable-modern=off,disable-legacy=off,vectors=0,addr=0x{6+i:x}")
            cmd += ["-drive",f"if=none,id=d{i},format=raw,file={path}",
                    "-device",dev+("" if media else ",bootindex=1")]
        print(f"{name}: firmware={opt.firmware} {self.accel} {why} {opt.bus} writable HDDs={len(drives)}")
        self.proc=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err)
        self.qmp=q.QMP(self.proc,self.trace)
    def __enter__(self):
        try:
            assert self.qmp.read().get("QMP")
            q.qmp_command(self.qmp,"qmp_capabilities")
            assert q.qmp_command(self.qmp, "query-kvm")["enabled"] == (self.accel == "kvm")
            q.qmp_command(self.qmp,"cont")
            h,disp=q.BOOT_PATHS[opt.firmware]
            self.expect(h,90)
            self.dims=tuple(map(int,self.expect(rf"{disp} (\d+)x(\d+)")))
            self.expect(PROMPT)
            return self
        except BaseException:
            self.__exit__(*sys.exc_info())
            raise
    def __exit__(self, exc, *_):
        if exc and exc is not SystemExit:
            if self.log.exists():
                print(self.log.read_text(errors="replace")[-2000:],file=sys.stderr,flush=True)
            try: self.shot("failed")
            except Exception: pass
        if self.proc.poll() is None:
            self.proc.terminate()
            try: self.proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=5)
        self.uart.close()
        self.err.close()
        self.trace.close()
    def expect(self,pat,timeout=20):
        self.pos, found=q.expect(self.log,self.proc,pat,after=self.pos,timeout=timeout)
        return found
    def send(self,line):
        for b in line.encode():
            self.uart.write(bytes([b]))
            time.sleep(.008)
    def cmd(self,line,pat="\n"):
        self.send(line+"\r")
        self.expect(pat)
        self.expect(PROMPT)
    def shot(self,name):
        time.sleep(.2)
        ppm=work/"frame.ppm"
        q.qmp_command(self.qmp,"screendump",{"filename":str(ppm)})
        assert q.check_screen(ppm)==self.dims
        with Image.open(ppm) as im:
            im.save(out/f"{self.name}-{name}.png",optimize=True)
        ppm.unlink()
    def assert_no_writes(self):
        devices={x["device"]:x["stats"] for x in q.qmp_command(self.qmp,"query-blockstats")}
        for i in range(len(self.drives)):
            stats=devices[f"d{i}"]
            print(self.name, f"d{i}", {k:stats[k] for k in (
                "rd_operations","wr_operations","wr_bytes","failed_wr_operations","unmap_operations")})
            assert stats["rd_operations"]>0
            assert not any(stats[k] for k in ("wr_operations","wr_bytes","failed_wr_operations","unmap_operations"))
    def shutdown(self):
        self.send("shutdown\r")
        assert self.proc.wait(timeout=30)==0

def explicit_mount(target):
    before=digest(target)
    with Guest("mount",[target],opt.build) as g:
        g.cmd("df","RAMFS /")
        g.cmd("write MEMORY.TXT volatile")
        for operation in ("Mount","Unmount"):
            g.send("disk\r")
            g.expect("Select a disk")
            g.send("\r")
            g.expect("Partitions: ")
            g.expect("FAT32")
            g.expect("FAT32")
            g.send("\x1b[B")
            g.expect("(?m)^> [sv]d0p2")
            g.send("\r")
            if operation=="Mount":
                g.expect("On a mounted volume, file changes are saved to disk.")
            g.expect("> "+operation)
            g.send("\r")
            g.expect("Partition "+operation.lower()+"ed")
            g.send("\x03")
            g.expect(PROMPT)
            if operation=="Mount":
                g.cmd("df","FAT32 DATA /")
                g.cmd("cat /WIN/STATE.TXT",r"\npreserved\n")
                g.cmd("lang en","Live session only")
                g.assert_no_writes()
                g.cmd("write EXPLICIT.TXT authorized")
                g.cmd("cat EXPLICIT.TXT",r"\nauthorized\n")
            else:
                g.cmd("df","RAMFS /")
                g.cmd("cat MEMORY.TXT",r"\nvolatile\n")
                g.shot("released")
        g.shutdown()
    assert before!=digest(target)
    print("PASS: explicit mount allowed file write and returned to RAMFS on unmount")

def exercise(target, spare, media, installer):
    disks=[target, spare]
    snapshots=[shutil.copyfile(disk, work/(disk.name+"-copy")) for disk in disks]
    with Guest("live" if installer else "minimal", disks, media) as g:
        g.assert_no_writes()
        g.cmd("env","LANG=en")
        g.cmd("df","RAMFS /")
        g.cmd("mkdir WIN")
        g.cmd("write /WIN/STATE.TXT do-not-persist")
        g.cmd("cat /WIN/STATE.TXT",r"\ndo-not-persist\n")
        g.cmd("lang zh-TW","僅本次 Live 有效")
        g.cmd("env","LANG=zh-TW")
        g.cmd("lang en","Live session only")
        g.shot("session")
        g.send("disk\r")
        g.expect("Select a disk")
        g.send("\r")
        g.expect("Partitions: ")
        g.expect("FAT32")
        g.expect("FAT32")
        g.shot("disk")
        g.send("\x03")
        g.expect(PROMPT)
        if installer:
            g.send("install\r")
            g.expect(r"install \[1/5\]")
            g.expect("Available for installation")
            g.send("\x1b")
            g.expect("Installation cancelled")
            g.expect(PROMPT)
        g.cmd("df","RAMFS /")
        g.cmd("cat /WIN/STATE.TXT",r"\ndo-not-persist\n")
        g.assert_no_writes()
        g.shutdown()
    for snapshot, disk in zip(snapshots, disks):
        print(f"{disk.name} ({disk.stat().st_size} B), before={digest(snapshot)}, after={digest(disk)}")
        subprocess.run(["cmp", str(snapshot), str(disk)],check=True)
        print("PASS: identical writable disk after Live shutdown")

with tempfile.TemporaryDirectory() as tmp:
    work=Path(tmp)
    target=work/"installed.img"
    spare=work/"spare.img"
    for d in [target,spare]:
        with d.open("xb") as f:
            f.truncate(128*1024*1024)
    print("Live ISO sha256",digest(opt.build/"MeridianOS-x86_64.iso"))
    with Guest("install",[target],opt.build) as g:
        g.send("install\r")
        g.expect(r"install \[1/5\]")
        g.send("\r")
        g.expect(r"install \[2/5\]")
        if opt.firmware=="uefi":
            g.send("\x1b[B")
            g.expect("> UEFI")
        g.send("\r")
        g.expect(r"install \[3/5\]")
        g.send("\r")
        for step in (4,5):
            g.expect(rf"install \[{step}/5\]")
            g.expect("> Back")
            g.send("\x1b[B")
            g.expect("> (?:Confirm data loss|Repartition and install)")
            g.send("\r")
        g.expect("Installation complete",180)
        g.expect(PROMPT)
        g.shutdown()
    with Guest("installed",[target]) as g:
        g.cmd("df","FAT32 DATA /")
        g.cmd("mkdir WIN")
        g.cmd("write /WIN/STATE.TXT preserved")
        g.cmd("cat /WIN/STATE.TXT",r"\npreserved\n")
        g.cmd("lang zh-CN","已保存语言")
        g.shutdown()
    exercise(target,spare,opt.build,True)
    if opt.minimal:
        print("INSTALLER=0 ISO sha256",digest(opt.minimal/"MeridianOS-x86_64.iso"))
        exercise(target,spare,opt.minimal,False)
    explicit_mount(target)
    with Guest("cold",[target]) as g:
        g.cmd("df","FAT32 DATA /")
        g.cmd("env","LANG=zh-CN")
        g.cmd("cat /WIN/STATE.TXT",r"\npreserved\n")
        g.cmd("cat EXPLICIT.TXT",r"\nauthorized\n")
        g.shot("persisted")
        g.shutdown()
    print("PASS: installed language and original file survived the Live session")
