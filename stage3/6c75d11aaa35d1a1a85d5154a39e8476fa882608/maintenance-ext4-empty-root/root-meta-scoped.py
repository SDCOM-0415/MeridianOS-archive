"""Read-only metadata checks on two maintained firmware paths. No installed boot."""
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import qemu

BASE, CANDIDATE, DISK = (Path(s).resolve(strict=True) for s in sys.argv[1:])
OUT = Path.cwd()
FIXTURE = "172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082"
esp = "84b08f67-81fe-4e53-a829-39ae487c2de3"
root = "dee5084f-82f7-4e6c-89cb-e9448b14526f"
home = "93c5b324-9713-4940-a952-90a31e2b1122"
root_fs = "619dcce2-330a-4110-9d98-7f342c00d731"
home_fs = "c261420d-d4b4-479f-91a2-5b1aa0e65029"
def digest(path):
    with path.open("rb") as data:
        return hashlib.file_digest(data, "sha256").hexdigest()

def insist(ok, reason):
    if not ok:
        raise RuntimeError(reason)

m = DISK.stat()
insist(not Path(sys.argv[3]).is_symlink() and stat.S_ISREG(m.st_mode) and m.st_nlink == 1 and
       stat.S_IMODE(m.st_mode) in (0o400, 0o444) and m.st_size == 201326592 and
       digest(DISK) == FIXTURE, "expected exact inert fixture")
for stage, firmware, build in (("baseline", "uefi", BASE),
                               ("candidate", "uefi", CANDIDATE),
                               ("candidate", "bios", CANDIDATE)):
    name = f"{stage}-{firmware}"
    with tempfile.TemporaryDirectory(prefix="mrd-ext4-rootdiag-") as tmp:
        work = Path(tmp)
        cmd = [os.environ["QEMU"], "-machine", "q35,accel=tcg", "-m", "256M", "-smp", "1",
               "-nic", "none", "-monitor", "none", "-display", "none", "-S", "-qmp", "stdio"]
        expect_media = {}
        if firmware == "uefi":
            code, variables = qemu.ovmf_files()
            vars_copy = work / "vars.fd"
            shutil.copyfile(variables, vars_copy)
            esp_copy = work / "esp"
            shutil.copytree(build / "esp", esp_copy)
            insist(digest(esp_copy/"EFI/BOOT/BOOTX64.EFI") ==
                   digest(build/"esp/EFI/BOOT/BOOTX64.EFI"), "EFI boot copy mismatch")
            boot = f"fat:rw:{esp_copy}"
            expect_media.update({str(code): True, str(vars_copy): False})
            cmd += ["-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                    "-drive", f"if=pflash,format=raw,unit=1,file={vars_copy}"]
            ro = ""
        else:
            hold = work / "meridian-bios.img"
            shutil.copyfile(build/"meridian-bios.img", hold)
            insist(digest(hold) == digest(build/"meridian-bios.img"), "BIOS boot copy mismatch")
            # AHCI inventory requires a 128 MiB minimum; preserve the exact
            # build artifact prefix and append only zero-filled sparse space.
            os.truncate(hold, 128 * 1024 * 1024)
            bios_disk_hash = digest(hold)
            boot = str(hold)
            ro = ""
        serial = OUT/f"{name}-serial.log"
        kernel = OUT/f"{name}-kernel.log"
        cmd += ["-drive", f"if=none,id=maintenance,format=raw,{ro}file={boot}",
                "-device", "ide-hd,bus=ide.0,drive=maintenance,bootindex=1",
                "-drive", f"if=none,id=fixture,format=raw,readonly=on,file={DISK}",
                "-device", "virtio-blk-pci,drive=fixture,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0",
                "-boot", "strict=on", "-serial", f"file:{serial}", "-serial", f"file:{kernel}"]
        with (OUT/f"{name}-qmp.log").open("w") as trace, \
             (OUT/f"{name}-stderr.log").open("wb") as err, \
             subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err) as guest:
            try:
                q = qemu.QMP(guest, trace)
                insist("QMP" in q.read(), "no QMP banner")
                qemu.qmp_command(q, "qmp_capabilities")
                insist(not qemu.qmp_command(q, "query-kvm")["enabled"], "must be TCG")
                def normal(path):
                    if firmware != "uefi" or not path.startswith("json:"):
                        return path
                    def dirs(node):
                        if isinstance(node, dict):
                            if node.get("driver") == "vvfat" and "dir" in node:
                                yield node["dir"]
                            for child in node.values():
                                yield from dirs(child)
                    return boot if list(dirs(json.loads(path[5:]))) == [str(esp_copy)] else path
                inserted = {normal(v["inserted"]["file"]):v["inserted"]["ro"] for v in
                            qemu.qmp_command(q, "query-block") if v.get("inserted")}
                expected = {**expect_media, boot: bool(ro), str(DISK): True}
                insist(inserted == expected, f"unexpected drives {inserted}")
                qemu.qmp_command(q, "cont")
                offset, _ = qemu.expect(serial, guest, qemu.BOOT_PATHS[firmware][0], timeout=65)
                offset, _ = qemu.expect(serial, guest, r"TTY1 OS:/> ", after=offset, timeout=60)
                def shell(text, *patterns):
                    global offset
                    for ch in text:
                        qemu.press(q, {" ":"spc", "-":"minus"}.get(ch, ch))
                    qemu.press(q, "ret")
                    prev = offset
                    offset, _ = qemu.expect(serial, guest, r"TTY1 OS:/> ", after=prev, timeout=15)
                    result = serial.read_text(errors="replace")[prev:offset]
                    for pat in patterns:
                        insist(re.search(pat, result), (name, text, pat, result))
                    print(f"{name}: {result}", flush=True)
                shell("disk partuuid", r"GPT: read-only disks=2 partitions=3 shown=3", r"sd1 no GPT",
                      f"PARTUUID={esp} first=2048 sectors=126976",
                      f"PARTUUID={root} first=129024 sectors=131072",
                      f"PARTUUID={home} first=260096 sectors=131072")
                shell("disk ext4 "+root, f"ext4: read-only UUID={root_fs} blocks=16384 bs=4096",
                      "root inode=2 uid=0 gid=0 mode=0755")
                shell("disk partuuid "+home_fs, r"GPT: PARTUUID not found\.")
                if stage == "candidate":
                    shell("disk ext4 "+home, f"ext4: read-only UUID={home_fs} blocks=16384 bs=4096",
                          "root inode=2 uid=0 gid=0 mode=0755")
                else:
                    shell("disk ext4 "+home, r"ext4: invalid metadata\.")
                qemu.qmp_command(q, "screendump", {"filename": str(OUT/f"{name}.ppm")})
                print(f"{name}: PASS, explicit {firmware} maintenance boot and unchanged read-only fixture", flush=True)
            finally:
                guest.terminate()
                try:
                    guest.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    guest.kill()
                    guest.wait(timeout=5)
        if firmware == "bios":
            insist(digest(hold) == bios_disk_hash, "BIOS boot copy changed")
        else:
            insist(digest(esp_copy/"EFI/BOOT/BOOTX64.EFI") ==
                   digest(build/"esp/EFI/BOOT/BOOTX64.EFI"), "EFI boot copy changed")
    insist(digest(DISK) == FIXTURE, "inert fixture changed")
