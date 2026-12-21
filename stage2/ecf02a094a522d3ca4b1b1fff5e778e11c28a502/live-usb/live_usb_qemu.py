#!/usr/bin/env python3
"""Exercise Live USB on q35/TCG with no optical or real host devices.

Requires the main repository's pinned archive tools on PYTHONPATH, plus
QEMU, SeaBIOS, OVMF and Pillow. Only the Live USB image is supplied by the
caller; any guest-writable devices are generated files under a fresh temp dir.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import struct
import sys
import subprocess
import tempfile
import time
import zlib

from PIL import Image
from scripts.qemu import QMP, check_screen, expect, ovmf_files, press, qmp_command, type_keys

SECTOR = 512
IMAGE_SIZE = 128 * 1024 * 1024
PART_LENGTH = 126976
DISK_MARKER_LBA = 34
DISK_MARKER = b"MERIDIAN_INSTALL_DATA_TARGET_V1"
P1, P2 = "TTY1 OS> ", "TTY2 OS> "
NO_TARGET = r"No eligible install target\..*"
USB_CONTROLLERS = {
    "xhci": ("qemu-xhci", "xhci"),
    "ehci": ("ich9-usb-ehci1", "ehci"),
}


def image_hash(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def make_disk(path, marked):
    with path.open("xb") as f:
        f.truncate(IMAGE_SIZE)
        if marked:
            f.seek(SECTOR * DISK_MARKER_LBA)
            f.write(DISK_MARKER)


def check_disk(path, fw):
    def read(f, lba, count=1):
        f.seek(lba * SECTOR)
        return f.read(SECTOR * count)
    assert path.stat().st_size == IMAGE_SIZE
    with path.open("rb") as f:
        mbr = read(f, 0)
        parts = mbr[446:510]
        assert mbr[440:444] == b"MRDN" and mbr[510:] == b"\x55\xaa"
        assert read(f, DISK_MARKER_LBA) == DISK_MARKER.ljust(SECTOR, b"\x00")
        if fw == "bios":
            assert parts[0] == 0x80 and parts[4] == 0x0c and parts[20] == 0x0c
            assert not parts[16] and not any(parts[32:])
            assert struct.unpack_from("<II", parts, 8) == (2048, PART_LENGTH)
            assert struct.unpack_from("<II", parts, 24) == (133120, PART_LENGTH)
            assert read(f, 1)[:8] != b"EFI PART"
        else:
            nsectors = IMAGE_SIZE // SECTOR
            assert parts[0] == 0 and parts[4] == 0xee and not any(parts[16:])
            tables = []
            for gpt, table in ((1, 2), (nsectors - 1, nsectors - 33)):
                hdr = read(f, gpt)
                assert hdr[:8] == b"EFI PART"
                size, crc = struct.unpack_from("<II", hdr, 12)
                assert size == 92 and zlib.crc32(hdr[:16] + bytes(4) + hdr[20:size]) == crc
                assert struct.unpack_from("<QII", hdr, 72) == (table, 128, 128)
                entries = read(f, table, 32)
                assert zlib.crc32(entries) == struct.unpack_from("<I", hdr, 88)[0]
                assert entries[:16].hex() == "28732ac11ff8d211ba4b00a0c93ec93b"
                assert entries[128:144].hex() == "a2a0d0ebe5b9334487c068b6b72699c7"
                assert not any(entries[256:])
                assert struct.unpack_from("<QQ", entries, 32) == (2048, 2048 + PART_LENGTH - 1)
                assert struct.unpack_from("<QQ", entries, 160) == (133120, 133120 + PART_LENGTH - 1)
                tables.append(entries)
            assert tables[0] == tables[1]
        for lba in (2048, 133120):
            bpb = read(f, lba)
            assert bpb[82:90] == b"FAT32   " and bpb[510:] == b"\x55\xaa"
            assert bpb == read(f, lba + 6)


class Guest:
    def __init__(self, out, tmp, fw, name, usb, target, controller):
        self.fw, self.out, self.name = fw, out, f"{fw}-{name}"
        self.usb, self.target = usb, target
        paths = self.path
        self.offset = 0
        self.log, self.kernel = paths("-com1.log"), paths("-com2.log")
        self.fifo = tmp / (self.name + ".fifo")
        cmd = [os.environ.get("QEMU", "qemu-system-x86_64"), "-machine", "q35,accel=tcg",
               "-m", "256M", "-smp", "1", "-display", "none", "-nic", "none",
               "-monitor", "none", "-qmp", "stdio", "-boot", "strict=on",
               "-chardev", f"file,id=com,path={self.log},input-path={self.fifo}",
               "-serial", "chardev:com", "-serial", f"file:{self.kernel}"]
        if fw == "uefi":
            code, template = ovmf_files()
            variables = shutil.copyfile(template, tmp / (self.name + "-vars.fd"))
            cmd += ["-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                    "-drive", f"if=pflash,format=raw,unit=1,file={variables}"]
        if usb:
            model, bus = USB_CONTROLLERS[controller]
            cmd += ["-drive", f"if=none,id=liveusb,format=raw,readonly=on,file={usb}",
                    "-device", f"{model},id={bus}",
                    "-device", f"usb-storage,bus={bus}.0,drive=liveusb,removable=on,bootindex=1"]
        if target:
            # When USB is attached it is the only bootable device. The target
            # starts blank in either case; the bad USB test deliberately lists
            # a populated, disposable target as a lower-priority fallback.
            boot = ",bootindex=2" if name == "invalid-fallback" else ("" if usb else ",bootindex=1")
            assert target.parent == tmp and target.is_file()
            cmd += ["-drive", f"if=none,id=targetdisk,format=raw,file={target}",
                    "-device", "virtio-blk-pci,drive=targetdisk,disable-modern=off,"
                               f"disable-legacy=off,vectors=0{boot}"]
        assert not any("ide-cd" in arg or "cdrom=" in arg for arg in cmd)
        paths("-launch.txt").write_text(shlex.join(cmd) + "\n")
        os.mkfifo(self.fifo, 0o600)
        self.console = self.fifo.open("r+b", buffering=0)
        self.errors = paths("-qemu.log").open("wb")
        self.proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors)
        self.qmp = QMP(self.proc)

    def path(self, suffix):
        return self.out / (self.name + suffix)

    def __enter__(self):
        try:
            assert self.qmp.read().get("QMP")
            qmp_command(self.qmp, "qmp_capabilities")
            assert not qmp_command(self.qmp, "query-kvm")["enabled"]
            block = qmp_command(self.qmp, "query-block")
            self.path("-block.json").write_text(json.dumps(block, indent=2) + "\n")
            devices = {b.get("device"): b["inserted"] for b in block if "inserted" in b}
            assert set(devices).intersection({"liveusb", "targetdisk"}) == {
                name for name, present in (("liveusb", self.usb), ("targetdisk", self.target)) if present
            }
            assert all(b["type"] != "cdrom" for b in block), block
            if self.usb:
                assert devices["liveusb"]["ro"]
            if self.target:
                assert not devices["targetdisk"]["ro"]
            unbootable_bios = self.fw == "bios" and self.name.endswith("-invalid-fallback")
            try:
                self.await_text(re.escape(P1), 30 if unbootable_bios else 90)
            except RuntimeError:
                if not unbootable_bios or self.proc.poll() is not None:
                    raise
                # SeaBIOS may try only the first hard-disk-class device; in
                # that case capture firmware scanout, not a fake Shell pass.
                assert "Meridian OS" not in self.log.read_text(errors="replace")
                self.booted = False
                return self
            self.booted = True
            banner = self.log.read_text(errors="replace")
            assert re.search(r"Meridian OS \| x86-64", banner)
            assert ("BIOS: long mode handoff complete" if self.fw == "bios" else
                    "UEFI: ExitBootServices complete") in banner
            assert re.search(r"(GOP|VBE) [1-9]\d*x[1-9]\d* pitch=[1-9]\d*", banner)
            assert "PS/2 keyboard ready" in banner
            # COM2 is independently captured; it is not the command stream.
            expect(self.kernel, self.proc, r"TTY: virtual consoles ready count=2")
            return self
        except BaseException:
            self.__exit__(*sys.exc_info())
            raise

    def __exit__(self, exc, *_):
        if self.proc.poll() is None:
            if exc:
                try:
                    self.shot("failure", verify=False)
                except Exception as err:
                    print(f"{self.name}: QMP failure screenshot unavailable: {err}", flush=True)
            self.proc.terminate()
            try:
                self.proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=5)
        self.console.close()
        self.errors.close()
        self.fifo.unlink(missing_ok=True)

    def await_text(self, pattern, timeout=15):
        self.offset, _ = expect(self.log, self.proc, pattern, after=self.offset, timeout=timeout)

    def send(self, line):
        for b in (line + "\r").encode("ascii"):
            assert self.console.write(bytes([b])) == 1
            time.sleep(0.008)

    def command(self, text, pattern, keyboard=False, prompt=P1, timeout=15):
        start = self.offset
        if keyboard:
            type_keys(self.qmp, text + "\n")
        else:
            self.send(text)
        self.await_text(re.escape(prompt), timeout)
        fragment = self.log.read_text(errors="replace")[start:self.offset]
        assert fragment.startswith(text + "\n"), repr(fragment)
        body = fragment[len(text) + 1:-len(prompt)]
        assert re.fullmatch(pattern, body, flags=re.S), (text, repr(body), pattern)

    def shot(self, label, verify=True):
        raw = self.path("-" + label + ".ppm")
        qmp_command(self.qmp, "screendump", {"filename": str(raw)})
        dims = check_screen(raw) if verify else None
        with Image.open(raw) as pixels:
            png = raw.with_suffix(".png")
            pixels.save(png, optimize=True)
            with Image.open(png) as saved:
                assert saved.size == pixels.size and saved.tobytes() == pixels.tobytes()
        raw.unlink()
        print(f"{self.name} {label}: QMP screenshot {dims or '(firmware/unverified)'}", flush=True)

    def stop(self):
        if self.usb:
            stats = qmp_command(self.qmp, "query-blockstats")
            self.path("-blockstats.json").write_text(json.dumps(stats, indent=2) + "\n")
            entry = next(b for b in stats if b.get("device") == "liveusb")
            assert entry["stats"]["rd_bytes"] > 0 and entry["stats"]["wr_bytes"] == 0
        if self.booted:
            self.send("shutdown")
        else:
            qmp_command(self.qmp, "quit")
        assert self.proc.wait(timeout=15) == 0


def tty(g, live):
    g.command("tty", r"TTY1 canonical echo=on intr=on\n")
    g.command("help", r".*Files: ls cd pwd cat write.*", keyboard=True)
    g.shot("tty1")
    press(g.qmp, "alt", "f2")
    g.await_text(r"\[VT2\]\nTTY2 OS> ", timeout=15)
    g.command("tty", r"TTY2 canonical echo=on intr=on\n", keyboard=True, prompt=P2)
    g.command("env", r".*TTY=TTY2\n", prompt=P2)
    g.shot("tty2")
    press(g.qmp, "alt", "f1")
    g.await_text(r"\[VT1\]\nTTY1 OS> ", timeout=15)
    g.command("df", (r"RAMFS .*" if live else r"FAT32 DATA / .*"))


def test_firmware(out, tmp, fw, image, controller, boot_only):
    original = image_hash(image)
    with Guest(out, tmp, fw, "usb-only", image, None, controller) as g:
        if boot_only:
            g.command("tty", r"TTY1 canonical echo=on intr=on\n", keyboard=True)
            g.shot("tty1")
        else:
            tty(g, live=True)
            g.command("install", NO_TARGET)
        g.stop()
    print(f"{fw}: USB-only launch / console input / shutdown PASS", flush=True)
    assert image_hash(image) == original
    if boot_only:
        return

    unmarked = tmp / "unmarked.img"
    make_disk(unmarked, marked=False)
    h = image_hash(unmarked)
    with Guest(out, tmp, fw, "unmarked", image, unmarked, controller) as g:
        g.command("install", NO_TARGET)
        g.command("install vd0 " + ("uefi" if fw == "uefi" else "legacy"), NO_TARGET)
        g.shot("refused")
        g.stop()
    assert image_hash(unmarked) == h
    print(f"{fw}: unmarked target refused / entire disk unchanged PASS", flush=True)

    target = tmp / "marked.img"
    make_disk(target, marked=True)
    before = image_hash(target)
    mode = "uefi" if fw == "uefi" else "legacy"
    with Guest(out, tmp, fw, "install", image, target, controller) as g:
        g.command("install", r"Available target: vd0 .*")
        g.command("install vd0 " + mode, r".*Type ERASE vd0.*")
        g.command("no", r"Installation cancelled\.\n")
        assert image_hash(target) == before
        g.command("install vd0 " + mode, r".*Type ERASE vd0.*")
        g.command("ERASE vd0", r"Install progress: 0%.*100%\nInstallation complete\..*", timeout=120)
        g.shot("complete")
        g.stop()
    check_disk(target, fw)
    stamped = image_hash(target)
    assert stamped != before
    print(f"{fw}: marked target installed / {mode} partition table and volumes verified PASS", flush=True)

    with Guest(out, tmp, fw, "disk-only", None, target, controller) as g:
        g.command("tty", r"TTY1 canonical echo=on intr=on\n", keyboard=True)
        g.command("df", r"FAT32 DATA / .*")
        g.command("install", NO_TARGET)
        g.shot("installed")
        g.stop()
    assert image_hash(target) == stamped
    print(f"{fw}: cold boot from only the installed disk / no USB or CD PASS", flush=True)

    invalid = tmp / "invalid-usb.img"
    make_disk(invalid, marked=False)
    initial = image_hash(invalid)
    with Guest(out, tmp, fw, "invalid-fallback", invalid, target, controller) as g:
        booted = g.booted
        if booted:
            g.command("df", r"FAT32 DATA / .*")
            g.command("install", NO_TARGET)
            g.shot("disk-fallback")
        else:
            g.shot("firmware-no-boot", verify=False)
        g.stop()
    assert image_hash(invalid) == initial and image_hash(target) == stamped
    assert image_hash(image) == original
    if booted:
        print(f"{fw}: blank USB ignored; booted marked installed disk without writes PASS", flush=True)
    else:
        print(f"{fw}: blank USB was read but no Shell; inspect firmware screenshot. "
              "Both disks remained unchanged. No automatic fallback claimed.", flush=True)


def main():
    if not __debug__:
        raise SystemExit("Assertions must be enabled")
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--image", type=Path, required=True, help="Live USB regular-file image")
    p.add_argument("--out", type=Path, required=True, help="new directory for evidence")
    p.add_argument("--firmware", choices=("bios", "uefi", "both"), default="both")
    p.add_argument("--controller", choices=tuple(USB_CONTROLLERS), default="xhci")
    p.add_argument("--boot-only", action="store_true", help="fixture-only basic USB startup check")
    a = p.parse_args()
    image, out = a.image.resolve(strict=True), a.out.resolve()
    if not image.is_file() or "," in str(image) or "," in str(out):
        p.error("USB image must be a regular file; QEMU paths must not contain commas")
    out.mkdir(parents=True, exist_ok=False)
    print(f"USB input {image.stat().st_size} bytes SHA256={image_hash(image)}", flush=True)
    for fw in (("bios", "uefi") if a.firmware == "both" else (a.firmware,)):
        with tempfile.TemporaryDirectory(prefix="meridian-usb-") as tmp:
            test_firmware(out, Path(tmp), fw, image, a.controller, a.boot_only)


if __name__ == "__main__":
    main()
