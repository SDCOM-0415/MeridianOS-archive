#!/usr/bin/env bash
set -euo pipefail
cd "$1"
out=$(realpath "$2")
tool=$(make -s tools-dir)
test="$out/test_sata_install.py"
run() {
 local name=$1; shift
 mkdir -p "$out/$name"
 python3 -B "$test" --build build --tools "$tool" --out "$out/$name" "$@" > "$out/$name-summary.log" 2>&1
}
# Run one guest firmware per workflow. Separate directories retain both serial sets.
run fix-profile-bios --firmware bios --language zh-CN --input serial --case blank --profile vmware-model & a=$!
run fix-profile-uefi --firmware uefi --language zh-TW --input serial --case blank --profile vmware-model & b=$!
ra=0; rb=0; wait "$a" || ra=$?; wait "$b" || rb=$?
(( ra == 0 && rb == 0 ))
run fix-generic-bios --firmware bios --language en --input serial --size 128 --case gpt --profile generic
run fix-generic-uefi --firmware uefi --language en --input serial --size 128 --case tail --profile generic
run fix-eio --firmware bios --language en --input serial --size 128 --case read-error --profile vmware-model
make smoke > "$out/final-smoke.log" 2>&1
mkdir -p "$out/final-smoke"
cp build/qemu*-*.log "$out/final-smoke/"
