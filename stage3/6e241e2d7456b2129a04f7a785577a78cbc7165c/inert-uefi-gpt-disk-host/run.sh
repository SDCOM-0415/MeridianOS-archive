#!/usr/bin/env bash
set -eu
umask 077
[ "$#" -eq 2 ] && [ "$(id -u)" != 0 ] || exit 2
dir=$(dirname "$(realpath "$0")")
src=$(realpath "$1")
tools=$(realpath "$2")
out=$(mktemp -d)
trap 'rm -f "$out"/{libmeridian_gpt.rlib,libmeridian_root_probe.rlib,inspect}; rmdir "$out"' EXIT
cd "$src"
rustc -V
git rev-parse HEAD
for opt in 2 z; do
  printf 'profile=%s\n' "$opt"
  rc=(rustc --edition=2021 -D warnings -C overflow-checks=yes -C opt-level="$opt")
  "${rc[@]}" --crate-name meridian_gpt --crate-type rlib src/kernel/partuuid.rs -o "$out/libmeridian_gpt.rlib"
  "${rc[@]}" --crate-name meridian_root_probe --crate-type rlib --cfg mrd_offline_root src/kernel/ext4_probe.rs -o "$out/libmeridian_root_probe.rlib"
  "${rc[@]}" --extern meridian_gpt="$out/libmeridian_gpt.rlib" --extern meridian_root_probe="$out/libmeridian_root_probe.rlib" "$dir/read.rs" -o "$out/inspect"
  python3 "$dir/check.py" "$tools" "$out/inspect"
done
