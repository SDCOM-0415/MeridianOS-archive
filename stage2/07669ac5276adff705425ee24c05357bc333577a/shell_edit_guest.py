#!/usr/bin/env python3
"""QEMU guest regression: real PS/2 and COM1, both firmware and file providers."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
from PIL import Image

p = argparse.ArgumentParser()
p.add_argument("--build", type=Path, required=True)
p.add_argument("--tools", type=Path, required=True)
p.add_argument("--out", type=Path, required=True)
p.add_argument("--firmware", choices=["uefi", "bios"], required=True)
p.add_argument("--fat32", action="store_true")
p.add_argument("--no-disk", action="store_true")
p.add_argument("--wizard", action="store_true")
opt = p.parse_args()
out = opt.out.resolve()
out.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(opt.tools.resolve() / "scripts"))
import qemu as q
build = opt.build.resolve()
version = r"\nMeridian OS [^\n]* \(TTY ABI v1\)\n"
serial_keys = dict(tab=b"\t", ret=b"\r", up=b"\x1b[A", down=b"\x1b[B",
                   left=b"\x1b[D", right=b"\x1b[C", home=b"\x1b[H",
                   end=b"\x1b[F", delete=b"\x1b[3~", backspace=b"\x7f",
                   cancel=b"\x03", vt1=b"\x1d1", vt2=b"\x1d2")
kbd_chars = {" ": "spc", "/": "slash", ".": "dot", "-": "minus", ">": "shift+dot"}

class Guest:
    def __init__(self, work, prefix, mode):
        self.work = work
        self.prefix = prefix
        self.mode = mode
        self.log = out / (prefix + "-com1.log")
        self.kernel = out / (prefix + "-com2.log")
        self.log.write_text("")
        self.kernel.write_text("")
        self.i = 0
        self.fifo = work / (prefix + "-fifo")
        os.mkfifo(self.fifo, 0o600)
        self.uart = self.fifo.open("r+b", buffering=0)
        self.errors = (out / (prefix + "-stderr.log")).open("wb")
        accelerator, why = q.choose_accelerator()
        if mode == "ramfs":
            cmd = q.arguments(build, work, accelerator, opt.firmware)
        else:
            cmd = [os.environ.get("QEMU", "qemu-system-x86_64"),
                   "-machine", f"q35,accel={accelerator}", "-m", "256M", "-smp", "1",
                   "-nic", "none", "-monitor", "none", "-boot", "strict=on"]
            if opt.firmware == "uefi":
                code, variables = q.ovmf_files()
                copy = shutil.copyfile(variables, work / (prefix + "-vars.fd"))
                cmd += ["-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
                        "-drive", f"if=pflash,format=raw,unit=1,file={copy}"]
            if mode in ("install", "no-disk"):
                cmd += ["-drive", f"if=none,id=cd,format=raw,media=cdrom,readonly=on,file={build}/MeridianOS-x86_64.iso",
                        "-device", "ide-cd,bus=ide.1,drive=cd,bootindex=1"]
            if mode == "install" and opt.wizard:
                cmd += ["-drive", f"if=none,id=other,format=raw,file={work}/other.img",
                        "-device", "virtio-blk-pci,drive=other,disable-modern=off,disable-legacy=off,vectors=0"]
            if mode != "no-disk":
                cmd += ["-drive", f"if=none,id=target,format=raw,file={work}/target.img",
                        "-device", ("virtio-blk-pci,drive=target,disable-modern=off,disable-legacy=off,vectors=0"
                                    + (",bootindex=1" if mode == "installed" else ""))]
        cmd += ["-qmp", "stdio", "-display", "none",
                "-chardev", f"file,id=com,path={self.log},input-path={self.fifo}",
                "-serial", "chardev:com", "-serial", f"file:{self.kernel}"]
        (out / (prefix + "-launch.log")).write_text(why + "\n" + shlex.join(cmd) + "\n")
        self.accelerator = accelerator
        self.proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors)
        self.qmp = q.QMP(self.proc)

    def __enter__(self):
        try:
            assert "QMP" in self.qmp.read()
            q.qmp_command(self.qmp, "qmp_capabilities")
            enabled = q.qmp_command(self.qmp, "query-kvm")["enabled"]
            assert self.accelerator == ("kvm" if enabled else "tcg")
            handoff, display = q.BOOT_PATHS[opt.firmware]
            self.expect(handoff, 90)
            self.dims = tuple(map(int, self.expect(rf"{display} (\d+)x(\d+)")))
            if self.mode == "installed":
                self.expect(r"Files: FAT32 DATA \(persistent\)")
            else:
                self.expect(r"Files: RAMFS \(lost on reboot\)")
            self.expect("TTY1 OS> ")
            print(self.prefix, "booted", self.accelerator, self.dims, flush=True)
            return self
        except BaseException:
            self.__exit__(*sys.exc_info())
            raise

    def __exit__(self, typ, *_):
        if typ:
            print(self.log.read_text(errors="replace")[-6000:], file=sys.stderr, flush=True)
            try:
                self.screenshot("failure")
            except Exception:
                pass
        if self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=4)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=4)
        self.uart.close()
        self.errors.close()

    def expect(self, pattern, timeout=12):
        self.i, groups = q.expect(self.log, self.proc, pattern, after=self.i, timeout=timeout)
        return groups

    def send(self, source, *parts):
        for part in parts:
            if isinstance(part, tuple):
                for name in part:
                    if source == "serial":
                        self.uart.write(serial_keys[name])
                        time.sleep(.018)
                    elif name == "cancel":
                        q.press(self.qmp, "ctrl", "c")
                    elif name.startswith("vt"):
                        q.press(self.qmp, "alt", "f" + name[-1])
                    else:
                        q.press(self.qmp, name)
                continue
            if source == "serial":
                for byte in part.encode("ascii"):
                    self.uart.write(bytes((byte,)))
                    time.sleep(.007)
            else:
                for char in part:
                    if "A" <= char <= "Z":
                        q.press(self.qmp, "shift", char.lower())
                    else:
                        q.press(self.qmp, *kbd_chars.get(char, char).split("+"))

    def run(self, source, *parts, want=None, tty=1, timeout=12):
        self.send(source, *parts, ("ret",))
        if want:
            self.expect(want, timeout)
        self.expect(fr"TTY{tty} OS> ", timeout)

    def screenshot(self, name):
        time.sleep(.15)
        ppm = self.work / "screendump.ppm"
        q.qmp_command(self.qmp, "screendump", {"filename": str(ppm)})
        assert q.check_screen(ppm) == self.dims
        with Image.open(ppm) as image:
            image.save(out / f"{self.prefix}-{name}.png", optimize=True)
        ppm.unlink()
        return out / f"{self.prefix}-{name}.png"

def exercise(g, source):
    # Same scripted interactions through real PS/2 scan codes or COM1 bytes.
    g.run(source, "clear", want=r"\x1b\[2J\x1b\[H")
    g.run(source, "ver", ("tab",), want=version)
    g.send(source, "c", ("tab",))
    g.expect(r"(?s)(?:cat.{0,140}clear|clear.{0,140}cat)")
    g.screenshot("command-candidates")
    g.send(source, ("cancel",))
    g.expect(r"\nInterrupted\nTTY1 OS> ")
    g.run(source, "touch STONE.TXT")
    g.run(source, "touch STORM.TXT")
    g.run(source, "write ALPHA.TXT walnut-marker")
    g.run(source, "mkdir LAB")
    g.run(source, "write LAB/NOTE.TXT inner-marker")
    g.run(source, "cat ALP", ("tab",), want=r"\nwalnut-marker\n")
    g.send(source, "cat ST", ("tab",))
    g.expect(r"(?s)(?:STONE.TXT.{0,140}STORM.TXT|STORM.TXT.{0,140}STONE.TXT)")
    g.screenshot("file-candidates")
    g.send(source, ("cancel",))
    g.expect(r"\nInterrupted\nTTY1 OS> ")
    g.run(source, "cd LA", ("tab",))
    g.run(source, "pwd", want=r"\n/LAB\n")
    g.run(source, "cat NO", ("tab",), want=r"\ninner-marker\n")
    g.run(source, "cd /")
    g.run(source, "cat /LAB/NO", ("tab",), want=r"\ninner-marker\n")
    if g.mode == "installed":
        g.run(source, "cat /lab/no", ("tab",), want=r"\ninner-marker\n")
    g.run(source, "ca /LAB/NOTE.TXT", ("home", "right", "right", "tab"),
          want=r"\ninner-marker\n")
    g.run(source, "write WORDS.TXT STO", ("tab",), " text")
    g.run(source, "cat WORDS.TXT", want=r"\nSTO text\n")

    g.run(source, "hostname", want=r"\nmeridian\n")
    g.run(source, "whoami", want=r"\nkernel-shell\n")
    g.run(source, ("up", "up"), want=r"\nmeridian\n")
    g.run(source, "cat APHA.TXT", ("home",) + ("right",) * 5,
          ("up", "up", "down", "down"), "L", want=r"\nwalnut-marker\n")
    g.run(source, "at ALPHA.TXT", ("home",), "c", ("end",), want=r"\nwalnut-marker\n")
    g.run(source, "cat APHA.TXT", ("end",) + ("left",) * 7, "L", want=r"\nwalnut-marker\n")
    g.run(source, "cat AALPHA.TXT", ("home",) + ("right",) * 4, ("delete",), want=r"\nwalnut-marker\n")
    g.run(source, "cat AALPHA.TXT", ("home",) + ("right",) * 5, ("backspace",), want=r"\nwalnut-marker\n")

    # Editing history must not affect another VT or lose the draft/caret.
    g.send(source, "cat APHA.TXT", ("home",) + ("right",) * 5, ("up",))
    g.expect(r"LPHA\.TXT")
    before = g.screenshot("history-recalled")
    g.send(source, ("vt2",))
    g.expect(r"\[VT2\]\nTTY2 OS> ")
    g.run(source, "echo on", tty=2)
    g.send(source, ("vt1",))
    g.expect(r"\[VT1\]\nTTY1 OS> cat ALPHA\.TXT")
    restored = g.screenshot("history-vt-restored")
    assert restored.read_bytes() == before.read_bytes(), "VT switch changed the recalled line pixels"
    g.send(source, ("down",), "L", ("ret",))
    g.expect(r"\nwalnut-marker\nTTY1 OS> ")
    g.run(source, "history", want=r"History \(this terminal\):")
    g.screenshot("history-and-edit")

    # The wrapped tail must survive new insertions with the caret at the start.
    long = "x" * 97
    g.run(source, "rite WRAP.TXT " + long, ("home",), "w")
    g.run(source, "cat WRAP.TXT", want=rf"\n{long}\n")
    if source == "serial":
        # SS3 in application-cursor mode plus split CSI.
        g.run(source, "whoami", want=r"\nkernel-shell\n")
        g.uart.write(b"\x1bO")
        time.sleep(.02)
        g.uart.write(b"A")
        g.run(source, want=r"\nkernel-shell\n")
        g.send(source, "version")
        g.uart.write(b"\x1b[")
        time.sleep(.02)
        g.send(source, ("ret",))
        g.expect(r"\nInvalid command input\.\nTTY1 OS> ")
        g.run(source, "version", want=version)
        g.send(source, "raw", ("ret",))
        g.expect(r"RAW ready: type one byte\n")
        g.uart.write(b"\x1b")
        g.expect(r"RAW byte=0x1b\nTTY1 OS> ")
    print(f"PASS {g.prefix}: commands, path candidates, traversal, history draft/caret, cursor keys, VT isolation, wrapped line", flush=True)

def checksum(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def choose(guest, mode):
    guest.send("serial", "install", ("ret",))
    guest.expect(r"(?m)^1\) vd0[^\n]*64 MiB[^\n]*Virtio block")
    guest.expect(r"(?m)^2\) vd1[^\n]*128 MiB[^\n]*Virtio block")
    guest.expect(r"Select a disk number")
    guest.screenshot("wizard-disk-list")
    guest.send("serial", "2", ("ret",))
    guest.expect(r"Select boot mode")
    guest.send("serial", "2" if mode == "uefi" else "1", ("ret",))
    guest.expect(r"All data on vd1")
    guest.expect(r"Type yes to continue")
    guest.send("serial", "yes", ("ret",))
    guest.expect(r"Type ERASE vd1 to confirm")
    guest.screenshot("wizard-final-confirmation")

def wizard(guest, mode, target, other):
    before, other_before = checksum(target), checksum(other)
    choose(guest, mode)
    guest.run("serial", "ERASE vd0", want=r"Installation cancelled")
    assert (checksum(target), checksum(other)) == (before, other_before)
    choose(guest, mode)
    guest.send("serial", ("cancel",))
    guest.expect(r"TTY1 OS> ")
    assert (checksum(target), checksum(other)) == (before, other_before)
    choose(guest, mode)
    guest.run("serial", "ERASE vd1", ("tab",), want=r"Invalid command input\.")
    assert (checksum(target), checksum(other)) == (before, other_before)
    choose(guest, mode)
    guest.send("serial", "ERASE vd1", ("ret",))
    guest.expect(r"Install progress")
    guest.expect(r"Installation complete\.", 150)
    guest.expect(r"TTY1 OS> ")
    guest.screenshot("wizard-complete")
    assert checksum(target) != before and checksum(other) == other_before
    print("PASS two unmarked disks: wrong disk confirmation, Ctrl+C and a trailing Tab preserved both; selected target only was changed", flush=True)

with tempfile.TemporaryDirectory() as temp:
    work = Path(temp)
    if opt.no_disk:
        with Guest(work, opt.firmware+"-no-disk", "no-disk") as guest:
            if opt.wizard:
                guest.run("serial", "install", want=r"No disk detected\. Connect a supported disk and reboot\.")
            guest.run("serial", "disk", want=r"No disk available for this check\. No data was written\.\nFiles: RAMFS \(lost on reboot\)\.")
            guest.run("serial", "lang zh-CN")
            guest.run("serial", "disk", want=r"没有可检查的磁盘，未写入数据。")
            if opt.wizard:
                guest.run("serial", "install", want=r"未检测到磁盘。请连接受支持的磁盘再重新启动。")
            guest.run("serial", "lang zh-TW")
            guest.run("serial", "disk", want=r"無可檢查的磁碟，未寫入資料。")
            if opt.wizard:
                guest.run("serial", "install", want=r"未偵測到磁碟。請連接受支援的磁碟並重新啟動。")
            guest.screenshot("friendly-disk-status")
        print(f"PASS {opt.firmware} disk with no attached virtio: friendly RAMFS status in three languages")
        sys.exit(0)
    if opt.fat32:
        target, other = work / "target.img", work / "other.img"
        with target.open("xb") as disk:
            disk.truncate(128 * 1024 * 1024)
            if not opt.wizard:
                disk.seek(34 * 512)
                disk.write(b"MERIDIAN_INSTALL_DATA_TARGET_V1")
        if opt.wizard:
            with other.open("xb") as disk:
                disk.truncate(64 * 1024 * 1024)
        mode = "uefi" if opt.firmware == "uefi" else "legacy"
        with Guest(work, opt.firmware+"-install", "install") as guest:
            if opt.wizard:
                wizard(guest, mode, target, other)
            else:
                guest.run("serial", f"install vd0 {mode}", want=r"Type ERASE vd0")
                guest.run("serial", "ERASE vd0", want=r"Installation complete\.", timeout=150)
        with target.open("rb") as disk:
            boot = disk.read(512)
            gpt = disk.read(8)
            assert boot[510:] == b"\x55\xaa"
            if mode == "uefi":
                assert boot[450] == 0xee and gpt == b"EFI PART"
            else:
                assert boot[446] == 0x80 and gpt != b"EFI PART"
    # Use different clean media for each run. FAT32 optional cold boot uses the
    # installed disk once; RAMFS boots fresh without persistent test state.
    for source in (("serial",) if opt.fat32 else ("serial", "ps2")):
        run_dir = work / source
        run_dir.mkdir()
        if opt.fat32:
            (run_dir / "target.img").symlink_to(work / "target.img")
        with Guest(run_dir, f"{opt.firmware}-{'fat32' if opt.fat32 else 'ramfs'}-{source}",
                   "installed" if opt.fat32 else "ramfs") as guest:
            exercise(guest, source)
