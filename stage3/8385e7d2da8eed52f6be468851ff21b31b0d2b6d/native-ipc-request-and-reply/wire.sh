#!/bin/bash
# Run from candidate after build.sh; the fixtures live only in the archive.
set -euo pipefail
h=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
for flavor in sdk-dist sdk-sysroot/usr; do
    export MERIDIAN_SDK_DIR="$PWD/build/$flavor"
    inc=(-I"$MERIDIAN_SDK_DIR/include")
    target="$MERIDIAN_SDK_DIR/share/meridian/targets/x86_64"
    clang @"$target/clang.rsp" -std=c17 -DBARE "${inc[@]}" -c "$h/wire.c" -o "$tmp/c.o"
    clang++ @"$target/clang.rsp" @"$target/cxx.rsp" -x c++ -DBARE "${inc[@]}" -c "$h/wire.c" -o "$tmp/cpp.o"
    "${RUSTC:-rustc}" @"$target/rustc.rsp" "$h/wire.rs" -o "$tmp/rust.o"
    for lang in c cpp rust; do
        test -z "$(nm -u "$tmp/$lang.o")"
    done
    echo "$flavor: PASS target x86_64 C17/C++17/Rust no undefined symbols"
    for cc in gcc g++ clang clang++; do
        opt=2; args=(-O2 -fsanitize=undefined,address -fno-sanitize-recover=all -fno-pie)
        if [[ $cc == clang* ]]; then opt=z; args=(-Oz); fi
        if [[ $cc == *++ ]]; then args+=(-x c++ -std=c++17); else args+=(-x c -std=c17); fi
        rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -D warnings -C opt-level="$opt" \
            "$h/wire.rs" -o "$tmp/wire.o"
        "$cc" -Wall -Wextra -Werror -no-pie "${args[@]}" "${inc[@]}" -Iinclude "$h/wire.c" -x none \
            "$tmp/wire.o" "build/abi-x86_64-unknown-linux-gnu-$opt.o" -o "$tmp/probe"
        printf "%s %s " "$flavor" "$cc"
        "$tmp/probe"
    done
done
