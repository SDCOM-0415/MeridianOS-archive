#!/usr/bin/env python3
"""Exercise a live optical boot and independently boot the freshly installed disk."""
import argparse, hashlib, os, shutil, struct, subprocess, time, zlib
from pathlib import Path

from PIL import Image
from scripts.qemu import QMP, check_screen, expect, ovmf_files, qmp_command

MARKER = b"MERIDIAN_INSTALL_TARGET_V1"
SECTOR = 512
MARKER_LBA = 34
SIZE = 64 * 1024 * 1024

def make_disk(path):
    with path.open("xb") as f:
        f.truncate(SIZE)
        f.seek(MARKER_LBA * SECTOR)
        f.write(MARKER)

def inspect_layout(path, mode):
    with path.open("rb") as f:
        def sector(lba):
            f.seek(lba * SECTOR)
            return f.read(SECTOR)
        first = sector(0)
        assert first[510:512] == b"\x55\xaa"
        parts = first[446:510]
        if mode == "uefi":
            assert parts[0] == 0 and parts[4] == 0xee and not any(parts[16:])
            count = SIZE // SECTOR
            for lba, other in ((1, count - 1), (count - 1, 1)):
                hdr = sector(lba)
                assert hdr[:8] == b"EFI PART"
                size, crc = struct.unpack_from("<II", hdr, 12)
                assert 92 <= size <= 512
                assert zlib.crc32(hdr[:16] + b"\0"*4 + hdr[20:size]) == crc
                assert struct.unpack_from("<QQ", hdr, 24) == (lba, other)
                table, n, entry_size, writable_crc = struct.unpack_from("<QIII", hdr, 72)
                assert 1 <= n <= 128 and entry_size == 128
                f.seek(table * SECTOR)
                entries = f.read(n * entry_size)
                assert zlib.crc32(entries) == writable_crc
                assert entries[:16].hex() == "28732ac11ff8d211ba4b00a0c93ec93b"  # GPT ESP
                assert not any(entries[128:])
            partition = struct.unpack_from("<Q", entries, 32)[0]
        else:
            assert parts[0] == 0x80 and parts[4] in (1, 4, 6, 0xb, 0xc, 0xe)
            assert not any(parts[16:]) and sector(1)[:8] != b"EFI PART"
            partition = struct.unpack_from("<I", parts, 8)[0]
        assert partition > 0 and sector(partition)[510:512] == b"\x55\xaa"

class Guest:
    def __init__(self, out, name, mode, media, disk, readonly=False):
        self.out, self.name = out, name
        self.log = out / (name + "-com1.log")
        self.kernel = out / (name + "-com2.log")
        self.fifo = out / (name + ".fifo")
        self.offset = 0
        os.mkfifo(self.fifo, 0o600)
        self.console = self.fifo.open("r+b", buffering=0)
        self.errors = (out / (name + "-qemu.log")).open("wb")
        cmd = [os.environ.get("QEMU", "qemu-system-x86_64"), "-machine", "q35,accel=tcg",
               "-m", "256M", "-smp", "1", "-display", "none", "-nic", "none",
               "-monitor", "none", "-qmp", "stdio", "-boot", "strict=on",
               "-chardev", f"file,id=com,path={self.log},input-path={self.fifo}",
               "-serial", "chardev:com", "-serial", "file:" + str(self.kernel)]
        if mode == "uefi":
            code, vars_ = ovmf_files()
            copy = shutil.copyfile(vars_, out / (name + "-vars.fd"))
            cmd += ["-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                    "-drive", f"if=pflash,format=raw,unit=1,file={copy}"]
        if media:
            cmd += ["-drive", f"if=none,id=cd,format=raw,readonly=on,file={media}",
                    "-device", "ide-cd,bus=ide.1,drive=cd,bootindex=1"]
        if disk:
            cmd += ["-drive", f"if=none,id=testdisk,format=raw,file={disk}"
                             + (",readonly=on" if readonly else ""),
                    "-device", "virtio-blk-pci,drive=testdisk,disable-modern=off,"
                               "disable-legacy=off,vectors=0"
                               + ("" if media else ",bootindex=1")]
        (out / (name + "-launch.txt")).write_text(" ".join(cmd) + "\n")
        self.proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=self.errors)
        self.qmp = QMP(self.proc)
    def __enter__(self):
        try:
            assert self.qmp.read().get("QMP")
            qmp_command(self.qmp, "qmp_capabilities")
            assert not qmp_command(self.qmp, "query-kvm")["enabled"]
            self.await_text(r"TTY1 OS> ", 90)
            return self
        except BaseException:
            try: qmp_command(self.qmp, "screendump", {"filename": str(self.out / (self.name + "-failure.ppm"))})
            except Exception: pass
            self.__exit__()
            raise
    def __exit__(self, *_):
        if self.proc.poll() is None:
            self.proc.terminate()
            try: self.proc.wait(timeout=4)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=4)
        self.console.close()
        self.errors.close()
        self.fifo.unlink(missing_ok=True)
    def await_text(self, pattern, timeout=12):
        self.offset, _ = expect(self.log, self.proc, pattern, after=self.offset, timeout=timeout)
    def send(self, text):
        for n in text.encode():
            self.console.write(bytes([n]))
            time.sleep(0.006)
    def command(self, text, pattern, prompt=r"TTY1 OS> ", timeout=12):
        self.send(text + "\r")
        self.await_text(pattern, timeout)
        self.await_text(prompt)
    def shot(self, label):
        img = self.out / (self.name + "-" + label + ".ppm")
        qmp_command(self.qmp, "screendump", {"filename": str(img)})
        dims = check_screen(img)
        with Image.open(img) as pixels:
            png = img.with_suffix(".png")
            pixels.save(png, optimize=True)
            with Image.open(png) as out:
                assert out.tobytes() == pixels.tobytes()
        img.unlink()
        return dims

