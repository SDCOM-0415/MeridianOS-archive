#!/usr/bin/env bash
# Run from a clean, untagged checkout with Meridian toolchain on PATH.
set -euo pipefail
unset VERSION
out=$(realpath "${1:?Output evidence directory}")
mkdir -p "$out"
tools=$(make -s tools-dir)
iso=build/MeridianOS-x86_64.iso
efi=build/esp/EFI/BOOT/BOOTX64.EFI
header=build/generated/os_build_version.h
runner="$out/verify-iso-version.py"
[[ -z $(git tag --points-at HEAD) ]]
run() {
    local label=$1 expected=$2
    head -n 1 "$header" | grep -Fx "#define OS_BUILD_VERSION \"$expected\""
    sha256sum "$efi" "$iso" > "$out/$label-sha256.log"
    python3 -B "$runner" "$tools" "$iso" "$out/$label" "$expected" | tee "$out/$label-iso.log"
}
make -j4 all check iso > "$out/dev-build.log" 2>&1
run dev dev
make smoke > "$out/final-smoke.log" 2>&1
cp "$efi" "$out/dev-reference.efi"
make -j4 VERSION=v9.8.7 all check iso > "$out/explicit-build.log" 2>&1
run explicit v9.8.7
if cmp -s "$efi" "$out/dev-reference.efi"; then
    echo 'Versioned EFI is byte-for-byte unchanged' >&2
    exit 1
fi
for f in "$header" "$efi" "$iso"; do stat -c "%y %n" "$f"; done > "$out/before-repeat.log"
make -j4 VERSION=v9.8.7 all iso > "$out/repeat-build.log" 2>&1
for f in "$header" "$efi" "$iso"; do stat -c "%y %n" "$f"; done > "$out/after-repeat.log"
cmp "$out/before-repeat.log" "$out/after-repeat.log"
make -j4 all iso > "$out/dev-again-build.log" 2>&1
run dev-again dev
cmp "$efi" "$out/dev-reference.efi"
rm "$out/dev-reference.efi"
if make VERSION='v1.2.3;extra' iso > "$out/rejected-version.log" 2>&1; then
    echo 'Malformed explicit VERSION succeeded' >&2
    exit 1
fi
grep -F 'Expected VERSION=' "$out/rejected-version.log"
echo 'PASS: both ISO boot modes on all three builds; no stale revision, rebuild-on-change only.'
