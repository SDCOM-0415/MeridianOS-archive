"""Exercise a cold FAT32 DATA mount, file mutations and protected-region rejection."""
from hashlib import sha256
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import zlib

from install_data_qemu import Guest, SECTOR, SECTORS, START, COUNT, verify_disk

def safety_digest(disk):
    sha = sha256()
    with disk.open("rb") as f:
        sha.update(f.read((START+32)*SECTOR))
        f.seek((START+COUNT)*SECTOR)
        sha.update(f.read())
    return sha.hexdigest()

def run(iso, out, mode):
    disk = out / f"{mode}-disposable-fat32.img"
    with disk.open("xb") as f:
        f.truncate(SECTORS*SECTOR)
        f.seek(34*SECTOR)
        f.write(b"MERIDIAN_INSTALL_DATA_TARGET_V1")
    with Guest(out,f"{mode}-fat32-iso",mode,iso,disk) as g:
        g.command("install vd0 "+("legacy" if mode=="bios" else "uefi"), "Type ERASE vd0")
        g.command("ERASE vd0", r"Installation complete\.", timeout=150)
        g.shot("complete")
    verify_disk(disk,mode)
    before = safety_digest(disk)
    with Guest(out,f"{mode}-fat32-first",mode,None,disk) as g:
        g.command("df",r"FAT32 DATA")
        g.command("mkdir WORK",r"\n")
        g.command("cd WORK",r"\n")
        g.command("write NOTE.TXT hello from Meridian",r"\n")
        g.command("cp NOTE.TXT COPY.TXT",r"\n")
        g.command("mv COPY.TXT FINAL.TXT",r"\n")
        g.command("touch EMPTY",r"\n")
        g.command("rm EMPTY",r"\n")
        g.command("cat FINAL.TXT",r"\nhello from Meridian\n")
        g.shot("filesystem")
        g.send("shutdown\r")
        assert g.proc.wait(timeout=20)==0
    assert safety_digest(disk)==before
    with Guest(out,f"{mode}-fat32-cold",mode,None,disk) as g:
        g.command("df",r"FAT32 DATA")
        g.command("cat /WORK/FINAL.TXT",r"\nhello from Meridian\n")
        g.command("cat /WORK/NOTE.TXT",r"\nhello from Meridian\n")
        g.shot("retained")
    assert safety_digest(disk)==before
    data_mtools = f"{disk}@@{START*SECTOR}"
    assert subprocess.check_output(["mtype","-i",data_mtools,"::/WORK/FINAL.TXT"]) == b"hello from Meridian\n"
    with disk.open("rb") as f:
        f.seek(START*SECTOR)
        data = out / f"{mode}-check.fat"
        with data.open("xb") as copy:
            copy.write(f.read(COUNT*SECTOR))
    subprocess.run(["fsck.fat","-n",str(data)],check=True)
    data.unlink()
    print(f"{mode}: DATA writes and cold boot persistence verified by guest and mtools; reserved, boot and outside-Data SHA-256 unchanged",flush=True)
    return disk

def run_negative(disk, out, mode):
    invalid = out / f"{mode}-invalid-metadata.img"
    # Duplicate only this controlled test volume, never a real disk.
    shutil.copyfile(disk, invalid)
    with invalid.open("r+b") as f:
        if mode == "bios":
            f.seek(470)
            f.write(struct.pack("<I",2048))   # Alias DATA start with the boot partition.
        else:
            # OVMF can repair damaged GPT automatically. Keep both copies and their
            # checksums valid, but shift the DATA start by one whole sector.
            for lba in (1, SECTORS-1):
                f.seek(lba*SECTOR)
                header = bytearray(f.read(SECTOR))
                table = struct.unpack_from("<Q",header,72)[0]
                f.seek(table*SECTOR)
                entries = bytearray(f.read(128*128))
                struct.pack_into("<Q",entries,160,START+1)
                struct.pack_into("<I",header,88,zlib.crc32(entries))
                struct.pack_into("<I",header,16,0)
                struct.pack_into("<I",header,16,zlib.crc32(header[:92]))
                f.seek(table*SECTOR)
                f.write(entries)
                f.seek(lba*SECTOR)
                f.write(header)
    invalid_before = safety_digest(invalid)
    with Guest(out,f"{mode}-fat32-unsupported",mode,None,invalid) as g:
        g.command("df",r"ramfs|RAMFS")
        g.command("write LOCAL.TXT in memory",r"\n")
        g.command("cat LOCAL.TXT",r"\nin memory\n")
        g.shot("fallback")
    assert safety_digest(invalid)==invalid_before
    with disk.open("rb") as a, invalid.open("rb") as b:
        a.seek(START*SECTOR)
        b.seek(START*SECTOR)
        assert a.read(COUNT*SECTOR)==b.read(COUNT*SECTOR)
    print(f"{mode}: out-of-contract partition geometry refuses DATA mount; RAMFS fallback leaves disk untouched",flush=True)

if __name__=="__main__":
    iso,out=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve()
    out.mkdir(parents=True,exist_ok=True)
    for mode in ("bios","uefi"):
        disk = (Path(sys.argv[3]).resolve() / f"{mode}-disposable-fat32.img"
                if len(sys.argv) > 3 else run(iso,out,mode))
        run_negative(disk,out,mode)