def exercise(guest, firmware, mode, disk):
    guest.command("help", r"Files: ls cd pwd cat write mkdir rm cp mv touch edit")
    guest.command("version", "Meridian OS development")
    guest.command("uptime", r"[0-9]+:[0-5][0-9]:[0-5][0-9]")
    guest.command("date", r"20[0-9]{2}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2} \(RTC\)")
    guest.command("uname", "Meridian OS x86_64")
    guest.command("whoami", "kernel-shell")
    guest.command("hostname", "meridian")
    guest.command("env", "LANG=en")
    guest.command("ps", r"THREAD console[^\n]*")
    guest.command("free", r"KiB total=[0-9]+ used=[0-9]+ free=[0-9]+")
    guest.command("df", r"ramfs|RAMFS")
    guest.command("mkdir tmp", r"\n")
    guest.command("cd tmp", r"\n")
    guest.command("pwd", r"\n/tmp\n")
    guest.command("write alpha hello world", r"\n")
    guest.command("cp alpha beta", r"\n")
    guest.command("mv beta renamed", r"\n")
    guest.command("touch empty", r"\n")
    guest.command("ls", r"(?s:alpha.*renamed.*empty|alpha.*empty.*renamed)")
    guest.command("edit renamed", r"\n", prompt="edit> ")
    guest.command(":clear", r"\n", prompt="edit> ")
    guest.command("edited line", r"\n", prompt="edit> ")
    guest.command(":wq", r"\n")
    guest.command("cat renamed", r"\nedited line\n")
    guest.command("rm alpha", r"\n")
    guest.command("history", r"History \(this terminal\):")
    guest.command("clear", r"\x1b\[2J\x1b\[H")
    guest.command("lang zh-CN", r"\n")
    guest.command("env", "LANG=zh-CN")
    guest.command("help", r"ls cd pwd")
    guest.shot("zh-CN")
    guest.command("lang zh-TW", r"\n")
    guest.command("env", "LANG=zh-TW")
    guest.command("help", r"ls cd pwd")
    guest.shot("zh-TW")
    guest.command("lang en", r"\n")
    guest.command("install", "Available target: vd0")
    original = digest(disk)
    guest.command(f"install vd0 {mode}", "Type ERASE vd0")
    guest.command("no", "Installation cancelled")
    assert digest(disk) == original
    guest.command(f"install vd0 {mode}", "Type ERASE vd0")
    guest.command("ERASE vd0", r"Installation complete\.", timeout=120)
    guest.shot("install-complete")
    print(f"{firmware} optical / {mode} installation: completed", flush=True)

def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def main():
    p = argparse.ArgumentParser()
    p.add_argument("--iso", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--mode", choices=("legacy", "uefi", "both"), default="both")
    p.add_argument("--minimal", action="store_true")
    opts = p.parse_args()
    out, iso = opts.out.resolve(), opts.iso.resolve()
    out.mkdir(parents=True, exist_ok=True)
    for mode in (("legacy", "uefi") if opts.mode == "both" else (opts.mode,)):
        fw = "bios" if mode == "legacy" else "uefi"
        if opts.minimal:
            with Guest(out, fw + "-minimal", fw, iso, None) as guest:
                guest.command("help", r"Terminal: tty echo raw")
                for absent in ("install", "ls", "lang", "version"):
                    guest.command(absent, r"Unknown command")
                guest.command("tty", r"TTY1 canonical echo=on intr=on")
                guest.shot("shell")
            print(f"{fw} minimal optical boot and four absent modules: PASS", flush=True)
            continue
        disk = out / (mode + "-disposable.img")
        make_disk(disk)
        with Guest(out, fw + "-live", fw, iso, disk) as guest:
            exercise(guest, fw, mode, disk)
        inspect_layout(disk, mode)
        with Guest(out, fw + "-installed", fw, None, disk) as installed:
            installed.command("help", r"Files: ls cd pwd cat write mkdir rm cp mv touch edit")
            installed.command("lang zh-TW", r"\n")
            installed.command("env", "LANG=zh-TW")
            installed.shot("first-boot")
            installed.send("reboot\r")
            installed.await_text(r"\nMeridian OS \| TTY1", 90)
            installed.await_text(r"TTY1 OS> ")
            installed.command("env", "LANG=zh-TW")
            installed.shot("language-after-reboot")
            installed.send("shutdown\r")
            assert installed.proc.wait(timeout=12) == 0
        with Guest(out, fw + "-installed-cold", fw, None, disk) as cold:
            cold.command("env", "LANG=zh-TW")
        print(f"{mode} partition layout / disk-only boot / reboot / shutdown / locale cold boot: PASS", flush=True)

if __name__ == "__main__":
    main()
