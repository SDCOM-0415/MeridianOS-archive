#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "$1")
next=$(realpath "$2")
out=$(realpath "$3")
rustc -V
for version in before next; do
  if [[ $version = before ]]; then cd "$base"; else cd "$next"; fi
  for profile in plain data; do
    d="$out/$version-$profile"
    flags=(EARLY_ELF=1 EARLY_RUN=0 EXT4_PROBE=1)
    if [[ $profile = data ]]; then flags+=(VFS_EXT4_DATA=1); fi
    make -s BUILD="$d" "${flags[@]}" EXT4_DIR_DIAG=1 EXT4_JOURNAL_CHECK=1 \
        "$d/installed-root/boot/ext4-system.obj" "$d/obj/src/kernel/ext4_probe.rs.obj" "$d/live/ext4_probe.obj"
    (cd "$d" && echo "$version/$profile" && sha256sum installed-root/boot/ext4-system.obj obj/src/kernel/ext4_probe.rs.obj live/ext4_probe.obj)
  done
done
for profile in plain data; do
  for obj in obj/src/kernel/ext4_probe.rs.obj live/ext4_probe.obj; do
    cmp "$out/before-$profile/$obj" "$out/next-$profile/$obj"
  done
done
echo "COFF: 4 deployment builds OK; maintenance + Live (x2 profiles) byte identical"
