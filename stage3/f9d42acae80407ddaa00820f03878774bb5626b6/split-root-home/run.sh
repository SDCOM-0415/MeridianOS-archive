#!/bin/bash
set -eu
P="$(cd "$(dirname "$0")" && pwd)"
B="$(mkdir -p "$2" && cd "$2" && pwd)"
cd "$1"
f=(--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2)
for target in ${TARGETS:-x86_64-unknown-linux-gnu x86_64-unknown-uefi}; do
for cfg in existing split;do
  dir="$B/$target-$cfg";mkdir -p "$dir"
  mode=();if [ "$cfg" = split ];then mode=(--cfg os_home_split_root);fi
  rustc "${f[@]}" --target "$target" --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o "$dir/libmeridian_installed_root.rlib"
  rustc "${f[@]}" --target "$target" --crate-name meridian_home "${mode[@]}" --cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_home_output --cfg os_home_callbacks src/kernel/ext4_probe.rs -o "$dir/libmeridian_home.rlib"
  rustc "${f[@]}" --target "$target" --crate-name meridian_provider "${mode[@]}" --cfg os_home_provider --cfg os_home_pair --cfg os_home_callbacks --extern meridian_home="$dir/libmeridian_home.rlib" --extern meridian_installed_root="$dir/libmeridian_installed_root.rlib" src/kernel/partuuid.rs -o "$dir/libmeridian_provider.rlib"
  echo "$target $cfg three libs PASS"
  if [ "$target" = x86_64-unknown-linux-gnu ] && [ "$cfg" = split ]; then
    rustc --edition=2021 -Dwarnings -Cpanic=abort -Copt-level=2 --extern meridian_home="$dir/libmeridian_home.rlib" "$P/split.rs" -o "$dir/check"
    "$dir/check"
  fi
done
done
