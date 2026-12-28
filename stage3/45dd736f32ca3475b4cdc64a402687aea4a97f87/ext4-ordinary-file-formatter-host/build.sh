#!/bin/bash
set -euo pipefail
here=$(dirname "$(realpath "$0")")
src=$(realpath "$1")
out=$(realpath "$2")
cd "$src"
for profile in gcc clang; do
    dst="$out/$profile"
    mkdir -p "$dst/ext4_mount"
    for f in ext4_probe ext4_mount ext4_system installed_io vfs_read_abi; do
        cp "src/kernel/$f.rs" "$dst"
    done
    printf '\n#[cfg(test)] mod layout;\n' >> "$dst/ext4_mount.rs"
    cp "$here/layout.rs" "$dst/ext4_mount/"
    printf '#define OS_BUILD_VERSION "dev"\n' > "$dst/os_build_version.h"
    opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
    ropts=(-C opt-level=2 -C overflow-checks=yes -C debug-assertions=yes)
    if [[ $profile = clang ]]; then
      opts=(-Oz)
      ropts=(-C opt-level=z --cfg os_vfs_ext4_data)
    fi
    "$profile" --version | head -1
    rustc -V
    for f in src/boot/installed/reader.c src/vendor/bearssl/{sha2small,dec32be,enc32be}.c; do
        name=$(basename "$f" .c)
        "$profile" -std=c11 -Iinclude -I"$dst" -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 \
          -ffunction-sections -fdata-sections -c "${opts[@]}" "$f" -o "$dst/$name.o"
        ropts+=(-C "link-arg=$dst/$name.o")
    done
    if [[ $profile = gcc ]]; then ropts+=(-C link-arg=-lubsan); fi
    rustc --edition=2021 --crate-type rlib --crate-name meridian_installed_root \
      --cfg mrd_system_manifest_v1 -D warnings -O src/resources/installed_root.rs -o "$dst/libmeridian_installed_root.rlib"
    rustc --edition=2021 --test -D warnings --cfg os_installed_system \
      --extern meridian_installed_root="$dst/libmeridian_installed_root.rlib" \
      "${ropts[@]}" "$dst/ext4_probe.rs" -o "$dst/test"
done
