#!/usr/bin/env python3
"""Verify the shell version on the release ISO in both QEMU firmware modes."""
import argparse
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import struct
import zlib

def png_from_ppm(ppm):
    data = ppm.read_bytes()
    header = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", data)
    w, h = map(int, header.groups())
    rgb = data[header.end():]
    assert len(rgb) == w * h * 3
    def chunk(kind, contents):
        return (struct.pack(">I", len(contents)) + kind + contents
                + struct.pack(">I", zlib.crc32(kind + contents)))
    scan = b"".join(b"\0" + rgb[y*w*3:(y+1)*w*3] for y in range(h))
    ppm.with_suffix(".png").write_bytes(
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w,h,8,2,0,0,0))
        + chunk(b"IDAT", zlib.compress(scan,9)) + chunk(b"IEND", b""))
    ppm.unlink()

def run(q, iso, fw, version, output):
    output.mkdir(parents=True, exist_ok=True)
    serial = output/"shell.log"
    kernel = output/"kernel.log"
    for log in (serial, kernel):
        log.write_text("")
    with tempfile.TemporaryDirectory() as tmp:
        accel, reason = q.choose_accelerator()
        import os
        cmd = [os.environ.get("QEMU", "qemu-system-x86_64"),
               "-machine", f"q35,accel={accel}", "-m", "256M", "-smp", "1",
               "-display", "none", "-nic", "none", "-monitor", "none", "-qmp", "stdio",
               "-serial", f"file:{serial}", "-serial", f"file:{kernel}",
               "-drive", f"if=none,id=cd,format=raw,media=cdrom,readonly=on,file={iso}",
               "-device", "ide-cd,bus=ide.0,drive=cd,bootindex=1", "-boot", "strict=on"]
        if fw == "uefi":
            code, variables = q.ovmf_files()
            shutil.copyfile(variables, Path(tmp)/"vars.fd")
            cmd += ["-drive",f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                    "-drive",f"if=pflash,format=raw,unit=1,file={tmp}/vars.fd"]
        (output/"launch.log").write_text(reason+"\n"+shlex.join(cmd)+"\n")
        with (output/"stderr.log").open("wb") as err, subprocess.Popen(
                cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err) as proc:
            try:
                m = q.QMP(proc)
                assert "QMP" in m.read()
                q.qmp_command(m, "qmp_capabilities")
                actual = "kvm" if q.qmp_command(m,"query-kvm")["enabled"] else "tcg"
                assert actual == accel
                handoff, display = q.BOOT_PATHS[fw]
                i,_ = q.expect(serial,proc,handoff,timeout=90)
                i,dims = q.expect(serial,proc,rf"{display} (\d+)x(\d+)",after=i)
                i,_ = q.expect(serial,proc,r"TTY1 OS> ",after=i)
                q.type_keys(m,"version\n")
                i, (line,) = q.expect(serial,proc,rf"(?m)^(Meridian OS {re.escape(version)} \(TTY ABI v1\))$",after=i)
                i,_ = q.expect(serial,proc,r"TTY1 OS> ",after=i)
                shot = output/"version.ppm"
                q.qmp_command(m,"screendump",{"filename":str(shot)})
                assert q.check_screen(shot) == tuple(map(int,dims))
                png_from_ppm(shot)
                print(f"{fw}: PASS {actual} {display} {'x'.join(dims)}; version: {line}",flush=True)
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    try:
                        proc.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        proc.kill()
                        proc.wait(timeout=5)

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for arg in ("tools","iso","output"):
        parser.add_argument(arg,type=Path)
    parser.add_argument("expected_version")
    ns = parser.parse_args()
    sys.path.insert(0, str(ns.tools.resolve()/"scripts"))
    import qemu
    for fw in ("uefi","bios"):
        run(qemu, ns.iso.resolve(), fw, ns.expected_version, ns.output.resolve()/fw)

