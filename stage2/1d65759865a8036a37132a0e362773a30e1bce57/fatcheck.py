#!/usr/bin/env python3
"""Stage 2: install a disposable 128 MiB disk and exercise persistent FAT32.

Keep this next to shell_qemu.py; add the verified archive tools to PYTHONPATH.
No user-provided writable devices. Only the live ISO is an input; QEMU disks and
extracted DATA volumes are temporary. Capture stdout/stderr along with --out.
"""
import argparse
import hashlib
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile
import zlib

from shell_qemu import Guest, digest

SECTOR = 512
TOTAL = 262144
BOOT, DATA, COUNT = 2048, 133120, 126976
LANGUAGE, MARKER = 35, 34
MAGIC = b"MERIDIAN_INSTALL_DATA_TARGET_V1"
PROMPT = "TTY1 OS> "
EDIT = "edit> "
# Exactly 1,024 bytes including the newline appended by each editor command.
LINES = [f"{n:02}:" + "0123456789" * 6 for n in range(16)]


def create(disk):
    with disk.open("xb") as stream:
        stream.truncate(SECTOR * TOTAL)
        stream.seek(MARKER * SECTOR)
        stream.write(MAGIC)


def sectors(stream, first, count=1):
    stream.seek(first * SECTOR)
    data = stream.read(count * SECTOR)
    assert len(data) == count * SECTOR
    return data


def check_layout(disk, mode):
    """Independent MBR/GPT and fixed FAT geometry checks on an offline disk."""
    assert disk.stat().st_size == TOTAL * SECTOR
    with disk.open("rb") as f:
        mbr = sectors(f, 0)
        assert mbr[510:] == b"\x55\xaa"
        assert sectors(f, MARKER) == MAGIC.ljust(SECTOR, b"\0")
        entries = mbr[446:510]
        if mode == "legacy":
            assert entries[0] == 0x80 and entries[4] == 0x0c
            assert entries[16] == 0 and entries[20] == 0x0c
            assert struct.unpack_from("<II", entries, 8) == (BOOT, COUNT)
            assert struct.unpack_from("<II", entries, 24) == (DATA, COUNT)
            assert not any(entries[32:]) and sectors(f, 1)[:8] != b"EFI PART"
        else:
            assert entries[0] == 0 and entries[4] == 0xee and not any(entries[16:])
            assert struct.unpack_from("<II", entries, 8) == (1, TOTAL - 1)
            tables = []
            for lba, other, table in ((1, TOTAL - 1, 2), (TOTAL - 1, 1, TOTAL - 33)):
                hdr = sectors(f, lba)
                assert hdr[:8] == b"EFI PART" and struct.unpack_from("<I", hdr, 12)[0] == 92
                crc = struct.unpack_from("<I", hdr, 16)[0]
                assert zlib.crc32(hdr[:16] + bytes(4) + hdr[20:92]) == crc
                assert struct.unpack_from("<QQ", hdr, 24) == (lba, other)
                assert struct.unpack_from("<QII", hdr, 72) == (table, 128, 128)
                entries = sectors(f, table, 32)
                assert zlib.crc32(entries) == struct.unpack_from("<I", hdr, 88)[0]
                assert entries[:16].hex() == "28732ac11ff8d211ba4b00a0c93ec93b"
                assert entries[128:144].hex() == "a2a0d0ebe5b9334487c068b6b72699c7"
                assert entries[16:32] != entries[144:160] and not any(entries[256:])
                for off, first in ((32, BOOT), (160, DATA)):
                    assert struct.unpack_from("<QQ", entries, off) == (first, first + COUNT - 1)
                tables.append(entries)
            assert tables[0] == tables[1]
        for first in (BOOT, DATA):
            bpb = sectors(f, first)
            assert bpb == sectors(f, first + 6) and bpb[510:] == b"\x55\xaa"
            assert bpb[82:90] == b"FAT32   "
            assert struct.unpack_from("<HBHB", bpb, 11) == (512, 1, 32, 2)
            assert struct.unpack_from("<III", bpb, 28) == (first, COUNT, 1024)
            assert sectors(f, first + 32, 1024) == sectors(f, first + 32 + 1024, 1024)
    print(f"{mode}: partition map + mirrored FAT32 BOOT {BOOT}+{COUNT}, DATA {DATA}+{COUNT}: PASS")


