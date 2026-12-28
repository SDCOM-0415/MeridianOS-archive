#!/usr/bin/env python3
"""Test only: prepare one disposable ESP-only disk. Run from the pinned default build.
No drive arguments, no mounts, no system installation, no execution of guest code.
"""
from binascii import crc32
from hashlib import sha256
import os
from pathlib import Path
import stat
import struct
import subprocess
import sys
import tempfile
from uuid import UUID

MAIN = "02922e6309e280b8f5134c8b7dae1640f4709ae7"
EFI = Path("build/esp/EFI/BOOT/BOOTX64.EFI")
PE_SHA = "fab82cdd8fb9b5bfd4ed5a0681b5f3aa0b9ddc9cdb3d74cbd84b737ed968d07c"
B, SECTORS, FIRST, SIZE = 512, 135168, 2048, 131072
LAST, END = SECTORS - 1, FIRST + SIZE - 1
DISK = UUID("3a000001-1228-4922-8600-000000000001")
PART = UUID("3a000001-1228-4922-8600-000000000002")
ESP = UUID("c12a7328-f81f-11d2-ba4b-00a0c93ec93b")


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def regular(path, length):
    require(path.absolute() == path.resolve(strict=True), "unexpected symlink")
    meta = path.lstat()
    require(stat.S_ISREG(meta.st_mode) and meta.st_size == length, "not an exact regular file")
    return meta


def gpt(disk, fat):
    # A zeroed, non-bootable protective MBR. No BIOS code or Meridian installer marker.
    c, hs = divmod(LAST, 255 * 63)
    h, s = divmod(hs, 63)
    struct.pack_into("<8BII", disk, 446, 0, 0, 2, 0, 0xee, h, s + 1, c, 1, LAST)
    disk[510:512] = b"\x55\xaa"
    entries = bytearray(128 * 128)
    struct.pack_into("<16s16sQQQ72s", entries, 0, ESP.bytes_le, PART.bytes_le,
                     FIRST, END, 0, "EFI System Partition".encode("utf-16le"))
    for here, peer, table in [(1, LAST, 2), (LAST, 1, LAST - 32)]:
        header = bytearray(92)
        struct.pack_into("<8sIIIIQQQQ16sQIII", header, 0, b"EFI PART", 65536, 92,
                         0, 0, here, peer, 34, LAST - 33, DISK.bytes_le, table,
                         128, 128, crc32(entries))
        struct.pack_into("<I", header, 16, crc32(header))
        disk[here * B:here * B + 92] = header
        disk[table * B:(table + 32) * B] = entries
    disk[FIRST * B:(END + 1) * B] = fat


def verify(raw, fat):
    def sectors(n, count=1):
        return raw[n * B:(n + count) * B]
    m = sectors(0)
    require(m[:450] == bytes(447) + b"\0\2\0" and m[450] == 0xee and
            struct.unpack_from("<II", m, 454) == (1, LAST) and
            m[462:] == bytes(48) + b"\x55\xaa", "protective MBR")
    require(not any(sectors(34, FIRST - 34)) and
            not any(sectors(END + 1, LAST - 32 - END - 1)), "nonempty gap")
    for pos, peer, offset in [(1, LAST, 2), (LAST, 1, SECTORS - 33)]:
        h = sectors(pos)
        require(h[:16] == b"EFI PART\x00\x00\x01\x00\x5c\x00\x00\x00" and
                not any(h[20:24] + h[92:]), "header format")
        require(crc32(h[:16] + bytes(4) + h[20:92]) == int.from_bytes(h[16:20], "little"),
                "header crc")
        require(struct.unpack_from("<4Q", h, 24) == (pos, peer, 34, SECTORS - 34)
                and UUID(bytes_le=h[56:72]) == DISK, "header bounds/identity")
        require(struct.unpack_from("<QII", h, 72) == (offset, 128, 128), "table bounds")
        t = sectors(offset, 32)
        require(crc32(t) == int.from_bytes(h[88:92], "little") and t == sectors(2, 32),
                "table crc or mirror")
        require(t[:16].hex() == "28732ac11ff8d211ba4b00a0c93ec93b" and
                UUID(bytes_le=t[16:32]) == PART and
                struct.unpack_from("<3Q", t, 32) == (FIRST, END, 0) and
                not any(t[128:]), "not a single ESP")
        print(f"GPT header={pos} CRC={h[16:20][::-1].hex()} table={offset} CRC={crc32(t):08x}")
    require(sectors(FIRST, SIZE) == fat, "partition byte mismatch")
    v = sectors(FIRST)
    require(v[510:] == b"\x55\xaa" and v[82:90] == b"FAT32   " and
            v == sectors(FIRST + 6) and struct.unpack_from("<HBHB", v, 11) == (512, 1, 32, 2)
            and struct.unpack_from("<II", v, 28) == (FIRST, SIZE), "FAT32 BPB")
    n = int.from_bytes(v[36:40], "little")
    require(0 < n and 65525 <= SIZE - 32 - 2*n <= n*128 - 2 and
            sectors(FIRST + 32, n) == sectors(FIRST + 32 + n, n), "FAT mirrors")


