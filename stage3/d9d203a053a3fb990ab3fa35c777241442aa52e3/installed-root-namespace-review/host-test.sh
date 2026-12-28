#!/bin/bash
# From the tested repo on a host with GCC/Clang/rustc and the five already
# built ordinary program files. This neither reads a device nor seals data.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
build=$(cd "${1:-build}" && pwd -P)
tmp=$(mktemp -d)
mkdir "$tmp/headers"
printf '#define OS_BUILD_VERSION "dev"\n' >"$tmp/headers/os_build_version.h"
for cc in gcc clang; do
  for defs in 0 1; do
    "$cc" -std=c11 -ffreestanding -Wall -Wextra -Werror -O2 -ffunction-sections -fdata-sections -Wl,--gc-sections \
      -DOS_EXT4_PROBE=1 -DOS_INSTALLED_DEFAULTS="$defs" -I"$tmp/headers" -Iinclude -I. "$here/ns-host.c" -o "$tmp/$cc-$defs"
    "$tmp/$cc-$defs"
  done
done
cp -a src "$tmp/src"
cat "$here/ns-host.rs" >> "$tmp/src/kernel/installed_storage.rs"
for spec in MRDSH:mrdsh DEVICED:deviced INIT:init LOGIND:logind MOUNTD:mountd; do
  k=${spec%:*}; name=${spec#*:}
  hash=$(sha256sum "$build/native-$name/$name" | cut -d' ' -f1)
  export "MERIDIAN_DEPLOYED_${k}_SHA256=$hash"
done
cd "$tmp"
rustc --edition=2021 --crate-type=rlib --cfg mrd_system_manifest_v1 --crate-name meridian_installed_root src/resources/installed_root.rs -o libmeridian_installed_root.rlib
for o in 2 z; do
  rustc --edition=2021 --test --cfg os_installed_selection -C opt-level="$o" \
    --extern meridian_installed_root=./libmeridian_installed_root.rlib src/boot/installed/reader.rs -o "ns-test-$o"
  "./ns-test-$o" --nocapture
done