def snapshot(disk, phase):
    # Everything except DATA's writable region and the dedicated language record.
    areas = {"map_front": (0, LANGUAGE), "bios_gap": (LANGUAGE + 1, BOOT),
             "boot_62MiB": (BOOT, BOOT + COUNT), "gap_and_data_bpb": (BOOT + COUNT, DATA + 32),
             "map_back": (DATA + COUNT, TOTAL)}
    sums = {}
    with disk.open("rb") as f:
        for name, (start, stop) in areas.items():
            sha = hashlib.sha256()
            for offset in range(start, stop, 2048):
                sha.update(sectors(f, offset, min(2048, stop - offset)))
            sums[name] = sha.hexdigest()
            print(f"{phase}: {name} LBA [{start},{stop}) SHA256={sums[name]}")
    return sums


def host_check(disk, volume):
    """Do not trust the kernel's own read-after-write path as the oracle."""
    with disk.open("rb") as f, volume.open("xb") as dst:
        for offset in range(0, COUNT, 2048):
            dst.write(sectors(f, DATA + offset, min(2048, COUNT - offset)))
    for cmd in (["fsck.fat", "-n", str(volume)], ["mdir", "-i", str(volume), "::/NOTES"]):
        print("$", *cmd)
        result = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=30)
        print(result.stdout.decode(errors="replace"), end="")
        result.check_returncode()
    listing = subprocess.check_output(["mdir", "-b", "-i", str(volume), "::/NOTES/"], timeout=15)
    assert {row.rsplit(b"/", 1)[-1].upper() for row in listing.splitlines()} == {
        b"RESULT.TXT", b"EMPTY.TXT", b"BOUND.TXT"}, listing
    for name, expected in (("RESULT.TXT", b"edited in Meridian OS\n"), ("EMPTY.TXT", b""),
                           ("BOUND.TXT", ("\n".join(LINES) + "\n").encode())):
        file = subprocess.check_output(["mtype", "-i", str(volume), "::/NOTES/" + name], timeout=15)
        assert file == expected, (name, len(file), len(expected))
        print(f"mtype ::/NOTES/{name}: {len(file)} bytes verified; SHA256={hashlib.sha256(file).hexdigest()}")


def command(g, text, pattern="", prompt=PROMPT, timeout=15):
    # Match only the response, not the echoed command. Reject diagnostics even
    # for normally silent commands. Read from the current cursor, never old text.
    start = g.offset
    g.send(text + "\r")
    g.await_text(re.escape(prompt), timeout)
    transcript = g.log.read_text(errors="replace")[start:g.offset]
    assert transcript.startswith(text + "\n"), repr(transcript)
    body = transcript[len(text) + 1:-len(prompt)]
    assert re.fullmatch(pattern, body, flags=re.S), (text, repr(body), pattern)


def stop(g):
    g.send("shutdown\r")
    assert g.proc.wait(timeout=15) == 0


def install(out, fw, mode, iso, disk):
    create(disk)
    before = digest(disk)
    with Guest(out, fw + "-install", fw, iso, disk) as g:
        command(g, "df", r"RAMFS .*")
        command(g, "install", r"Available target: vd0 .*")
        command(g, "install vd0 " + mode, r".*Type ERASE vd0.*")
        command(g, "no", r"Installation cancelled\.\n")
        assert digest(disk) == before
        command(g, "install vd0 " + mode, r".*Type ERASE vd0.*")
        command(g, "ERASE vd0", r"Install progress: 0%.*100%\nInstallation complete\..*", timeout=120)
        print(f"{fw}: optical install / cancel non-mutating / confirmed: {g.shot('complete')}")
        stop(g)
    check_layout(disk, mode)


