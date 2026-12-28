#!/bin/bash
set -euo pipefail
: "${INERT_B:?read-only synthetic B fixture required}"
export INERT_B
: "${EXPECTED_DIGEST:=172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082}"
test "$(sha256sum "$INERT_B" | cut -d' ' -f1)" = "$EXPECTED_DIGEST"
suite=$(dirname "$(realpath "$0")")
base=$(realpath "$1")
candidate=$(realpath "$2")
work=$(mktemp -d)
for tool in gcc clang; do
    "$tool" --version | head -1
    rustc --version
    for kind in original maintenance live deployed; do
        dest="$work/$tool-$kind"
        mkdir -p "$dest"
        src="$candidate";[[ $kind == original ]] && src="$base"
        cd "$src"
        cp src/kernel/{ext4_probe,ext4_mount,ext4_system,installed_io,vfs_read_abi,ext4_journal,ext4_dir_self}.rs "$dest/"
        cat "$suite/test.rs" >> "$dest/ext4_probe.rs"
        printf '#define OS_BUILD_VERSION "dev"\n' > "$dest/os_build_version.h"
        cc=(-std=c11 -Wall -Wextra -Werror -Wno-unused-function -I. -Iinclude -I"$dest" -DOS_EXT4_PROBE=1 -DOS_SHELL_TOOLS=1 -ffunction-sections -fdata-sections)
        ro=(--edition=2021 --test -Dwarnings -Clink-arg="$dest/bridge.o")
        if [[ $tool == gcc ]]; then
            cc+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
            ro+=(-Copt-level=2 -Coverflow-checks=yes -Cdebug-assertions=yes )
        else
            cc+=(-Oz)
            ro+=(-Copt-level=z --cfg os_vfs_ext4_data)
        fi
        if [[ $kind == deployed ]]; then
            rustc --edition=2021 --crate-type rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 -Dwarnings -O src/resources/installed_root.rs -o "$dest/libmeridian_installed_root.rlib"
            cc+=(-DOS_INSTALLED_SELECTION=1)
            for f in src/boot/installed/reader.c src/vendor/bearssl/{sha2small,dec32be,enc32be}.c; do
                o="$dest/$(basename "$f" .c).o"
                "$tool" "${cc[@]}" -c "$f" -o "$o"
                ro+=(-Clink-arg="$o")
            done
            ro+=(--cfg os_installed_system --extern meridian_installed_root="$dest/libmeridian_installed_root.rlib")
        elif [[ $kind != original ]]; then
            ro+=(--cfg os_ext4_root_diag)
            if [[ $kind == live ]]; then
                ro+=(--cfg os_ext4_dir_diag --cfg os_ext4_journal_check)
                cc+=(-DOS_EXT4_DIR_DIAG=1 -DOS_EXT4_JOURNAL_CHECK=1)
            fi
        fi
        if [[ $tool == gcc ]]; then ro+=(-Clink-arg=-lubsan); fi
        echo "Profile: $tool-$kind"
        "$tool" "${cc[@]}" -c "$suite/bridge.c" -o "$dest/bridge.o"
        rustc "${ro[@]}" "$dest/ext4_probe.rs" -o "$dest/cases"
        "$dest/cases" --nocapture
    done
done
test "$(sha256sum "$INERT_B" | cut -d' ' -f1)" = "$EXPECTED_DIGEST"
echo "PASS all profiles; original file SHA-256 unchanged $EXPECTED_DIGEST"
