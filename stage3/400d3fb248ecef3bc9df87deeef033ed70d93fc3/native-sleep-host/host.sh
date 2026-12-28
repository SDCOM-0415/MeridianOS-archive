#!/bin/bash
set -euo pipefail
h=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=z \
    src/kernel/sched_policy.rs -o "$tmp/policy.o"
for cc in gcc clang; do
    opts=(-Oz)
    if [ "$cc" = gcc ]; then opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all); fi
    "$cc" -std=c17 "${opts[@]}" -Wall -Wextra -Werror -ffunction-sections -fdata-sections \
        -Wl,--gc-sections -Iinclude -Isrc/kernel "$h/park.c" "$tmp/policy.o" -o "$tmp/park"
    printf '%s ' "$cc"; "$tmp/park"
    for toggle in '' sleep; do
        flags=(); defs=()
        if [ -n "$toggle" ]; then flags=(--cfg os_installed_sleep); defs=(-DTEST_SLEEP); fi
        rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=z \
            "${flags[@]}" src/kernel/native_abi.rs -o "$tmp/abi.o"
        "$cc" -std=c17 "${opts[@]}" "${defs[@]}" -Wall -Wextra -Werror -Iinclude -Isdk/include \
            "$h/codec.c" "$tmp/abi.o" -o "$tmp/codec"
        printf '%s ' "$cc"; "$tmp/codec"
    done
done
