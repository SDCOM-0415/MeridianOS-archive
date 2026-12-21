"""Run from a fresh directory with the diagnostic shell_qemu.py on PYTHONPATH."""
import hashlib, pathlib, sys, tempfile, os
from shell_qemu import Guest, make_disk

def digest(path):
    with path.open("rb") as f: return hashlib.file_digest(f, "sha256").hexdigest()

def main():
    iso = pathlib.Path(sys.argv[1]).resolve()
    out = pathlib.Path(sys.argv[2]).resolve()
    out.mkdir(exist_ok=True)
    print("ISO SHA-256:",digest(iso))
    with tempfile.TemporaryDirectory() as tmp:
        temp = pathlib.Path(tmp)
        for case in ("multiple", "wrong-size", "wrong-marker", "readonly", "nonempty", "foreign-mbr", "cancel"):
            disk = temp / (case + ".img")
            make_disk(disk)
            with disk.open("r+b") as f:
                if case == "wrong-size": f.truncate(32*1024*1024)
                if case == "wrong-marker": f.seek(34*512+511); f.write(b"X")
                if case == "foreign-mbr": f.seek(510); f.write(b"\x55\xaa")
                if case == "nonempty": f.seek(-1,2); f.write(b"X")
            before = digest(disk)
            if case == "multiple":
                other = temp / "second.img"
                make_disk(other)
                original = digest(other)
                # The wrapper only appends a second, generated target.
                wrapper = temp / "paired.sh"
                wrapper.write_text('#!/bin/sh\nexec "$ORIGINAL_QEMU" "$@" -drive "if=none,id=second,format=raw,file=$EXTRA_IMAGE" -device virtio-blk-pci,drive=second,disable-modern=off,disable-legacy=off,vectors=0\n')
                wrapper.chmod(0o700)
                os.environ["EXTRA_IMAGE"] = str(other)
                os.environ["ORIGINAL_QEMU"] = os.environ.get("QEMU", "qemu-system-x86_64")
                os.environ["QEMU"] = str(wrapper)
            with Guest(out,case,"bios",iso,disk,readonly=case=="readonly") as g:
                g.command("install vd1 legacy",r"Usage: install vd0")
                if case == "nonempty":
                    g.command("install vd0 uefi","Type ERASE vd0")
                    g.command("ERASE vd0","Installation failed",timeout=30)
                elif case == "cancel":
                    g.command("install vd0 legacy","Type ERASE vd0")
                    g.send("\x03")
                    g.await_text("Installation cancelled")
                    g.await_text("TTY1 OS> ")
                    g.command("ERASE vd0","Unknown command")
                else:
                    g.command("install vd0 legacy","No eligible install target")
                g.shot("rejected")
            if case == "multiple":
                assert original == digest(other)
                os.environ["QEMU"] = os.environ.pop("ORIGINAL_QEMU")
                del os.environ["EXTRA_IMAGE"]
            assert before == digest(disk)
            print(case, "unchanged SHA-256",before,"PASS",flush=True)

if __name__ == "__main__": main()
