#!/usr/bin/env bash
set -euo pipefail
cd "$1"
out=$2
mkdir -p "$out"
r=$3
for i in $(seq 1 "$r"); do
    p="$out/round-$i"; mkdir -p "$p"
    rc=0
    (date -u; time make smoke) > "$p/make-smoke.log" 2>&1 || rc=$?
    cp build/qemu*-*.log "$p/"
    printf 'round=%s exit=%s\n' "$i" "$rc" | tee -a "$out/summary.log"
    grep -aE 'PASS:|QEMU accelerator \(verified\)' "$p/make-smoke.log" || true
    test "$rc" -eq 0
done
