#!/usr/bin/env python3
"""Archive-only: QEMU installer keyboard/COM1 menu transaction test."""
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
p.add_argument("--size", type=int, default=10240)
p.add_argument("--language", choices=["en", "zh-CN", "zh-TW"], required=True)
p.add_argument("--input", choices=["ps2","serial"], required=True)
p.add_argument("--check-vt", action="store_true")
p.add_argument("--installed-language", choices=["en","zh-CN","zh-TW"], required=True)
p.add_argument("--bus", choices=["sata", "virtio"], default="sata")
opt = p.parse_args()
assert opt.size > 0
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
        self.accel=accel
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
                      "-device","ide-cd,bus=ide.5,drive=boot,bootindex=1"]
        for i,(path,readonly) in enumerate(paths):
            drive=f"if=none,id=d{i},format=raw,file={path}" + (",readonly=on" if readonly else "")
            dev=f"virtio-blk-pci,drive=d{i},disable-modern=off,disable-legacy=off,vectors=0,addr=0x{6+i:x}"
            if opt.bus == "sata":
                dev=f"ide-hd,bus=ide.{i},drive=d{i},model=Meridian Test SATA"
            cmd+=["-drive",drive,"-device",dev+("" if live else ",bootindex=1")]
        (out/(name+"-launch.log")).write_text(why+"\n"+shlex.join(cmd)+"\n")
        self.proc=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err)
        self.qmp=q.QMP(self.proc)
    def __enter__(self):
        try:
            assert self.qmp.read().get("QMP")
            q.qmp_command(self.qmp,"qmp_capabilities")
            assert q.qmp_command(self.qmp, "query-kvm")["enabled"] == (self.accel == "kvm")
            h,disp=q.BOOT_PATHS[self.mode]
            self.expect(h,90)
            self.dims=tuple(map(int,self.expect(rf"{disp} (\d+)x(\d+)")))
            self.expect(r"TTY1 OS> ")
            return self
        except BaseException:
            self.__exit__(*sys.exc_info())
            raise
    def __exit__(self, exc, *_):
        if exc and exc is not SystemExit:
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
    def keys(self,*keys):
        for key in keys:
            if opt.input == "ps2":
                q.press(self.qmp, {"enter":"ret", "escape":"esc"}.get(key,key))
            else:
                self.send({"enter":"\r\n", "escape":"\x1b", "up":"\x1b[A", "down":"\x1b[B"}[key])
                # Give a standalone serial Esc time to disambiguate from CSI.
                time.sleep(.22 if key=="escape" else .09)
    def cmd(self,line,result=r"\n",timeout=15):
        if opt.input=="ps2":
            for char in line+"\n":
                if char.isupper():
                    q.press(self.qmp,"shift",char.lower()); continue
                q.press(self.qmp,{"\n":"ret","-":"minus"," ":"spc",".":"dot"}.get(char,char))
        else: self.send(line+"\r")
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
        mark = b"MERIDIAN_INSTALL_DATA_TARGET_V1" if sectors>=262144 else b"MERIDIAN_INSTALL_TARGET_V1"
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


# Core menu labels remain language-independent for disk/boot IDs.
LANG={"en":(1,"English","Language: en","Installation complete"),
      "zh-CN":(2,"简体中文","已切换至","安装完成"),
      "zh-TW":(3,"繁體中文","已切換至","安裝完成")}
PROMPT=r"TTY1 OS> "
STEP=lambda step: rf"Meridian OS \| install \[{step}/4\]"
BACK={"en":"Back","zh-CN":"返回","zh-TW":"返回"}
ERASE={"en":"Erase and install","zh-CN":"清空并安装","zh-TW":"清空並安裝"}

def selected(g,label):
    g.expect(r"> "+label)

def pick_firmware(g):
    selected(g,"Legacy BIOS")
    if opt.firmware=="uefi":
        g.keys("down")
        selected(g,"UEFI")
    g.keys("enter")
    g.expect(STEP(3))

def pick_language(g):
    values=list(LANG)
    current,chosen=values.index(opt.language),values.index(opt.installed_language)
    selected(g,re.escape(LANG[opt.language][1]))
    direction="up" if chosen<current else "down"
    for i in range(abs(current-chosen)):
        g.keys(direction)
        selected(g,re.escape(LANG[values[current+(i+1)*(-1 if direction=="up" else 1)]][1]))
    g.keys("enter")
    g.expect(STEP(4))

def disk_language(path):
    with path.open("rb") as f:
        f.seek(35*512)
        return f.read(512)

