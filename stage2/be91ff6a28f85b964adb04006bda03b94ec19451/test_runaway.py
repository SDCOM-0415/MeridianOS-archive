#!/usr/bin/env python3
"""QEMU acceptance on disposable images, both boot chains and input types."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
from PIL import Image

p = argparse.ArgumentParser()
p.add_argument("--build", type=Path, required=True)
p.add_argument("--tools", type=Path, required=True)
p.add_argument("--out", type=Path, required=True)
p.add_argument("--firmware", choices=["bios", "uefi"], required=True)
p.add_argument("--input", choices=["ps2","serial"], required=True)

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
            image=opt.build.resolve()/"MeridianOS-x86_64.iso"
            cmd+=["-drive",f"if=none,id=boot,format=raw,media=cdrom,readonly=on,file={image}",
                  "-device","ide-cd,bus=ide.5,drive=boot,bootindex=1"]
        for i,(path,readonly) in enumerate(paths):
            assert path.is_file() and path.parent == work
            drive=f"if=none,id=d{i},format=raw,file={path}" + (",readonly=on" if readonly else "")
            dev=f"ide-hd,bus=ide.{i},drive=d{i},model=Meridian Test SATA"
            cmd+=["-drive",drive,"-device",dev+("" if live or i else ",bootindex=1")]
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
                q.press(self.qmp,{"\n":"ret","-":"minus"," ":"spc",".":"dot","/":"slash"}.get(char,char))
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


PROMPT = r"TTY1 OS:/> "

def interact(g, token):
    if opt.input == "ps2":
        mapping = {"\r":"ret", "\x03":"ctrl-c", " ":"spc", "/":"slash"}
        for c in token:
            if c == "\x03":
                q.press(g.qmp,"ctrl","c")
            elif c.isupper():
                q.press(g.qmp,"shift",c.lower())
            else:
                q.press(g.qmp,mapping.get(c,c))
    else:
        g.send(token)

def expect_prompt(g):
    g.expect(PROMPT)

def start(g, media):
    interact(g, "runaway\r")
    g.expect(r"\[1/3\] .*" + media)
    g.expect("Type y then Enter")

def advance(g, stage):
    interact(g,"y\r")
    g.expect(rf"\[{stage}/3\]")
    g.expect("Type y then Enter")

def cancel(g, key):
    interact(g,key)
    g.expect("Runaway canceled")
    expect_prompt(g)

def finish(g):
    interact(g,"y\r")
    g.expect("Runaway complete")
    expect_prompt(g)
    g.shot("cleared")
    # The same root still exists and is writable.
    g.cmd("ls")
    g.cmd("write NEW.TXT usable")
    g.cmd("cat NEW.TXT",r"\nusable\n")

def prepare(g):
    g.cmd("mkdir TEST")
    g.cmd("mkdir TEST/SUB")
    g.cmd("write TEST/SUB/A.TXT disposable")
    g.cmd("write ROOT.TXT disposable")

def retained(g):
    g.cmd("cat ROOT.TXT",r"\ndisposable\n")
    g.cmd("cat TEST/SUB/A.TXT",r"\ndisposable\n")

def poweroff(g):
    g.send("shutdown\r")
    assert g.proc.wait(timeout=30)==0

def install(g):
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
    expect_prompt(g)

def hash_part(path, begin, end):
    with path.open('rb') as f:
        f.seek(begin*512)
        return hashlib.sha256(f.read((end-begin)*512)).hexdigest()

def main():
    with tempfile.TemporaryDirectory(prefix="meridian-runaway-") as tmp:
        work = Path(tmp)
        target = new_disk(work/"target",256)
        spare = new_disk(work/"spare",128,8192,b"UNSELECTED")
        spare_digest = digest(spare)
        mode = opt.input
        # Installer uses COM1, covered independently from feature input.
        opt.input = "serial"
        with Guest(work,"install",[(target,False)]) as g:
            install(g)
            poweroff(g)
        opt.input = mode

        disks = [(target,False),(spare,False)]
        before_live = digest(target)
        with Guest(work,"live",disks) as g:
            g.cmd("help runaway","three separate y")
            prepare(g)
            start(g,"RAMFS")
            cancel(g,"\r")
            start(g,"RAMFS")
            advance(g,2)
            cancel(g,"n")
            start(g,"RAMFS")
            advance(g,2)
            advance(g,3)
            cancel(g,"\x03")
            retained(g)
            start(g,"RAMFS")
            advance(g,2)
            if opt.input=="ps2":
                q.press(g.qmp,"alt","f2")
            else:
                g.send("\x1d2")
            g.expect(r"\[VT2\]")
            if opt.input=="ps2":
                q.press(g.qmp,"alt","f1")
            else:
                g.send("\x1d1")
            g.expect(r"\[VT1\]")
            expect_prompt(g)
            g.cmd("y", "Unknown command")
            retained(g)
            start(g,"RAMFS")
            advance(g,2)
            advance(g,3)
            g.shot("third-confirmation")
            finish(g)
            g.cmd("cat ROOT.TXT","not found|No such")
            g.cmd("cat TEST/SUB/A.TXT","not found|No such")
            poweroff(g)
        assert digest(target)==before_live and digest(spare)==spare_digest
        print("PASS Live: all cancellations, terminal switch, three y confirmations, both attached disks byte-identical")

        with Guest(work,"seed",disks,live=False) as g:
            prepare(g)
            poweroff(g)
        before_cancel=digest(target)
        with Guest(work,"cancel",disks,live=False) as g:
            start(g,"FAT32 DATA")
            advance(g,2)
            advance(g,3)
            cancel(g,"\r")
            retained(g)
            poweroff(g)
        assert digest(target)==before_cancel and digest(spare)==spare_digest
        data_begin,data_end,total=133120,133120+126976,target.stat().st_size//512
        before_layout=(hash_part(target,0,data_begin),hash_part(target,data_end,total))
        with Guest(work,"installed",disks,live=False) as g:
            start(g,"FAT32 DATA")
            advance(g,2)
            advance(g,3)
            g.shot("third-confirmation")
            finish(g)
            poweroff(g)
        with Guest(work,"cold",disks,live=False) as g:
            g.cmd("cat NEW.TXT",r"\nusable\n")
            g.cmd("cat ROOT.TXT","not found|No such")
            g.cmd("cat TEST/SUB/A.TXT","not found|No such")
            g.shot("after-cold-boot")
            poweroff(g)
        assert (hash_part(target,0,data_begin),hash_part(target,data_end,total))==before_layout
        assert digest(spare)==spare_digest
        print("PASS FAT32: cancel is byte-identical, confirmed deletion persisted; boot/partition/setting sectors and unselected disk unchanged")

if __name__=="__main__":
    main()

