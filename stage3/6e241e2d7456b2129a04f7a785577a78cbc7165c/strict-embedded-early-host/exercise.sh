#!/bin/bash
set -euo pipefail
base=$(cd "$(dirname "$0")"; pwd)
src=$(realpath "$1")
out=$(realpath -m "$2")
input0=$(realpath "$3")
input1=$(realpath "$4")
umask 077
python3 "$base/harness.py" "$src" "$out"
rustc --version
for opt in 2 z; do
  rustc --edition=2021 -C opt-level="$opt" -C overflow-checks=yes --crate-name meridian_installed_root --crate-type rlib --cfg mrd_system_manifest_v1 -D warnings "$src/src/resources/installed_root.rs" -o "$out/libmeridian_installed_root.rlib"
  rustc --edition=2021 -C opt-level="$opt" -C overflow-checks=yes --cfg mrd_offline_root --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" -D warnings "$out/suite.rs" -o "$out/check-$opt"
  for x in 0 1;do
    if [[ $x == 0 ]]; then d="$input0"; else d="$input1"; fi
    mkdir "$out/run-$opt-$x"
    echo "opt=$opt INSTALLED_COMMAND=$x"
    (cd "$out/run-$opt-$x"; hash=$(sha256sum <"$d/early.img"); "$out/check-$opt" "$d/kernel.base" "$d/early.img" "${hash%% *}")
  done
done