def prepare():
    require(len(sys.argv) == 1, "no arguments accepted")
    regular(EFI, 476160)
    pe = EFI.read_bytes()
    require(sha256(pe).hexdigest() == PE_SHA and pe[:2] == b"MZ", "wrong default EFI")
    print("commit", MAIN, "verified EFI sha256", PE_SHA)
    os.umask(0o077)
    root = Path(tempfile.mkdtemp(prefix="mrd-esp-only-", dir="/tmp"))
    disk = root / "esp-only.raw"
    env = dict(PATH=os.environ["PATH"], LD_LIBRARY_PATH=os.getenv("LD_LIBRARY_PATH", ""),
               HOME=str(root), LC_ALL="C", TZ="UTC", SOURCE_DATE_EPOCH="1798050328")

    def tool(*args, data=None):
        return subprocess.run(args, input=data, cwd=root, env=env, check=True,
                              stdout=subprocess.PIPE).stdout

    with tempfile.TemporaryDirectory(dir=root) as sub:
        vol = Path(sub) / "esp.fat"
        print(tool("mkfs.fat", "--invariant", "--mbr=n", "-F", "32", "-S", "512",
                   "-s", "1", "-h", str(FIRST), "-i", "3A281221", "-n", "MRDTEST",
                   "-C", vol, str(SIZE // 2)).decode().strip())
        regular(vol, SIZE * B)
        tool("mmd", "-i", vol, "::/EFI", "::/EFI/BOOT")
        tool("mcopy", "-i", vol, "-", "::/EFI/BOOT/BOOTX64.EFI", data=pe)
        regular(vol, SIZE * B)
        vol.chmod(0o444)
        print(tool("fsck.fat", "-n", vol).decode().replace(str(vol), "esp.fat").strip())
        fat = vol.read_bytes()
        raw = bytearray(SECTORS * B)
        gpt(raw, fat)
        with disk.open("xb") as out:
            out.write(raw)
        disk.chmod(0o444)
        meta = regular(disk, SECTORS * B)
        require(stat.S_IMODE(meta.st_mode) == 0o444 and meta.st_nlink == 1, "disk mode/link")
        original = sha256(raw).hexdigest()
        del raw
        saved = disk.read_bytes()
        verify(saved, fat)
        image = f"{disk}@@{FIRST * B}"
        rows = tool("mdir", "-i", image, "-b", "-s", "::/").decode().splitlines()
        require(sorted(r.rstrip("/") for r in rows) ==
                ["::/EFI", "::/EFI/BOOT", "::/EFI/BOOT/BOOTX64.EFI"], "directory contents")
        copied = tool("mcopy", "-i", image, "::/EFI/BOOT/BOOTX64.EFI", "-")
        require(copied == pe, "EFI readback")
        require(original == sha256(saved).hexdigest() == sha256(disk.read_bytes()).hexdigest(),
                "disk hash changed")
        print(f"ESP LBA {FIRST}..{END} sha256 {sha256(fat).hexdigest()}")
        print("EFI/BOOT/BOOTX64.EFI only; readback sha256", sha256(copied).hexdigest())
        print("single regular raw file, mode 0444, bytes", len(saved), "sha256", original)
    require(list(root.iterdir()) == [disk], "unexpected sibling")
    print("PASS host fixture only; not a guest boot; temporary file:", disk)


if __name__ == "__main__":
    prepare()
