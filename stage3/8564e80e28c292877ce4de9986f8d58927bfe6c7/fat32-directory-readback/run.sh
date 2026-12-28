#!/bin/bash
set -euo pipefail
proof="$(cd "$(dirname "$0")" && pwd)"
before="$(cd "$1" && pwd)"; after="$(cd "$2" && pwd)"
out="$(mkdir -p "$3" && cd "$3" && pwd)"
for opt in 2 z;do
 for label in before after;do
  d="$out/$label-$opt";mkdir -p "$d"
  s="$before";if [ "$label" = after ];then s="$after";fi
  cd "$s"
  rustc --edition=2021 --crate-name provider --crate-type=rlib -Dwarnings -Cpanic=abort "-Copt-level=$opt" src/kernel/fat32.rs -o "$d/libprovider.rlib"
  rustc --edition=2021 -Dwarnings -Cpanic=abort "-Copt-level=$opt" --extern "provider=$d/libprovider.rlib" "$proof/finish.rs" -o "$d/run"
  "$d/run" "$label" | tee "$d/run.log"
  rustc --edition=2021 --crate-name fat32 --crate-type=lib --emit=obj -Dwarnings -Cpanic=abort "-Copt-level=$opt" -Cno-vectorize-loops -Cno-vectorize-slp --target x86_64-unknown-uefi -Cno-redzone=yes src/kernel/fat32.rs -o "$d/fat.obj"
  llvm-size "$d/fat.obj"
 done
 diff -u <(grep 'mutating trace' "$out/before-$opt/run.log") <(grep 'mutating trace' "$out/after-$opt/run.log")
 echo "unchanged write/flush sequence at -Copt-level=$opt"
done
