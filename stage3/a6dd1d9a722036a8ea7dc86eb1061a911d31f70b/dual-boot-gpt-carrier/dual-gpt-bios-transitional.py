"""Boot an exact inert same-disk GPT carrier read-only in two firmwares."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import stat
import struct
import subprocess
import sys
import tempfile
import zlib
import qemu

OUT = Path.cwd()
FIXTURE = Path(sys.argv[1])
ROOT = "dee5084f-82f7-4e6c-89cb-e9448b14526f"
HOME = "93c5b324-9713-4940-a952-90a31e2b1122"
ROOT_FS = "619dcce2-330a-4110-9d98-7f342c00d731"
HOME_FS = "c261420d-d4b4-479f-91a2-5b1aa0e65029"
ESP = "84b08f67-81fe-4e53-a829-39ae487c2de3"
FINGERPRINTS = {"A": (134217728, "08516897906fcf0696917aca9f01629387c6b73233ea596054b65048f21b5cad"),
                "B": (201326592, "3ed5bd831885e1a04f282dcefa56fc91279c7b0b6c4225697fe3573784a4527d")}
EFI_SHA = "16ce873de64ece104d0c39ad35317af49d85285959f647f8362eae387872c6b4"
def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def check_disk(path, layout):
    assert path.absolute() == path.resolve(strict=True)
    m = path.lstat()
    size, want = FINGERPRINTS[layout]
    assert stat.S_ISREG(m.st_mode) and m.st_nlink == 1 and stat.S_IMODE(m.st_mode) == 0o400
    assert m.st_size == size and digest(path) == want
    with path.open("rb") as f:
        mbr = f.read(512)
        assert mbr[450] == 0xee and mbr[510:] == b"\x55\xaa"
        assert struct.unpack_from("<II", mbr, 454) == (1, size//512-1)
        f.seek(64*512)
        stage = f.read(32*512)
        assert b"BIOS stage 2 (GPT ESP)" in stage
        assert zlib.crc32(stage) == struct.unpack_from("<I", mbr,420)[0]
        f.seek(4131*512)
        pe = f.read(476672)
        assert hashlib.sha256(pe).hexdigest() == EFI_SHA
        assert zlib.crc32(pe) == struct.unpack_from("<I",stage,len(stage)-4)[0]
        # The known PE is public maintenance, not a deployment template.
        nt = struct.unpack_from("<I",pe,60)[0]
        assert pe[nt:nt+4] == b"PE\0\0"
        n = struct.unpack_from("<H",pe,nt+6)[0]
        sections = nt+24+struct.unpack_from("<H",pe,nt+20)[0]
        assert all(pe[sections+i*40:sections+i*40+8].rstrip(b"\0") != b".mrdroot"
                   for i in range(n))
    return want

failed = []
for layout in ("A","B"):
    disk = FIXTURE / f"{layout}.raw"
    expected_hash = check_disk(disk, layout)
    for fw in ("bios",):
        name=f"{layout}-{fw}"
        with tempfile.TemporaryDirectory(prefix="mrd-dual-gpt-") as tmp:
            cmd=[os.environ.get("QEMU","qemu-system-x86_64"),"-machine","q35,accel=tcg",
                 "-m","256M","-smp","1","-nic","none"]
            expected={str(disk):True}
            if fw == "uefi":
                code, vars_source=qemu.ovmf_files()
                vars_file=Path(tmp)/"vars.fd"
                shutil.copyfile(vars_source,vars_file)
                assert digest(vars_file)==digest(vars_source)
                expected.update({str(code):True,str(vars_file):False})
                cmd+=["-drive",f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                      "-drive",f"if=pflash,format=raw,unit=1,file={vars_file}"]
            serial=OUT/f"{name}-serial.log"
            kernel=OUT/f"{name}-kernel.log"
            cmd+=["-drive",f"if=none,id=carrier,format=raw,readonly=on,file={disk}",
                  "-device","virtio-blk-pci,drive=carrier,disable-modern=off,disable-legacy=off,queue-size=128",
                  "-boot","order=c,strict=off","-chardev",f"file,id=debug,path={OUT/f'{name}-debugcon.log'}",
                  "-device","isa-debugcon,iobase=0x402,chardev=debug","-monitor","none","-display","none","-S","-qmp","stdio",
                  "-serial",f"file:{serial}","-serial",f"file:{kernel}"]
            with (OUT/f"{name}-qmp.log").open("w") as trace, \
                 (OUT/f"{name}-stderr.log").open("wb") as err, \
                 subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err) as guest:
                try:
                    q=qemu.QMP(guest,trace)
                    assert "QMP" in q.read()
                    qemu.qmp_command(q,"qmp_capabilities")
                    assert not qemu.qmp_command(q,"query-kvm")["enabled"]
                    inserted={v["inserted"]["file"]:v["inserted"]["ro"] for v in
                              qemu.qmp_command(q,"query-block") if v.get("inserted")}
                    assert inserted==expected, inserted
                    qemu.qmp_command(q,"cont")
                    if fw=="bios":
                        after=qemu.expect(serial,guest,r"Meridian OS: BIOS stage 2 \(GPT ESP\)",timeout=13)[0]
                    else:
                        after=0
                    handoff=qemu.expect(serial,guest,qemu.BOOT_PATHS[fw][0],after=after,timeout=60)[0]
                    offset=qemu.expect(serial,guest,r"TTY1 OS:/> ",after=handoff,timeout=45)[0]
                    def shell(command,*patterns):
                        global offset
                        for ch in command:
                            qemu.press(q,{" ":"spc","-":"minus"}.get(ch,ch))
                        qemu.press(q,"ret")
                        end=qemu.expect(serial,guest,r"TTY1 OS:/> ",after=offset,timeout=20)[0]
                        result=serial.read_text(errors="replace")[offset:end]
                        assert all(re.search(p,result) for p in patterns),(name,command,result)
                        offset=end
                        print(f"{name}: {result}",flush=True)
                    count=2+(layout=="B")
                    rows=[f"GPT: read-only disks=1 partitions={count} shown={count}",
                          f"PARTUUID={ESP} first=2048 sectors=126976",
                          f"PARTUUID={ROOT} first=129024 sectors=131072"]
                    if layout=="B":
                        rows.append(f"PARTUUID={HOME} first=260096 sectors=131072")
                    shell("disk partuuid",*rows)
                    shell("disk ext4 "+ROOT,f"ext4: read-only UUID={ROOT_FS} blocks=16384 bs=4096",
                          "root inode=2 uid=0 gid=0 mode=0755")
                    if layout=="B":
                        shell("disk ext4 "+HOME,f"ext4: read-only UUID={HOME_FS} blocks=16384 bs=4096",
                              "root inode=2 uid=0 gid=0 mode=0755")
                    qemu.qmp_command(q,"screendump",{"filename":str(OUT/f"{name}.ppm")})
                    print(f"{name}: PASS same-disk cold boot and metadata, no mount",flush=True)
                except (AssertionError, RuntimeError) as exc:
                    failed.append(name)
                    print(f"{name}: FAIL {exc}", flush=True)
                    if guest.poll() is None:
                        print(f"{name}: blockstats {qemu.qmp_command(q,'query-blockstats')}",flush=True)
                        qemu.qmp_command(q,"screendump",{"filename":str(OUT/f"{name}-failure.ppm")})
                finally:
                    guest.terminate()
                    try:
                        guest.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        guest.kill()
                        guest.wait(timeout=5)
        assert digest(disk)==expected_hash

if failed:
    raise SystemExit("failed: "+", ".join(failed))
