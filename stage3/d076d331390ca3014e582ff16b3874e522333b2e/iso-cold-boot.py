#!/usr/bin/env python3
"""Collect COM1/2 and the VGA scanout for a cold-booted, read-only ISO."""
import os, shutil, subprocess, sys, time
from pathlib import Path
build = Path(sys.argv[1]).resolve()
fw = sys.argv[2]
out = Path(sys.argv[3]).resolve()
tools = next((build / "meridian-tools").glob("*/scripts"))
sys.path.insert(0, str(tools))
import qemu
out.mkdir(parents=True, exist_ok=True)
cmd = ["qemu-system-x86_64","-machine","q35,accel=tcg","-m","4608M","-smp","1","-display","none","-nic","none","-boot","d",
       "-monitor","none","-qmp","stdio","-S","-cdrom",str(build/"MeridianOS-x86_64.iso")]
if fw == "uefi":
    code, variables = qemu.ovmf_files()
    shutil.copyfile(variables,out/"vars.fd")
    cmd += ["-drive",f"if=pflash,format=raw,readonly=on,file={code}", "-drive",f"if=pflash,format=raw,file={out/'vars.fd'}"]
cmd += ["-serial",f"file:{out/'com1.log'}","-serial",f"file:{out/'com2.log'}"]
(out/"command.txt").write_text(" ".join(cmd)+"\n")
with (out/"stderr.log").open("wb") as err, (out/"qmp.log").open("w") as trace, subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err) as child:
    stream=qemu.QMP(child,trace)
    try:
        assert "QMP" in stream.read()
        qemu.qmp_command(stream,"qmp_capabilities")
        qemu.qmp_command(stream,"cont")
        qemu.expect(out/"com1.log",child,r"MM: high pages self-test passed; pages=[1-9]\d*",timeout=60)
        qemu.expect(out/"com1.log",child,r"TTY1 OS:/> ",timeout=35)
        for key in "mem":
            qemu.press(stream,key)
        qemu.press(stream,"ret")
        qemu.expect(out/"com1.log",child,r"mem\nMEM total_pages=[1-9]\d*",timeout=20)
        time.sleep(0.1)
        qemu.qmp_command(stream,"screendump",{"filename":str(out/"screen.ppm")})
        print(f"{fw}: ISO / high page canary / PS/2 mem / framebuffer {qemu.check_screen(out/'screen.ppm')}")
    finally:
        if child.poll() is None:
            child.terminate()
