"""Exercise both kernel TTY sessions under repeatable guest I/O and thread load."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

import qemu
import virtio_test_image


def exercise(stream, uart, serial, process, offset, seconds):
    def exchange(data, *patterns):
        nonlocal offset
        uart.write(data)
        for pattern in patterns:
            offset, groups = qemu.expect(serial, process, pattern, after=offset)
        return groups

    # A UART transcript can end mid-write. Match the newline, not a partial number.
    memory_pattern = r"MEM total_pages=(\d+) free_pages=(\d+) cr3=(0x[0-9a-f]+)\n"
    # Exact answers on both VTs: the two partial commands deliberately span
    # switches, then resume through the same UART without retransmitting.
    baseline = exchange(b"mem\r\n", memory_pattern)
    first_tick, = exchange(b"ticks\r\n", r"TICKS ([1-9]\d*)\n")
    last_tick = int(first_tick)
    start = time.monotonic()
    rounds = disks = 0
    while rounds < 32 or time.monotonic() - start < seconds:
        exchange(b"me\x1d2", r"\[VT2\]\n(?:[\s\S]*?\n)?TTY2 OS> ")
        exchange(b"tix\x7fc", "tix\b \bc")
        exchange(b"\x1d1", r"\[VT1\]\nTTY1 OS> me")
        memory = exchange(b"m\r\n", memory_pattern)
        assert memory == baseline, f"physical page counters drifted: {baseline} -> {memory}"
        exchange(b"\x1d2", r"\[VT2\]\nTTY2 OS> tic")
        tick, = exchange(b"ks\r\n", r"ks\nTICKS ([1-9]\d*)\nTTY2 OS> ")
        assert int(tick) > last_tick, "guest timer did not advance"
        last_tick = int(tick)

        # Exceed the 127-byte edit buffer. The entire line must be rejected,
        # not accepted as a truncated command; the next prompt must recover.
        exchange(b"x" * 192 + b"\r\n", "x{127}\nInput too long. Line discarded.\nTTY2 OS> ")
        exchange(b"cancel\x03", r"cancel\^C\nInterrupted\nTTY2 OS> ")
        exchange(b"raw\r\n\x1d", r"RAW byte=0x1d\nTTY2 OS> ")
        exchange(b"\x1d1", r"\[VT1\]\nTTY1 OS> ")

        exchange(b"sched\r\n", r"SCHED trace=ABABAB reclaimed=2 idle=[1-9]\d* ticks=[1-9]\d*",
                 r"SCHED demo PASS\nTTY1 OS> ")
        rounds += 1
        exchange(b"threads\r\n", rf"SCHED cooperative reclaimed={2 * rounds}\nTTY1 OS> ")
        if rounds % 16 == 0:
            before = qemu.disk_stats(stream)
            exchange(b"disk\r\n", r"VIRTIO-BLK: PASS lba=2 bytes=512 write/read/compare/restore\nTTY1 OS> ")
            after = qemu.disk_stats(stream)
            size = virtio_test_image.SECTOR_SIZE
            assert tuple(b - a for a, b in zip(before, after)) == (4 * size, 2 * size), "disk traffic drifted"
            disks += 1

    total, free, root = baseline
    print(f"PASS: {time.monotonic() - start:.2f}s, rounds={rounds}, VT switches={4 * rounds}, "
          f"overlong lines={rounds}, cancelled lines={rounds}, raw reads={rounds}, "
          f"threads reclaimed={2 * rounds}, disk round-trips={disks}, "
          f"total pages={total}, free pages={free}, CR3={root}, "
          f"elapsed PIT ticks={last_tick - int(first_tick)}", flush=True)


def run(build, firmware, seconds):
    prefix = build / f"tty-stress-{firmware}"
    serial = prefix.with_suffix(".serial.log")
    kernel = prefix.with_suffix(".kernel.log")
    screen = prefix.with_suffix(".screen.ppm")
    serial.write_text("")
    kernel.write_text("")
    screen.unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(prefix="meridian-tty-") as temp:
        temp = Path(temp)
        accelerator, reason = qemu.choose_accelerator()
        cmd = qemu.arguments(build, temp, accelerator, firmware)
        fifo = temp / "serial-in"
        os.mkfifo(fifo, 0o600)
        cmd += ["-display", "none", "-chardev", f"file,id=tty,path={serial},input-path={fifo}",
                "-serial", "chardev:tty", "-serial", f"file:{kernel}", "-qmp", "stdio"]
        print(f"Firmware={firmware}, accelerator={accelerator} ({reason}), duration>={seconds}s", flush=True)
        with fifo.open("r+b", buffering=0) as uart, prefix.with_suffix(".stderr.log").open("wb") as err, \
                subprocess.Popen(cmd, stderr=err, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as process:
            try:
                stream = qemu.QMP(process)
                if "QMP" not in stream.read():
                    raise RuntimeError("Missing QMP greeting")
                qemu.qmp_command(stream, "qmp_capabilities")
                actual = "kvm" if qemu.qmp_command(stream, "query-kvm")["enabled"] else "tcg"
                if actual != accelerator:
                    raise RuntimeError(f"Accelerator mismatch: expected {accelerator}, got {actual}")
                offset, dimensions, _ = qemu.expect_boot(serial, process, firmware)
                exercise(stream, uart, serial, process, offset, seconds)
                qemu.qmp_command(stream, "screendump", {"filename": str(screen)})
                assert qemu.check_screen(screen) == dimensions, "unexpected scanout dimensions"
                qemu.verify_channels(serial, kernel)
                diag = kernel.read_text(errors="replace")
                assert qemu.KERNEL_READY in diag, "missing diagnostic channel"
                assert not re.search(r"EXCEPTION vector=|PANIC:", diag), "guest fault"
            finally:
                if process.poll() is None:
                    process.terminate()
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait()
        qemu.checked_test_image(temp / qemu.TEST_DISK)
        print("PASS: scanout, diagnostic channel and byte-identical disposable disk verified", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", default="build", type=Path)
    parser.add_argument("--firmware", choices=qemu.BOOT_PATHS, required=True)
    parser.add_argument("--seconds", type=int, default=180)
    args = parser.parse_args()
    if not __debug__:
        parser.error("run without Python optimizations so stress assertions stay enabled")
    if args.seconds < 1:
        parser.error("--seconds must be positive")
    run(args.build.resolve(), args.firmware, args.seconds)


if __name__ == "__main__":
    main()
