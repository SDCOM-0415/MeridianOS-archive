"""Run after make all with the pinned tools. Pass path to archive output."""
from pathlib import Path
import os, sys, subprocess, tempfile, re, time
from PIL import Image
import qemu as q
commands="help version clear uptime date uname whoami hostname env history ps free mem pci ticks threads sched disk reboot shutdown fault ls cd pwd cat write mkdir rm cp mv touch edit df lang install tty echo raw".split()
data = [("en","Usage: ","Arguments: ","Description: ","Unknown command.","Create a directory."),
        ("zh-CN","用法: ","参数: ","说明: ","未知命令。","创建目录。"),
        ("zh-TW","用法: ","參數: ","說明: ","未知指令。","建立目錄。")]
def run(fw):
    out=Path(sys.argv[1]).resolve()
    out.mkdir(exist_ok=True,parents=True)
    serial=out/(fw+"-help-serial.log")
    kernel=out/(fw+"-help-kernel.log")
    serial.write_bytes(b"")
    kernel.write_bytes(b"")
    with tempfile.TemporaryDirectory() as tmp:
        work=Path(tmp)
        accel, reason=q.choose_accelerator()
        cmd=q.arguments(Path("build").resolve(),work,accel,fw)
        fifo=work/"uart"
        os.mkfifo(fifo)
        cmd += ["-display","none","-chardev",f"file,id=tty,path={serial},input-path={fifo}",
                "-serial","chardev:tty","-serial",f"file:{kernel}","-qmp","stdio"]
        with fifo.open("r+b",buffering=0) as uart, subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE) as proc:
            try:
                stream=q.QMP(proc)
                assert "QMP" in stream.read()
                q.qmp_command(stream,"qmp_capabilities")
                assert ("kvm" if q.qmp_command(stream,"query-kvm")["enabled"] else "tcg")==accel
                idx, dims, _ = q.expect_boot(serial,proc,fw)
                print(fw, accel, dims,flush=True)
                def command(line):
                    nonlocal idx
                    start=idx
                    uart.write((line+"\r").encode())
                    idx,_=q.expect(serial,proc,"TTY1 OS> ",after=idx)
                    return serial.read_text(errors="replace")[start:idx]
                for locale,usage,args,desc,unknown,mkdir in data:
                    command("lang "+locale)
                    for n,topic in enumerate(commands):
                        if n % 5 == 0: command("clear")
                        text=command("help "+topic)
                        assert usage+topic in text and args in text and desc in text and unknown not in text, text
                    assert "echo=on intr=on" in command("tty")
                    assert unknown in command("help not-a-command")
                    assert "help mkdir?" in command("help mkdi")
                    assert usage+"help" in command("help install vd0 legacy")
                    print(fw,locale,"PASS 38 topics + tty + unknown + prefix + extra",flush=True)
                command("clear")
                for locale,usage,args,desc,unknown,mkdir in data:
                    command("lang "+locale)
                    assert mkdir in command("help mkdir")
                    assert args in command("help echo")
                shot=out/(fw+"-help.ppm")
                q.qmp_command(stream,"screendump",{"filename":str(shot)})
                assert q.check_screen(shot)==dims
                Image.open(shot).save(shot.with_suffix(".png"))
                shot.unlink()
            finally:
                if proc.poll() is None: proc.terminate()
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait(timeout=5)
for firmware in ["bios","uefi"]:
    run(firmware)
