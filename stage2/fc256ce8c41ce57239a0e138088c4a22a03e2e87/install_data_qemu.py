"""Boot real Live ISO, install to generated blank disk and cold-boot it.
Use the prior stage shell_qemu fixture module via PYTHONPATH (archive-only).
"""
import hashlib
import os
from pathlib import Path
import struct
import subprocess
import sys
import zlib
from shell_qemu import Guest

SECTOR = 512
SECTORS = 262144
START = 133120
COUNT = 126976

def digest(path):
    with path.open("rb") as src:
        return hashlib.file_digest(src, "sha256").hexdigest()

def verify_disk(disk, mode):
    with disk.open("rb") as f:
        def read(lba, length=SECTOR):
            f.seek(lba*SECTOR)
            return f.read(length)
        first = read(0)
        assert first[-2:] == b"\x55\xaa" and first[440:444]==b"MRDN"
        if mode == "bios":
            assert first[446]==0x80 and first[450]==0xc
            assert struct.unpack_from("<II",first,454)==(2048,126976)
            assert first[462]==0 and first[466]==0xc and not any(first[478:510])
            assert struct.unpack_from("<II",first,470)==(START,COUNT)
            assert read(1)[:8] != b"EFI PART"
        else:
            assert first[446]==0 and first[450]==0xee and not any(first[462:510])
            for lba in (1, SECTORS-1):
                header = read(lba)
                assert header[:8] == b"EFI PART"
                assert struct.unpack_from("<I",header,16)[0]==zlib.crc32(header[:16]+bytes(4)+header[20:92])
                entries = read(struct.unpack_from("<Q",header,72)[0],128*128)
                assert struct.unpack_from("<I",header,88)[0]==zlib.crc32(entries)
                assert entries[:16].hex()=="28732ac11ff8d211ba4b00a0c93ec93b"
                assert entries[128:144].hex()=="a2a0d0ebe5b9334487c068b6b72699c7"
                assert struct.unpack_from("<QQ",entries,160)==(START,START+COUNT-1)
                assert not any(entries[256:])
        assert read(34)==b"MERIDIAN_INSTALL_DATA_TARGET_V1".ljust(512,b"\0")
        assert read(2048)[67:71]==b"MRDN" and read(START)[67:71]==b"MRDD"
    subprocess.run(["mdir","-i",f"{disk}@@{2048*SECTOR}","-/", "::"],check=True)
    subprocess.run(["mdir","-i",f"{disk}@@{START*SECTOR}","-/", "::"],check=True)

def run(iso, out, mode):
    disk = out / f"{mode}-disposable-data-install.img"
    with disk.open("xb") as f:
        f.truncate(SECTORS*SECTOR)
        f.seek(34*SECTOR)
        f.write(b"MERIDIAN_INSTALL_DATA_TARGET_V1")
    prepare = digest(disk)
    with Guest(out,f"{mode}-data-live",mode,iso,disk) as g:
        g.command("install","Available target: vd0")
        g.command("install vd0 "+("legacy" if mode=="bios" else "uefi"),"Type ERASE vd0")
        g.command("no","Installation cancelled")
        assert digest(disk)==prepare
        g.command("install vd0 "+("legacy" if mode=="bios" else "uefi"),"Type ERASE vd0")
        g.command("ERASE vd0",r"Installation complete\.",timeout=150)
        print(f"{mode} Live: 128 MiB DATA install complete, screenshot {g.shot('complete')}", flush=True)
    verify_disk(disk,mode)
    with Guest(out,f"{mode}-data-cold",mode,None,disk) as g:
        g.command("lang zh-CN",r"\n")
        g.command("env","LANG=zh-CN")
        g.shot("first-boot")
    with Guest(out,f"{mode}-data-cold-reboot",mode,None,disk) as g:
        g.command("env","LANG=zh-CN")
        g.shot("retained")
    print(f"{mode} 128 MiB OS disk-only, language retention, MBR/GPT, independent mtools volumes PASS",flush=True)
    return disk

if __name__ == "__main__":
    iso, out = Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    for mode in ("bios","uefi"):
        run(iso,out,mode)
