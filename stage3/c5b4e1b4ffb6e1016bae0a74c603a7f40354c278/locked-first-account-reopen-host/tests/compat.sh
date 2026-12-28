#!/bin/bash
# Compare the unchanged read-only object; compile independent offline variants.
set -euo pipefail
umask 077
test "$(id -u)" != 0
old=$(realpath "$1")
src=$(realpath "$2")
out=$(realpath "$3")
for t in x86_64-unknown-linux-gnu x86_64-unknown-uefi; do
    opts=(--edition=2021 --crate-type=rlib --crate-name=meridian_slot -Dwarnings -Cpanic=abort
          -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 --target="$t")
    echo "$t"
    for stage in old src; do
        cd "${!stage}"
        rustc "${opts[@]}" --emit=obj src/kernel/ext4_probe.rs -o "$out/$stage.o"
    done
    cmp "$out/old.o" "$out/src.o"
    (cd "$out" && sha256sum old.o src.o)
    for mode in directory slot output combined; do
        f=(--cfg os_ext4_ordered --cfg os_ext4_home_create)
        case "$mode" in
            slot) f+=(--cfg os_ext4_first_slot);;
            output) f+=(--cfg os_ext4_home_output);;
            combined) f+=(--cfg os_ext4_first_slot --cfg os_ext4_home_output);;
        esac
        rustc "${opts[@]}" "${f[@]}" src/kernel/ext4_probe.rs -o "$out/lib$mode.rlib"
        echo "$mode: OK"
    done
    if rustc "${opts[@]}" "${f[@]}" --cfg os_ext4_first_install src/kernel/ext4_probe.rs \
        -o "$out/libinvalid.rlib" 2>"$out/invalid.log"; then
        echo "unexpected mixed profile" >&2
        exit 1
    fi
    grep -Fm1 'initial directory inspection requires the isolated first-account slot' "$out/invalid.log"
done
