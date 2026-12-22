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
p.add_argument("--case", choices=["blank","tail","gpt","baseline-tail","protected","read-error"], required=True)

p.add_argument("--bus", choices=["sata", "virtio"], default="sata")
p.add_argument("--profile", choices=["generic","vmware-model"], default="generic")
opt = p.parse_args()
assert opt.case != "read-error" or opt.bus == "sata"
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
        self.trace=(out/(name+"-qmp.log")).open("w")
        accel, why=q.choose_accelerator()
        self.accel=accel
        cmd=[os.environ.get("QEMU","qemu-system-x86_64"),"-machine",f"q35,accel={accel}",
             "-m","256M","-smp","1","-nic","none","-monitor","none","-boot","strict=on",
             "-qmp","stdio","-S","-display","none",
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
            backing = path
            if opt.case == "read-error" and path.name == "target":
                conf = work / "blkdebug.conf"
                conf.write_text('[inject-error]\nevent = "read_aio"\nerrno = "5"\nsector = "34"\n')
                backing = f"blkdebug:{conf}:{path}"
            drive=f"if=none,id=d{i},format=raw,file={backing}" + (",readonly=on" if readonly else "")
            dev=f"virtio-blk-pci,drive=d{i},disable-modern=off,disable-legacy=off,vectors=0,addr=0x{6+i:x}"
            if opt.bus == "sata":
                model = "VMware Virtual SATA Hard Drive" if opt.profile == "vmware-model" and path.name == "target" else "Meridian Test SATA"
                dev=f"ide-hd,bus=ide.{i},drive=d{i},model={model}"
            cmd+=["-drive",drive,"-device",dev+("" if live else ",bootindex=1")]
        (out/(name+"-launch.log")).write_text(why+"\n"+shlex.join(cmd)+"\n")
        self.proc=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err)
        self.qmp=q.QMP(self.proc,self.trace)
    def __enter__(self):
        try:
            assert self.qmp.read().get("QMP")
            q.qmp_command(self.qmp,"qmp_capabilities")
            assert q.qmp_command(self.qmp, "query-kvm")["enabled"] == (self.accel == "kvm")
            q.qmp_command(self.qmp,"cont")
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
        self.trace.close()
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



def record_at(path, lba, n=512):
    with path.open("rb") as f:
        f.seek(lba*512)
        return f.read(n)

def make_foreign_gpt(path):
    import uuid
    last=path.stat().st_size//512-1
    table=bytearray(16384)
    table[:16]=uuid.UUID("ebd0a0a2-b9e5-4433-87c0-68b6b72699c7").bytes_le
    table[16:32]=uuid.UUID("77698f21-004c-4823-917a-0155d89d30e7").bytes_le
    struct.pack_into("<QQ",table,32,2048,10000)
    table[56:62]="OLD".encode("utf-16le")
    def hdr(cur,backup,ent):
        b=bytearray(512)
        b[:8]=b"EFI PART"
        struct.pack_into("<IIIIQQQQ",b,8,0x10000,92,0,0,cur,backup,34,last-33)
        b[56:72]=uuid.UUID("69b4c85a-2d95-46ad-8cfa-c43202ecfd6a").bytes_le
        struct.pack_into("<QIII",b,72,ent,128,128,zlib.crc32(table))
        struct.pack_into("<I",b,16,zlib.crc32(b[:92]))
        return b
    mbr=bytearray(512)
    mbr[450]=0xee
    struct.pack_into("<II",mbr,454,1,last)
    mbr[510:]=b"\x55\xaa"
    with path.open("r+b") as f:
        for lba,data in [(0,mbr),(1,hdr(1,last,2)),(2,table),(last-32,table),(last,hdr(last,1,last-32))]:
            f.seek(lba*512);f.write(data)
        f.seek(4096*512);f.write(b"foreign-data")

def init_foreign(path):
    if opt.case in ("tail","baseline-tail"):
        with path.open("r+b") as f:
            f.seek(-512,2);f.write(b"nonzero-at-last-sector")
    elif opt.case=="gpt": make_foreign_gpt(path)

