#!/bin/bash
set -euo pipefail
tmp=$(mktemp -d)
rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -D warnings -C opt-level=2 \
    src/kernel/native_abi.rs -o "$tmp/abi.o"
for cc in gcc clang; do
    if [ "$cc" = gcc ]; then
        flags=(-O2 -fsanitize=undefined,address -fno-sanitize-recover=all -fno-pie -no-pie)
    else
        flags=(-Oz)
    fi
    flags+=(-std=c17 -Wall -Wextra -Werror)
    for mode in before after; do
        src=.
        if [ "$mode" = before ]; then src=../baseline; fi
        for variant in '' _ipc; do
            defs=(-Dmrd_args_v1="$mode$variant")
            if [ -n "$variant" ]; then defs+=(-DMRD_INSTALLED_COMMAND_IPC=1); fi
            "$cc" "${flags[@]}" "${defs[@]}" -I"$src/build/sdk-dist/include" \
                -c "$src/src/user/args/args.c" -o "$tmp/$mode$variant.o"
        done
    done
    "$cc" "${flags[@]}" -Iinclude -Ibuild/sdk-dist/include ../transcript.c "$tmp/"{abi,before,before_ipc,after,after_ipc}.o \
        -Wl,--wrap=meridian_start_arg_v1 build/sdk-dist/lib/libmeridian_bytes_v1.a -o "$tmp/transcript"
    printf '%s ' "$cc"
    "$tmp/transcript"
done
