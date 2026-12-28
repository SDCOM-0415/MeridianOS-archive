#!/bin/bash
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
python3 -B "$here/make-fixture.py" >"$tmp/fixture.c"
for cc in gcc clang; do
 extra=(); if [ "$cc" = gcc ]; then extra=(-fsanitize=undefined -fno-sanitize-recover=all); fi
 for pair in 00 10 11; do
  info=${pair:0:1}; ahci=${pair:1:1}
  "$cc" -std=c17 -Wall -Wextra -Werror -O2 "${extra[@]}" -DOS_SHELL_INSTALLER=1 -DOS_DISK_INFO="$info" -DOS_AHCI="$ahci" -Iinclude -Isrc/arch/x86_64 "$tmp/fixture.c" -o "$tmp/fixture"
  printf '%s INFO=%s AHCI=%s ' "$cc" "$info" "$ahci"; "$tmp/fixture"
 done
done
