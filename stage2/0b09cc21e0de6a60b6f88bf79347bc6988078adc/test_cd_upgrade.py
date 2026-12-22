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
p.add_argument("--old-build", type=Path, required=True)
p.add_argument("--old-version", default="v0.1.8")
p.add_argument("--installed-fixture", type=Path)
p.add_argument("--new-version", default="v0.1.9")
p.add_argument("--build", type=Path, required=True)
p.add_argument("--tools", type=Path, required=True)
p.add_argument("--out", type=Path, required=True)
p.add_argument("--firmware", choices=["bios", "uefi"], required=True)
p.add_argument("--media", choices=["iso", "usb"], default="iso")
p.add_argument("--size", type=int, default=10240)
p.add_argument("--language", choices=["en", "zh-CN", "zh-TW"], required=True)
p.add_argument("--input", choices=["ps2","serial"], required=True)
p.add_argument("--fault-only", action="store_true")
p.add_argument("--fault", type=int, action="append", default=[])

p.add_argument("--bus", choices=["sata", "virtio"], default="sata")
p.add_argument("--profile", choices=["generic","vmware-model"], default="generic")
opt = p.parse_args()
assert opt.size > 0
out = opt.out.resolve()
out.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(opt.tools.resolve()/"scripts"))
import qemu as q

class Guest:
    def __init__(self, work, name, paths, live=True, fault_sector=None):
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
            if fault_sector is not None:
                conf = work / (name + "-blkdebug.conf")
                conf.write_text('[inject-error]\nevent = "write_aio"\niotype = "write"\nerrno = "5"\n' + f'sector = "{fault_sector}"\n')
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
            self.expect(r"TTY1 OS(?::/[^\r\n>]*)?> ")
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
        self.expect(r"TTY1 OS(?::/[^\r\n>]*)?> ")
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




def install_old(work, target):
    new_iso = opt.build
    opt.build = opt.old_build
    try:
        with Guest(work, "old-install", [(target,False)]) as g:
            g.send("install\r")
            g.expect(r"install \[1/5\]")
            g.keys("enter")
            g.expect(r"install \[2/5\]")
            if opt.firmware == "uefi": g.keys("down")
            g.keys("enter")
            g.expect(r"install \[3/5\]")
            g.keys("enter")
            for step in (4,5):
                g.expect(rf"install \[{step}/5\]")
                g.expect(r"> Back")
                g.keys("down","enter")
            g.expect("Installation complete",180)
            g.expect(PROMPT)
            g.shot("complete")
    finally:
        opt.build = new_iso
    verify(target, opt.firmware=="uefi")
    with Guest(work, "old-installed", [(target,False)], live=False) as g:
        g.cmd("version", re.escape(opt.old_version))
        g.cmd("mkdir WIN")
        g.cmd("write /WIN/STATE.TXT retain-across-upgrade")
        g.cmd("cat /WIN/STATE.TXT",r"\nretain-across-upgrade\n")
        g.cmd("lang zh-CN",r"已保存语言|zh-CN")
        g.cmd("env",r"\nLANG=zh-CN\n")
        g.shot("before-upgrade")
        g.send("shutdown\r")
        assert g.proc.wait(timeout=20)==0

def data_digest(path):
    with path.open("rb") as f:
        f.seek(133120*512)
        return hashlib.sha256(f.read(126976*512)).hexdigest()

PROMPT = r"TTY1 OS(?::/[^\r\n>]*)?> "

def wizard(g, finish):
    g.send("upgrade\r")
    g.expect(r"Meridian OS \| upgrade \[1/3\]")
    g.expect(r"> 1\) sd0")
    g.keys("enter")
    g.expect(r"Meridian OS \| upgrade \[2/3\]")
    g.expect(re.escape(opt.old_version) + r"\s*->\s*" + re.escape(opt.new_version))
    g.expect(r"> Back")
    g.shot("version-and-first-default-back")
    g.keys("down")
    g.expect(r"> Confirm upgrade on sd0")
    g.keys("enter")
    g.expect(r"Meridian OS \| upgrade \[3/3\]")
    g.expect(r"> Back")
    g.shot("second-default-back")
    if finish:
        g.keys("down")
        g.expect(r"> Upgrade now on sd0")
        g.keys("enter")
    else:
        g.keys("escape","escape","escape")
        g.expect(PROMPT)

def main():
    with tempfile.TemporaryDirectory(prefix="meridian-upgrade-") as tmp:
        work = Path(tmp)
        disk = work/"target"
        if opt.installed_fixture:
            shutil.copyfile(opt.installed_fixture,disk)
            verify(disk,opt.firmware=="uefi")
        else:
            new_disk(disk,256)
            install_old(work,disk)
        optical = opt.build/"MeridianOS-x86_64.iso"
        original_iso = digest(optical)
        old_disk = digest(disk)
        old_data = data_digest(disk)
        with disk.open("rb") as file:
            file.seek(35*512)
            old_lang = file.read(512)
        with Guest(work,"new-live-cancel",[(disk,False)]) as g:
            g.cmd("version", re.escape(opt.new_version))
            wizard(g,False)
        assert digest(disk)==old_disk, "cancellation wrote the disk"
        for sector in opt.fault:
            faulted = work / ("fault-" + str(sector))
            shutil.copyfile(disk,faulted)
            with Guest(work,f"fault-{sector}",[(faulted,False)],fault_sector=sector) as g:
                wizard(g,True)
                g.expect(r"Upgrade stopped:",120)
                g.expect(PROMPT)
                g.shot("safe-stop")
            assert data_digest(faulted)==old_data
            with Guest(work,f"fault-{sector}-old-cold",[(faulted,False)],live=False) as g:
                g.cmd("version", re.escape(opt.old_version))
                g.cmd("env", r"\nLANG=zh-CN\n")
                g.cmd("cat /WIN/STATE.TXT", r"\nretain-across-upgrade\n")
                g.shot("old-version-still-bootable")
                g.send("shutdown\r")
                assert g.proc.wait(timeout=20)==0
            faulted.unlink()
        if opt.fault_only:
            print(f"PASS: {opt.firmware} write-only injected failures: {opt.fault}")
            return
        with Guest(work,"new-live-upgrade",[(disk,False)]) as g:
            wizard(g,True)
            g.expect(r"Upgrade complete\.",120)
            g.expect(PROMPT)
            g.shot("upgrade-complete")
        assert digest(disk)!=old_disk, "upgrade did not install payload"
        assert digest(optical)==original_iso, "source ISO changed"
        assert data_digest(disk)==old_data, "upgrade changed DATA bytes"
        with disk.open("rb") as file:
            file.seek(35*512)
            assert file.read(512)==old_lang, "upgrade changed language sector"
        with Guest(work,"upgraded-cold",[(disk,False)],live=False) as g:
            g.cmd("version", re.escape(opt.new_version))
            g.cmd("env", r"\nLANG=zh-CN\n")
            g.cmd("cat /WIN/STATE.TXT", r"\nretain-across-upgrade\n")
            g.shot("new-version-original-language-and-data")
            g.send("shutdown\r")
            assert g.proc.wait(timeout=20)==0
        upgraded_disk = digest(disk)
        with Guest(work,"same-version-live",[(disk,False)]) as g:
            g.send("upgrade\r")
            g.expect(r"The live version is not newer\.")
            g.shot("same-version-refused")
        assert digest(disk)==upgraded_disk, "version rejection wrote the disk"
        print(f"PASS: {opt.firmware} {opt.old_version}->{opt.new_version}; cancellation, DATA SHA256 {old_data}, language bytes and cold boot verified")

if __name__=="__main__":
    main()
