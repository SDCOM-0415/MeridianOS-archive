#!/bin/bash
set -euo pipefail
p=$(cd "$(dirname "$0")" && pwd)
d=$(mktemp -d)
rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=z -D warnings \
    src/kernel/native_abi.rs -o "$d/codec.o"
for cc in gcc clang; do
    opts=(-Oz)
    if [ "$cc" = gcc ]; then opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all); fi
    for variant in std command output ipc; do
        defs=(); extra=()
        if [ "$variant" != std ]; then defs+=(-DMRD_INSTALLED_COMMAND=1); fi
        if [ "$variant" = output ] || [ "$variant" = ipc ]; then
            defs+=(-DMRD_INSTALLED_OUTPUT=1); extra+=(src/user/shell/output.c)
        fi
        if [ "$variant" = ipc ]; then
            defs+=(-DMRD_INSTALLED_COMMAND_IPC=1 -DMRD_INSTALLED_HOSTNAME=1 -DMRD_INSTALLED_MONOTONIC=1)
        fi
        "$cc" "${opts[@]}" "${defs[@]}" -no-pie -std=c17 -Wall -Wextra -Werror \
            -Isdk/include -Iinclude -Isrc/user/shell "$p/env.c" "${extra[@]}" \
            src/user/args/args.c src/user/shell/{program,loop}.c sdk/src/{start_data,start_pack,bytes,decimal}.c \
            build/native-mrdsh/parse.o "$d/codec.o" -o "$d/probe"
        printf '%s %s ' "$cc" "$variant"
        "$d/probe"
    done
done
