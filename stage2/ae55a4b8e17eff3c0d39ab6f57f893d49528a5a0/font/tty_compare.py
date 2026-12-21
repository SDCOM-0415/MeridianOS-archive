#!/usr/bin/env python3
"""From Meridian OS checkout: python3 -B tty_compare.py before|after [DIR]. Needs Pillow."""
from pathlib import Path
import hashlib, os, re, sys, tempfile, subprocess, time
from PIL import Image

build = Path("build").resolve()
sys.path.insert(0, str(build / "meridian-tools" / "1e0f8af18dbf9bf11da62aa5f7c1f7ce18d38eda" / "scripts"))
import qemu as q
prefix = sys.argv[1]
out = Path(sys.argv[2] if len(sys.argv)>2 else ".").resolve()
out.mkdir(exist_ok=True)
sample = "help version lang   p g y   gyp jq   open typing happy"

def run(fw, work):
    fn = lambda suffix: out / f"{prefix}-{fw}-{suffix}"
    serial = fn("serial.log")
    serial.write_text("")
    kernel = fn("kernel.log")
    fifo = work / "uart"
    os.mkfifo(fifo, 0o600)
    accel, why = q.choose_accelerator()
    args = q.arguments(build, work, accel, fw) + [
        "-display", "none", "-chardev", f"file,id=tty,path={serial},input-path={fifo}",
        "-serial", "chardev:tty", "-serial", f"file:{kernel}", "-qmp", "stdio",
    ]
    print(prefix, fw, accel, why, flush=True)
    with fifo.open("r+b", buffering=0) as uart, fn("stderr.log").open("wb") as err, subprocess.Popen(
            args, stderr=err, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as p:
        try:
            s = q.QMP(p)
            assert "QMP" in s.read()
            q.qmp_command(s, "qmp_capabilities")
            assert q.qmp_command(s, "query-kvm")["enabled"] == (accel=="kvm")
            pos, size, _ = q.expect_boot(serial, p, fw)
            for cmd in ("clear", "lang zh-CN", "help", "version", "lang zh-TW", "help", "write demo.txt "+sample, "cat demo.txt"):
                uart.write((cmd+"\r").encode("ascii"))
                pos, _ = q.expect(serial,p,re.escape(cmd)+"\n",after=pos)
                pos, _ = q.expect(serial,p,"TTY1 OS> ",after=pos)
            log = serial.read_text()
            assert "简体中文" in log and "繁體中文" in log and sample in log.split("cat demo.txt\n")[-1]
            time.sleep(.15)
            ppm = work / "tty.ppm"
            q.qmp_command(s, "screendump", {"filename":str(ppm)})
            assert q.check_screen(ppm) == size
            raw = ppm.read_bytes()
            shot = fn("tty.png")
            Image.open(ppm).save(shot)
            uart.write(b"\x1d2")
            pos, _ = q.expect(serial, p, "TTY2 OS> ", after=pos)
            uart.write(b"\x1d1")
            pos, _ = q.expect(serial, p, "TTY1 OS> ", after=pos)
            time.sleep(.15)
            q.qmp_command(s, "screendump", {"filename":str(ppm)})
            assert ppm.read_bytes() == raw
            print(f"PASS {fw} {size} real QMP scanout + exact pixels on VT restore: {shot.name} sha256={hashlib.sha256(shot.read_bytes()).hexdigest()}", flush=True)
            q.qmp_command(s, "quit")
        finally:
            if p.poll() is None:
                p.terminate()
                p.wait(10)

for firmware in ["bios","uefi"]:
    with tempfile.TemporaryDirectory() as td:
        run(firmware, Path(td))
