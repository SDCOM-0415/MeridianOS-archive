#!/bin/bash
# Same full-record checks, with the SDK C implementations host-instrumented.
set -euo pipefail
tmp=$(mktemp -d)
export MERIDIAN_SDK_DIR="$PWD/build/sdk-dist"
rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -D warnings -C opt-level=2 \
    src/kernel/native_abi.rs -o "$tmp/abi.o"
rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -D warnings -C opt-level=2 \
    ../inspect.rs -o "$tmp/inspect.o"
for compiler in gcc g++; do
    flags=(-O2 -fsanitize=address,undefined -fno-sanitize-recover=all -fno-pie -no-pie
           -I"$MERIDIAN_SDK_DIR/include" -Iinclude -Wall -Wextra -Werror)
    for src in bytes start_data start_pack; do
        gcc -std=c17 "${flags[@]}" -c "sdk/src/$src.c" -o "$tmp/$src.o"
    done
    case "$compiler" in
        gcc) lang=(-x c -std=c17);;
        g++) lang=(-x c++ -std=c++17);;
    esac
    "$compiler" "${lang[@]}" "${flags[@]}" -c ../cursor.c -o "$tmp/cursor.o"
    "$compiler" "${flags[@]}" "$tmp/"{cursor,abi,inspect,bytes,start_data,start_pack}.o -o "$tmp/cursor"
    printf 'ASan/UBSan %s ' "$compiler"
    "$tmp/cursor"
done
