#!/bin/sh
# Wrap LLD to add a real, inert, initialized PE section only to the Live image.
# This is an archive-only regression fixture, not a production build input.
set -eu
live=0
for arg in "$@"; do case "$arg" in /out:*/live/BOOTX64.EFI) live=1;; esac; done
if [ "$live" -eq 0 ]; then exec lld-link "$@"; fi
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT INT TERM
cat > "$tmp/staging-test.asm" <<'ASM'
section .text$stagepad code align=16
global iso_staging_test_payload
iso_staging_test_payload:
    times (96*1024 + 512) db 0xa5
ASM
nasm -f win64 "$tmp/staging-test.asm" -o "$tmp/staging-test.obj"
lld-link "$@" /include:iso_staging_test_payload "$tmp/staging-test.obj"
