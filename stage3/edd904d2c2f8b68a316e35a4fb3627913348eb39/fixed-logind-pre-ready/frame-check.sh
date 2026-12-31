#!/bin/bash
set -euo pipefail
T=$(cd "$(dirname "$0")" && pwd -P)
W=$(mktemp -d); trap 'rm -rf -- "$W"' EXIT
for opt in 0 2; do
    opts=(--edition=2021 -D warnings -C "opt-level=$opt")
    rustc "${opts[@]}" --crate-type=rlib --crate-name first_account src/user/first_account/lib.rs -o "$W/libfirst_account.rlib"
    rustc "${opts[@]}" --crate-type=rlib --crate-name logind --extern first_account="$W/libfirst_account.rlib" src/user/logind/lib.rs -o "$W/liblogind.rlib"
    rustc "${opts[@]}" -L "dependency=$W" --extern first_account="$W/libfirst_account.rlib" --extern logind="$W/liblogind.rlib" "$T/frame.rs" -o "$W/run"
    printf 'Rust O%s: ' "$opt"; "$W/run"
    if [[ -n ${FRAME_SOURCE:-} ]]; then
        FRAME_SOURCE="$(realpath "$FRAME_SOURCE")" rustc "${opts[@]}" -L "dependency=$W" \
            --extern first_account="$W/libfirst_account.rlib" --extern logind="$W/liblogind.rlib" \
            "$T/roundtrip.rs" -o "$W/roundtrip"
        printf 'Rust O%s: ' "$opt"; "$W/roundtrip"
    fi
done
