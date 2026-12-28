#!/bin/bash
# Host-only check. Only a freshly generated, private B maintenance fixture.
set -euo pipefail
[[ $(id -u) != 0 ]]
umask 077
here=$(dirname "$(realpath "$0")")
src=$(realpath "$1")
work=$(realpath "$2")
raw=$work/paired/uefi.raw
[[ -f $raw && ! -L $raw && $(stat -c '%s %a %h %u' "$raw") == "201326592 400 1 $(id -u)" ]]
[[ $(git -C "$src" rev-parse HEAD) == ab71a8bf175e3ee402960b7749854b0ace9d9b87 ]]
[[ -z $(git -C "$src" status --porcelain -- src) ]]
[[ $(sha256sum "$raw" | cut -d' ' -f1) == "$3" ]]
out=$(mktemp -d /tmp/mrd-maint-b-reader.XXXXXXXX)
cd "$src"
rc=(rustc --edition=2021 -D warnings -C overflow-checks=yes -C opt-level=2)
"${rc[@]}" --crate-name meridian_root_probe --crate-type rlib --cfg mrd_offline_root src/kernel/ext4_probe.rs -o "$out/libmeridian_root_probe.rlib"
"${rc[@]}" --crate-name meridian_gpt_probe --crate-type rlib --cfg mrd_offline_root src/kernel/partuuid.rs -o "$out/libmeridian_gpt_probe.rlib"
"${rc[@]}" --extern meridian_gpt="$out/libmeridian_gpt_probe.rlib" --extern meridian_root_probe="$out/libmeridian_root_probe.rlib" "$here/scan.rs" -o "$out/scan"
(cd "$work"; "$out/scan")
bash "$here/build-readers.sh" "$src" "$out"
for p in gcc clang; do
  (cd "$work"; "$out/$p/test" --test-threads=1 --nocapture)
done
[[ $(sha256sum "$raw" | cut -d' ' -f1) == "$3" ]]
printf 'PASS B only; maintenance + role probes host-only. Unchanged: %s\n' "$3"
