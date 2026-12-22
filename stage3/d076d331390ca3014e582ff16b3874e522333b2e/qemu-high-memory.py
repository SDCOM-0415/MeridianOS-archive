#!/usr/bin/env python3
"""Run the checked-in smoke harness at 4608 MiB to exercise high pages."""
import os
import sys

args = sys.argv[1:]
if "-m" in args:
    index = args.index("-m")
    if args[index + 1] != "256M":
        raise SystemExit("Unexpected reference smoke memory")
    args[index + 1] = "4608M"
qemu = "qemu-system-x86_64"
os.execvp(qemu, [qemu, *args])
