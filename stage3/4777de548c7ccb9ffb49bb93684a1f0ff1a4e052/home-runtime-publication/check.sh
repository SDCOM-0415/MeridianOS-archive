#!/bin/bash
set -eu
P="$(cd "$(dirname "$0")" && pwd)"
B="$(mkdir -p "$2" && cd "$2" && pwd)"
R="$(cd "$1" && pwd)"
d="$B/libs"
mkdir -p "$d"
cd "$R"
opts=(--edition=2021 --crate-type=rlib -Dwarnings -Copt-level=0)
rustc "${opts[@]}" --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o "$d/libmeridian_installed_root.rlib"
rustc "${opts[@]}" --crate-name meridian_home --cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_home_output --cfg os_home_callbacks --cfg os_home_split_root src/kernel/ext4_probe.rs -o "$d/libmeridian_home.rlib"
mkdir -p "$B/code"
cp -a src "$B/code/"
cat "$P/reg-lifetime.rs" >>"$B/code/src/kernel/home_provider/registration.rs"
echo 'extern crate std;' >>"$B/code/src/kernel/partuuid.rs"
rustc --edition=2021 --test -Dwarnings --crate-name meridian_provider --cfg os_home_provider --cfg os_home_pair --cfg os_home_callbacks --cfg os_home_split_root --extern "meridian_home=$d/libmeridian_home.rlib" --extern "meridian_installed_root=$d/libmeridian_installed_root.rlib" "$B/code/src/kernel/partuuid.rs" -o "$B/run"
"$B/run" --nocapture --test-threads=1