def write_files(g):
    command(g, "df", r"FAT32 DATA / .*")
    command(g, "mkdir notes")
    command(g, "cd notes")
    command(g, "pwd", r"/NOTES\n")
    command(g, "write first.txt disk persistence")
    command(g, "cp first.txt copy.txt")
    command(g, "mv copy.txt result.txt")
    command(g, "touch empty.txt")
    command(g, "cat result.txt", r"disk persistence\n")
    command(g, "rm first.txt")
    command(g, "cat first.txt", r"Path not found\.\n")
    command(g, "rm /notes", r"In use\.\n")
    command(g, "edit result.txt", r".*:wq save.*", EDIT)
    command(g, ":clear", prompt=EDIT)
    command(g, "edited in Meridian OS", prompt=EDIT)
    command(g, ":wq", r"Saved to FAT32 DATA\.\n")
    command(g, "cat result.txt", r"edited in Meridian OS\n")
    command(g, "write toolongname.txt invalid", r"Invalid arguments or 8\.3 path\.\n")
    command(g, "ls", r"RESULT\.TXT\nEMPTY\.TXT\n")
    g.shot("commands")
    command(g, "edit bound.txt", r".*:wq save.*", EDIT)
    for line in LINES:
        command(g, line, prompt=EDIT)
    # This extra empty line would take the file from exactly 1024 to 1025.
    command(g, "", r"FAT32 DATA size or depth limit reached\.\n", EDIT)
    command(g, ":wq", r"Saved to FAT32 DATA\.\n")
    command(g, "cd /")
    command(g, "rm notes", r"Directory not empty\.\n")
    command(g, "df", r"FAT32 DATA / .*")
    command(g, "lang zh-TW", r"已儲存語言: zh-TW .*")
    command(g, "env", r".*LANG=zh-TW\n.*")
    g.shot("boundary-locale")
    stop(g)


def cold_check(g):
    command(g, "env", r".*LANG=zh-TW\n.*")
    command(g, "df", r"FAT32 DATA / .*")
    command(g, "ls", r"NOTES/\n")
    command(g, "cd /NOTES")
    command(g, "pwd", r"/NOTES\n")
    command(g, "ls", r"(?=.*RESULT\.TXT\n)(?=.*BOUND\.TXT\n)(?=.*EMPTY\.TXT\n).*")
    command(g, "cat result.txt", r"edited in Meridian OS\n")
    command(g, "cat first.txt", r"找不到路徑。\n")
    command(g, "help", r".*ls cd pwd cat write.*")
    g.shot("persisted")
    stop(g)


def fallback(out, fw, case, media=None, disk=None, readonly=False):
    before = digest(disk) if disk else None
    with Guest(out, fw + "-" + case, fw, media, disk, readonly) as g:
        command(g, "df", r"RAMFS .*")
        command(g, "write proof ram only")
        command(g, "cat proof", r"ram only\n")
        command(g, "tty", r"TTY1 canonical echo=on intr=on\n")
        g.shot("ramfs")
        stop(g)
    if disk:
        assert digest(disk) == before, f"{case} mutated the disk"
    print(f"{fw}: {case} -> volatile RAMFS, live TTY, no disk writes: PASS")


def run(out, iso, mode, tmp):
    fw = "bios" if mode == "legacy" else "uefi"
    disk = tmp / "disposable.img"
    install(out, fw, mode, iso, disk)
    protected = snapshot(disk, fw + "-before")
    with Guest(out, fw + "-write", fw, None, disk) as g:
        write_files(g)
    assert snapshot(disk, fw + "-after") == protected
    before = digest(disk)
    with Guest(out, fw + "-cold", fw, None, disk) as g:
        cold_check(g)
    assert digest(disk) == before
    check_layout(disk, mode)
    host_check(disk, tmp / "data.fat")
    print(f"{fw}: disk-only cold boot / file and language persistence / external consistency: PASS")
    fallback(out, fw, "no-disk", media=iso)
    fallback(out, fw, "read-only", disk=disk, readonly=True)
    for case, position in (("bad-bpb", SECTOR * DATA + 13),
                           ("bad-fat-mirror", SECTOR * (DATA + 32 + 1024) + 8)):
        damaged = tmp / "damaged.img"
        shutil.copyfile(disk, damaged)
        with damaged.open("r+b") as f:
            f.seek(position)
            b = f.read(1)[0]
            f.seek(position)
            f.write(bytes([b ^ 1]))
        fallback(out, fw, case, disk=damaged)
    assert digest(disk) == before


def main():
    if not __debug__:
        raise SystemExit("Assertions must be enabled")
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--iso", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--mode", choices=("legacy", "uefi", "both"), default="both")
    args = p.parse_args()
    iso, out = args.iso.resolve(strict=True), args.out.resolve()
    if not iso.is_file() or "," in str(iso) or "," in str(out):
        p.error("ISO must be a regular file; QEMU paths may not include commas")
    out.mkdir(parents=True, exist_ok=False)
    print(f"ISO sha256 {digest(iso)}")
    for mode in (("legacy", "uefi") if args.mode == "both" else (args.mode,)):
        with tempfile.TemporaryDirectory(prefix="meridian-fat-") as tmp:
            try:
                run(out, iso, mode, Path(tmp))
            finally:
                for image in out.glob("*-vars.fd"):
                    image.unlink()


if __name__ == "__main__":
    main()
