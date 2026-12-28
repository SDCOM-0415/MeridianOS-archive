#!/bin/bash
# Sibling baseline/ and src/. No guest code execution.
set -eu
out=$(mktemp -d)
for mode in none query; do
    opts=()
    if [ "$mode" = query ]; then opts=(--cfg os_installed_monotonic --cfg os_installed_hostname); fi
    for kind in host uefi bare; do
        flags=()
        compiler=rustc
        case "$kind" in
            uefi) flags=(--target x86_64-unknown-uefi);;
            bare) flags=(--target x86_64-unknown-none); compiler="${RUSTC:-rustc}";;
        esac
        for src in baseline src; do
            (cd "$src"; "$compiler" --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=z -C no-redzone=yes "${flags[@]}" "${opts[@]}" src/kernel/native_abi.rs -o "$out/$src.o")
        done
        cmp "$out/baseline.o" "$out/src.o"
        printf '%s %s unchanged ' "$mode" "$kind"
        sha256sum "$out/src.o" | cut -d' ' -f1
    done
done