def main():
    dl=LANG[opt.installed_language][0]
    mode="legacy" if opt.firmware=="bios" else "uefi"
    with tempfile.TemporaryDirectory(prefix="meridian-menu-") as temp:
        work=Path(temp)
        media=opt.build.resolve()/("MeridianOS-x86_64.iso" if opt.media=="iso" else "MeridianOS-x86_64-usb.img")
        source_hash=digest(media)
        target=new_disk(work/"target.img",opt.size)
        decoy=new_disk(work/"decoy.img",128)
        decoy_hash=digest(decoy)
        blank_head=bytes(512*64)
        prefix="sd" if opt.bus=="sata" else "vd"
        with Guest(work,"live",[(decoy,False),(target,False)]) as g:
            g.cmd("lang "+opt.language,re.escape(LANG[opt.language][2]))
            g.cmd("env",rf"\nLANG={opt.language}\n")
            if opt.input=="ps2":
                q.type_keys(g.qmp,"install\n")
            else:
                g.send("install\r")
            g.expect(STEP(1))
            selected(g,r"1\) "+prefix+"0")
            g.keys("down")
            selected(g,r"2\) "+prefix+"1")
            g.keys("up")
            selected(g,r"1\) "+prefix+"0")
            g.keys("down")
            selected(g,r"2\) "+prefix+"1")
            g.shot("disk-choice")
            g.keys("escape"); g.expect(PROMPT)
            with target.open("rb") as f: assert f.read(len(blank_head))==blank_head
            # Canonical Shell should restore after leaving menu, including history.
            g.cmd("hostname",r"\nmeridian\n")
            g.keys("up")
            g.keys("enter")
            g.expect(r"\nmeridian\n")
            g.expect(PROMPT)
            if opt.input=="ps2":
                q.type_keys(g.qmp,"install\n")
            else:
                g.send("install\r")
            g.expect(STEP(1))
            selected(g,r"1\) "+prefix+"0")
            g.keys("down")
            selected(g,r"2\) "+prefix+"1")
            g.keys("enter")
            g.expect(STEP(2))
            g.keys("escape")
            g.expect(STEP(1))
            selected(g,r"2\) "+prefix+"1")
            g.keys("enter")
            g.expect(STEP(2))
            pick_firmware(g)
            selected(g,re.escape(LANG[opt.language][1]))
            g.shot("entry-language")
            g.keys("escape")
            g.expect(STEP(2))
            selected(g,"Legacy BIOS" if opt.firmware=="bios" else "UEFI")
            g.keys("enter")
            g.expect(STEP(3))
            pick_language(g)
            selected(g,BACK[opt.language])
            g.shot("safe-default")
            # An immediate Enter at confirmation accepts only the safe default.
            g.keys("enter")
            g.expect(STEP(3))
            with target.open("rb") as f: assert f.read(len(blank_head))==blank_head
            selected(g,re.escape(LANG[opt.installed_language][1]))
            g.keys("enter")
            g.expect(STEP(4))
            selected(g,BACK[opt.language])
            g.keys("escape")
            g.expect(STEP(3))
            selected(g,re.escape(LANG[opt.installed_language][1]))
            g.keys("enter")
            g.expect(STEP(4))
            selected(g,BACK[opt.language])
            if opt.input=="serial":
                g.send("yes")
            else:
                q.type_keys(g.qmp,"yes")
            g.keys("down")
            selected(g,ERASE[opt.language])
            g.shot("explicit-erase")
            if opt.check_vt:
                if opt.input=="ps2":
                    q.press(g.qmp,"alt","f2")
                else:
                    g.send("\x1d2")
                g.expect(r"\[VT2\][\s\S]*?TTY2 OS> ")
                if opt.input=="ps2":
                    q.press(g.qmp,"alt","f1")
                else:
                    g.send("\x1d1")
                g.expect(STEP(4))
                selected(g,BACK[opt.language])
                g.shot("safe-after-vt-switch")
                g.keys("enter")
                g.expect(STEP(3))
                with target.open("rb") as f: assert f.read(len(blank_head))==blank_head
                selected(g,re.escape(LANG[opt.installed_language][1]))
                g.keys("enter")
                g.expect(STEP(4))
                selected(g,BACK[opt.language])
                g.keys("down")
                selected(g,ERASE[opt.language])
            g.keys("enter")
            g.expect(re.escape(LANG[opt.language][3]),300)
            g.expect(PROMPT)
            g.shot("completed")
            g.cmd("env",rf"\nLANG={opt.language}\n")
        assert digest(media)==source_hash and digest(decoy)==decoy_hash
        verify(target,opt.firmware=="uefi")
        assert disk_language(target)==b"MERIDIAN_LANG_1\0"+bytes([dl,dl^255])+bytes(494)
        with Guest(work,"cold-1",[(target,False)],live=False) as g:
            g.cmd("env",rf"\nLANG={opt.installed_language}\n")
            g.cmd("df","FAT32")
            g.cmd("write persist.txt menuinstall")
            g.cmd("cat persist.txt",r"\nmenuinstall\n")
        with Guest(work,"cold-2",[(target,False)],live=False) as g:
            g.cmd("env",rf"\nLANG={opt.installed_language}\n")
            g.cmd("cat persist.txt",r"\nmenuinstall\n")
            g.shot("reboot-language-file")
        print(f"PASS {opt.firmware} {opt.input} {opt.bus} {opt.size} MiB {mode}: back/cancel safe, installed {opt.installed_language}, data and locale persist",flush=True)

if __name__=="__main__":
    main()
