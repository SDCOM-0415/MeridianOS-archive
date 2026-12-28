import hashlib
import os
import re
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile

import qemu

image = Path(sys.argv[1])
presha = "de08e2fc91778ebba412575dafec056f47c80dc482c6c151c869054b263f02bb"
assert image.absolute() == image.resolve(strict=True)
s = image.lstat()
assert stat.S_ISREG(s.st_mode) and s.st_nlink == 1 and stat.S_IMODE(s.st_mode) == 0o444
assert s.st_size == 69206016
def digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()
assert digest(image) == presha
code, original_vars = qemu.ovmf_files()
out = Path.cwd()
failures = 0
for cycle in (1, 2):
    with tempfile.TemporaryDirectory(prefix="mrd-esp-ovmf-") as d:
        work = Path(d)
        nvram = work / "vars.fd"
        shutil.copyfile(original_vars, nvram)
        assert digest(nvram) == digest(original_vars)
        print(f"cold{cycle} fresh vars {digest(nvram)}", flush=True)
        prefix = f"cold{cycle}"
        serial = out / f"{prefix}-serial.log"
        kernel = out / f"{prefix}-firmware.log"
        serial.touch()
        kernel.touch()
        cmd = [
            "qemu-system-x86_64", "-machine", "q35,accel=tcg", "-m", "256M", "-smp", "1",
            "-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
            "-drive", f"if=pflash,format=raw,unit=1,file={nvram}",
            "-drive", f"if=none,id=meridianesp,format=raw,readonly=on,file={image}",
            "-device", "virtio-blk-pci,drive=meridianesp,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0",
            "-nic", "none", "-monitor", "none", "-display", "none",
            "-S", "-qmp", "stdio", "-serial", f"file:{serial}", "-serial", f"file:{kernel}",
        ]
        with (out/f"{prefix}-qmp.log").open("w") as trace, (out/f"{prefix}-stderr.log").open("wb") as err,             subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err) as guest:
            try:
                q = qemu.QMP(guest, trace)
                assert "QMP" in q.read()
                qemu.qmp_command(q, "qmp_capabilities")
                assert not qemu.qmp_command(q, "query-kvm")["enabled"]
                devices = qemu.qmp_command(q, "query-block")
                mounted = [v for v in devices if v.get("inserted",{}).get("file")==str(image)]
                assert len(mounted) == 1 and mounted[0]["inserted"]["ro"] is True
                assert {v["inserted"]["file"] for v in devices if v.get("inserted")} == {str(code), str(nvram), str(image)}
                def pci(devices):
                    for v in devices:
                        ident=v.get("id")
                        if ident and ident["vendor"] == 0x1af4 and ident["device"] == 0x1001:
                            yield (v["bus"], v["slot"], v["function"])
                        yield from pci(v.get("pci_bridge",{}).get("devices",[]))
                found = list(pci([d for bus in qemu.qmp_command(q, "query-pci") for d in bus["devices"]]))
                assert len(found) == 1
                bus, slot, function = found[0]
                assert bus == 0
                expected_path = f"PciRoot(0x0)/Pci(0x{slot:X},0x{function:X})"
                print(f"cold{cycle} QMP: TCG, sole disk ro=true, legacy PCI 1af4:1001 {bus:02x}:{slot:02x}.{function} {expected_path}", flush=True)
                qemu.qmp_command(q, "cont")
                # No input device/QMP keys and no explicit bootindex.
                qemu.expect(serial, guest, r"TTY1 OS:/>", timeout=55)
                qemu.expect(kernel, guest, r"BdsDxe: starting Boot[0-9A-Fa-f]{4}.* from " + re.escape(expected_path), timeout=3)
                line=next(l.strip() for l in kernel.read_text(errors="replace").splitlines()
                          if "BdsDxe: starting Boot" in l and expected_path in l)
                print(f"cold{cycle} PASS: {line}", flush=True)
            except (AssertionError, RuntimeError, TimeoutError) as error:
                failures += 1
                print(f"cold{cycle} FAIL: {error}", flush=True)
            finally:
                try:
                    qemu.qmp_command(q, "screendump", {"filename":str(out/f"{prefix}.ppm")})
                except (NameError, RuntimeError, TimeoutError):
                    pass
                guest.terminate()
                try:
                    guest.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    guest.kill()
                    guest.wait(timeout=5)
        assert digest(image) == presha
sys.exit(bool(failures))
