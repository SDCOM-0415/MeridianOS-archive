#!/bin/sh
# Run from MeridianOS source root with gcc, libasan and libubsan.
set -eu
base=$(dirname "$0")
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/test; rmdir "$tmp"' EXIT
for a in 0 1; do
  for f in 0 1; do
    gcc -std=c17 -ffreestanding -fsyntax-only -Iinclude -Wall -Wextra -Werror -DOS_AHCI=$a -DOS_SHELL_FAT32=$f -DOS_SHELL_INSTALLER=$f -DOS_LIVE_INSTALLER -DOS_INSTALL_LBA=4131 src/arch/x86_64/virtio_blk.c src/boot/install.c
  done
done
gcc -std=c17 -Wall -Wextra -Werror -g -O1 -fno-omit-frame-pointer -no-pie -fsanitize=address,undefined -fno-sanitize-recover=all -I. -Iinclude -DOS_AHCI=1 -DOS_LIVE_INSTALLER -DOS_INSTALL_LBA=4131 "$base/storage.c" src/boot/install.c -o "$tmp/test"
for case in gpt mbr minimum maximum decimal second overflow-capacity too-large small overflow no-flush marked port stale tail middle swap readback read-only flush-error bad-gpt bounds; do
    ASAN_OPTIONS=detect_leaks=0 "$tmp/test" "$case"
done