def main():
    with tempfile.TemporaryDirectory(prefix="meridian-overwrite-") as temp:
        work=Path(temp)
        media=opt.build.resolve()/"MeridianOS-x86_64.iso"
        media_hash=digest(media)
        target=new_disk(work/"target",opt.size)
        if opt.case=="protected":
            with target.open("r+b") as f, (opt.build.resolve()/"MeridianOS-x86_64-usb.img").open("rb") as src:
                shutil.copyfileobj(src,f)
        else: init_foreign(target)
        original=digest(target)
        # Deliberately put a distinct non-selected, equally writable SATA disk at port zero.
        decoy=new_disk(work/"other",128)
        other=digest(decoy)
        baseline=opt.case=="baseline-tail"
        back, english, first_confirm, final_confirm, success, changed = {
            "en":("Back","English","Confirm data loss on","Repartition and install on","Installation complete","Language: en"),
            "zh-CN":("返回","简体中文","确认清空","重新分区并安装到","安装完成","已切换至"),
            "zh-TW":("返回","繁體中文","確認清空","重新分割並安裝到","安裝完成","已切換至"),
        }[opt.language]
        steps=4 if baseline else 5
        def step(g,i): g.expect(rf"Meridian OS \| install \[{i}/{steps}\]")
        with Guest(work,"live",[(decoy,False),(target,False)]) as g:
            if opt.language!="en": g.cmd("lang "+opt.language,changed)
            if opt.input=="ps2": q.type_keys(g.qmp,"install\n")
            else: g.send("install\r")
            step(g,1)
            g.expect(r"> 1\) sd0")
            if opt.case=="read-error":
                g.expect(r"2\) sd1")
                g.expect(r"I/O unavailable")
                g.keys("down"); g.expect(r"> Cancel")
                g.shot("io-unavailable")
                g.keys("enter");g.expect("TTY1 OS> ")
                print("PASS: ATA IDENTIFY succeeded but injected EIO made the disk unselectable", flush=True)
            if opt.case in ("protected", "read-error"):
                if opt.case == "protected":
                    g.expect(r"2\) sd1")
                    g.keys("down")
                    g.expect(r"> Cancel")
                    g.shot("protected-not-selectable")
                    g.keys("enter");g.expect("TTY1 OS> ")
                assert digest(target)==original and digest(decoy)==other and digest(media)==media_hash
                print("PASS: unselectable disk, decoy and ISO were not modified.",flush=True)
                return
            g.keys("down");g.expect(r"> 2\) sd1")
            g.shot("target")
            g.keys("enter");step(g,2)
            if opt.firmware=="uefi":
                g.keys("down");g.expect("> UEFI")
            g.keys("enter");step(g,3);g.expect("> "+english)
            g.keys("enter");step(g,4);g.expect("> "+back)
            g.shot("first-default-back")
            if baseline:
                g.keys("down");g.expect("> Erase and install on sd1")
                g.keys("enter")
                g.expect("Install progress: 0%")
                g.expect("Installation stopped",180)
                g.shot("old-stopped")
                assert digest(target)==original
                print("BASELINE REPRO: candidate with last-sector bytes had progress 0%, stopped, untouched.")
                return
            # Accepting the default never begins writing.
            g.keys("enter");step(g,3)
            assert digest(target)==original
            g.keys("enter");step(g,4)
            g.keys("down");g.expect("> "+first_confirm+" sd1")
            g.keys("enter");step(g,5);g.expect("> "+back)
            g.shot("second-default-back")
            g.keys("enter");step(g,4)
            assert digest(target)==original
            g.keys("down");g.expect("> "+first_confirm+" sd1")
            g.keys("enter");step(g,5);g.expect("> "+back)
            g.keys("down");g.expect("> "+final_confirm+" sd1")
            g.keys("enter")
            g.expect(success,180)
            g.expect("TTY1 OS> ")
            g.shot("completed")
        assert digest(decoy)==other and digest(media)==media_hash
        assert digest(target)!=original
        verify(target,opt.firmware=="uefi")
        if opt.case=="gpt" and opt.firmware=="bios":
            assert record_at(target,target.stat().st_size//512-1)[:8]!=b"EFI PART"
            assert record_at(target,1)[:8]!=b"EFI PART"
        with Guest(work,"cold",[(target,False)],live=False) as g:
            g.cmd("env",rf"\nLANG={opt.language}\n")
            g.cmd("df",r"FAT32")
            g.shot("cold")
            g.cmd("write ahci.txt sata-round-trip")
            g.cmd("cat ahci.txt",r"\nsata-round-trip\n")
        # Second disk-only power-on: confirm an actual file and selected locale survived.
        with Guest(work,"persistent",[(target,False)],live=False) as g:
            g.cmd("env",rf"\nLANG={opt.language}\n")
            g.cmd("cat ahci.txt",r"\nsata-round-trip\n")
            g.shot("persisted")
        print(f"PASS {opt.firmware} {opt.case}: two confirmations, other disk unchanged and cold boot.",flush=True)

if __name__=="__main__":
    main()


