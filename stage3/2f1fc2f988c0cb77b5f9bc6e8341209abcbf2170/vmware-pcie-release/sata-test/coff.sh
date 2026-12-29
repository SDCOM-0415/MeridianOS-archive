#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d)
flags=(--target=x86_64-pc-win32-coff -std=c17 -Oz -ffreestanding -fno-builtin -fno-stack-protector -mno-stack-arg-probe -mno-red-zone -mno-sse -mno-sse2 -mno-mmx -Wall -Wextra -Werror -Iinclude -Isrc/arch/x86_64)
for a in 0 1; do
    clang "${flags[@]}" -DOS_AHCI=$a -c src/arch/x86_64/pci_io.c -o "$tmp/pci$a.obj"
    clang "${flags[@]}" -DOS_AHCI=$a -c src/boot/uefi.c -o "$tmp/uefi$a.obj"
    echo "PASS COFF x86_64 AHCI=$a pci_io.c uefi.c"
done
if test "$#" -ge 1; then
    clang "${flags[@]}" -DOS_AHCI=0 -S -x c - < "$1" -o "$tmp/previous.s"
    clang "${flags[@]}" -DOS_AHCI=0 -S -x c - < src/arch/x86_64/pci_io.c -o "$tmp/new.s"
    cmp "$tmp/previous.s" "$tmp/new.s"
    echo "PASS AHCI=0 pci_io.c assembly identical to baseline"
fi
