#!/usr/bin/env bash
# Run against two clean checkouts. No media, approval material, PE or deployment records.
set -euo pipefail
here=$(dirname "$(realpath "$0")")
base=$(realpath "$1")
next=$(realpath "$2")
out=$(realpath "$3")
rustc -V
for version in before next; do
  if [[ $version = before ]]; then cd "$base"; else cd "$next"; fi
  for profile in gcc clang; do
    dst="$out/$version-$profile"
    mkdir -p "$dst/ext4_mount"
    for f in ext4_probe ext4_mount ext4_system ext4_login installed_io vfs_read_abi; do
      cp "src/kernel/$f.rs" "$dst"
    done
    # Give the tests sibling access in the disposable *copy* only.
    printf '\n#[cfg(test)] mod budget;\n' >> "$dst/ext4_mount.rs"
    cp "$here/budget.rs" "$dst/ext4_mount/"
    cat >> "$dst/ext4_system.rs" <<'RS'
#[cfg(test)]
pub(super) fn budget_capture(source: &mut Volume<'_>, uuid: Guid) -> Check<()> {
    capture(source, uuid, &mut [None; NODES])
}
RS
    printf '#define OS_BUILD_VERSION "dev"\n' > "$dst/os_build_version.h"
    opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
    r_opts=(-C opt-level=2 -C overflow-checks=yes -C debug-assertions=yes)
    if [[ $profile = clang ]]; then
      opts=(-Oz)
      r_opts=(-C opt-level=z --cfg os_installed_login_files --cfg os_vfs_ext4_data)
    fi
    if [[ $version = next ]]; then r_opts+=(--cfg budget_guard); fi
    "$profile" --version | head -1
    for f in src/boot/installed/reader.c src/vendor/bearssl/{sha2small,dec32be,enc32be}.c; do
      name=$(basename "$f" .c)
      "$profile" -std=c11 -Iinclude -I"$dst" -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 \
         -ffunction-sections -fdata-sections -c "${opts[@]}" "$f" -o "$dst/$name.o"
      r_opts+=(-C "link-arg=$dst/$name.o")
    done
    if [[ $profile = gcc ]]; then r_opts+=(-C link-arg=-lubsan); fi
    rustc --edition=2021 --crate-type rlib --crate-name meridian_installed_root \
          --cfg mrd_system_manifest_v1 -D warnings -O src/resources/installed_root.rs -o "$dst/libmeridian_installed_root.rlib"
    rustc --edition=2021 --test -D warnings --cfg os_installed_system \
          --extern meridian_installed_root="$dst/libmeridian_installed_root.rlib" \
          "${r_opts[@]}" "$dst/ext4_probe.rs" -o "$dst/test"
    echo "$version/$profile"
    "$dst/test" --nocapture --test-threads 1
  done
done
