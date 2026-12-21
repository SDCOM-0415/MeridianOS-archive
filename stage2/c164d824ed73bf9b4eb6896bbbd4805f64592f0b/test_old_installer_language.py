#!/usr/bin/env python3
"""Archive-only: isolated Live installer wizard with disposable QEMU files."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shlex
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zlib
from PIL import Image

p = argparse.ArgumentParser()
p.add_argument("--build", type=Path, required=True)
p.add_argument("--tools", type=Path, required=True)
p.add_argument("--out", type=Path, required=True)
p.add_argument("--firmware", choices=["bios", "uefi"], required=True)
p.add_argument("--media", choices=["iso", "usb"], default="iso")
p.add_argument("--size", choices=[64, 128], type=int, default=128)
p.add_argument("--language", choices=["en", "zh-CN", "zh-TW"], required=True)
opt = p.parse_args()
out = opt.out.resolve()
out.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(opt.tools.resolve()/"scripts"))
import qemu as q

class Guest:
    def __init__(self, work, name, paths, live=True):
        self.log = out / (name + "-com1.log")
        self.kernel = out / (name + "-com2.log")
        self.png = out / (name + "-")
        self.index = 0
        self.mode = opt.firmware
        self.work = work
        fifo = work / (name + "-fifo")
        os.mkfifo(fifo,0o600)
        self.uart=fifo.open("r+b",buffering=0)
        self.err=(out/(name+"-stderr.log")).open("wb")
        accel, why=q.choose_accelerator()
        cmd=[os.environ.get("QEMU","qemu-system-x86_64"),"-machine",f"q35,accel={accel}",
             "-m","256M","-smp","1","-nic","none","-monitor","none","-boot","strict=on",
             "-qmp","stdio","-display","none",
             "-chardev",f"file,id=com,path={self.log},input-path={fifo}","-serial","chardev:com",
             "-serial",f"file:{self.kernel}"]
        if opt.firmware=="uefi":
            code,variables=q.ovmf_files()
            nvram=shutil.copyfile(variables,work/(name+"-vars.fd"))
            cmd+=["-drive",f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                  "-drive",f"if=pflash,format=raw,unit=1,file={nvram}"]
        if live:
            if opt.media=="usb":
                image=opt.build.resolve()/"MeridianOS-x86_64-usb.img"
                cmd+=["-drive",f"if=none,id=boot,format=raw,readonly=on,file={image}",
                      "-device","qemu-xhci,id=xhci","-device","usb-storage,bus=xhci.0,drive=boot,bootindex=1"]
            else:
                image=opt.build.resolve()/"MeridianOS-x86_64.iso"
                cmd+=["-drive",f"if=none,id=boot,format=raw,media=cdrom,readonly=on,file={image}",
                      "-device","ide-cd,bus=ide.1,drive=boot,bootindex=1"]
        for i,(path,readonly) in enumerate(paths):
            drive=f"if=none,id=d{i},format=raw,file={path}" + (",readonly=on" if readonly else "")
            dev=f"virtio-blk-pci,drive=d{i},disable-modern=off,disable-legacy=off,vectors=0,addr=0x{6+i:x}"
            cmd+=["-drive",drive,"-device",dev+("" if live else ",bootindex=1")]
        (out/(name+"-launch.log")).write_text(why+"\n"+shlex.join(cmd)+"\n")
        self.proc=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err)
        self.qmp=q.QMP(self.proc)
    def __enter__(self):
        try:
            assert self.qmp.read().get("QMP")
            q.qmp_command(self.qmp,"qmp_capabilities")
            h,disp=q.BOOT_PATHS[self.mode]
            self.expect(h,90)
            self.dims=tuple(map(int,self.expect(rf"{disp} (\d+)x(\d+)")))
            self.expect(r"TTY1 OS> ")
            return self
        except BaseException:
            self.__exit__(*sys.exc_info())
            raise
    def __exit__(self, exc, *_):
        if exc:
            if self.log.exists():
                print(self.log.read_text(errors="replace")[-6000:],file=sys.stderr,flush=True)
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
    def expect(self,pattern,timeout=15):
        self.index,found=q.expect(self.log,self.proc,pattern,after=self.index,timeout=timeout)
        return found
    def send(self,text):
        for b in text.encode():
            self.uart.write(bytes([b]))
            time.sleep(.006)
    def cmd(self,line,result=r"\n",timeout=15):
        self.send(line+"\r")
        self.expect(result,timeout)
        self.expect(r"TTY1 OS> ")
    def shot(self,name):
        ppm=self.work/"scratch.ppm"
        q.qmp_command(self.qmp,"screendump",{"filename":str(ppm)})
        assert q.check_screen(ppm)==self.dims
        with Image.open(ppm) as image:
            image.save(self.png.with_name(self.png.name+name+".png"),optimize=True)
        ppm.unlink()

def digest(path):
    with path.open("rb") as data:
        return hashlib.file_digest(data,"sha256").hexdigest()

def new_disk(path, size, offset=None, content=b"preserved"):
    with path.open("xb") as data:
        data.truncate(size*1024*1024)
        if offset is not None:
            data.seek(offset)
            data.write(content)
    return path

def verify(path,uefi):
    with path.open("rb") as f:
        def read(lba,size=512):
            f.seek(lba*512)
            return f.read(size)
        sectors=path.stat().st_size//512
        mbr=read(0)
        assert mbr[510:512]==b"\x55\xaa" and mbr[440:444]==b"MRDN"
        mark = b"MERIDIAN_INSTALL_DATA_TARGET_V1" if sectors==262144 else b"MERIDIAN_INSTALL_TARGET_V1"
        assert read(34)==mark.ljust(512,b"\0")
        if uefi:
            assert mbr[450]==0xee and mbr[0]==0
            for first in (1,sectors-1):
                header=read(first)
                assert header[:8]==b"EFI PART"
                assert zlib.crc32(header[:16]+bytes(4)+header[20:92])==struct.unpack_from("<I",header,16)[0]
                table=read(struct.unpack_from("<Q",header,72)[0],16384)
                assert zlib.crc32(table)==struct.unpack_from("<I",header,88)[0]
                assert struct.unpack_from("<QQ",table,32)==(2048,129023)
        else:
            assert mbr[446]==0x80 and mbr[450]==0xc and read(1)[:8]!=b"EFI PART"
            assert (read(1)[:16] != bytes(16))


with tempfile.TemporaryDirectory(prefix="meridian-language-baseline-") as tmp:
    work=Path(tmp)
    disk=new_disk(work/"blank.img",opt.size)
    with Guest(work,"old-live",[(disk,False)]) as g:
        g.cmd("lang zh-TW","已切換至")
        g.cmd("install","輸入磁碟編號")
        g.cmd("1","選取啟動模式")
        g.cmd("2","啟動模式：UEFI")
        g.cmd("yes","輸入 ERASE vd0")
        g.cmd("ERASE vd0","安裝完成",150)
    with disk.open("rb") as f:
        f.seek(35*512)
        assert f.read(512) == bytes(512)
    with Guest(work,"old-installed",[(disk,False)],live=False) as g:
        g.cmd("env",r"\nLANG=en\n")
        g.shot("old-en-fallback")
    print("Reproduced on 07669ac: zh-TW in the Live wizard, no record on target, first cold boot unexpectedly uses en.",flush=True)
