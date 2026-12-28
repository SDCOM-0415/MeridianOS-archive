#!/bin/bash
# In the candidate checkout, with baseline/ and these clients in its parent.
set -euo pipefail
tmp=$(mktemp -d)
export MERIDIAN_SDK_DIR="$PWD/build/sdk-dist"
sdk="$MERIDIAN_SDK_DIR"
target="$sdk/share/meridian/targets/x86_64"
inc=(-I"$sdk/include" -Iinclude)
lib="$sdk/lib/libmeridian_bytes_v1.a"
rust=(--edition=2021 --crate-type=lib --emit=obj -C panic=abort -D warnings)
for opt in 2 z; do
    rustc "${rust[@]}" -C opt-level="$opt" src/kernel/native_abi.rs -o "$tmp/abi.o"
    rustc "${rust[@]}" -C opt-level="$opt" ../inspect.rs -o "$tmp/inspect.o"
    for compiler in gcc g++ clang clang++; do
        case "$compiler" in
            g*) opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all);;
            *) opts=(-Oz);;
        esac
        case "$compiler" in
            *++) lang=(-x c++ -std=c++17);;
            *) lang=(-x c -std=c17);;
        esac
        "$compiler" "${lang[@]}" "${inc[@]}" "${opts[@]}" -Wall -Wextra -Werror \
            -c ../cursor.c -o "$tmp/cursor.o"
        "$compiler" -Wl,--gc-sections "${opts[@]}" "$tmp/"{cursor,inspect,abi}.o "$lib" -o "$tmp/check"
        printf 'Rust -O%s %s ' "$opt" "$compiler"
        "$tmp/check"
    done
done
rustc "${rust[@]}" -C opt-level=2 src/arch/x86_64/early_elf.rs -o "$tmp/plan.o"
gcc -std=c17 -O2 -Wall -Wextra -Werror -Iinclude ../shape.c "$tmp/plan.o" -o "$tmp/shape"
"$tmp/shape" ../baseline/build/native-mrdargs{,-ipc}/mrdargs build/native-mrdargs{,-ipc}/mrdargs
for sdk in "$PWD/build/sdk-dist" "$PWD/build/sdk-sysroot/usr"; do
    export MERIDIAN_SDK_DIR="$sdk"
    target="$sdk/share/meridian/targets/x86_64"
    clang @"$target/clang.rsp" -std=c17 -I"$sdk/include" -c ../plain.c -o "$tmp/c.o"
    clang++ @"$target/clang.rsp" @"$target/cxx.rsp" -I"$sdk/include" -x c++ -c ../plain.c -o "$tmp/cpp.o"
    "${RUSTC:-rustc}" @"$target/rustc.rsp" ../inspect.rs -o "$tmp/rs.o"
    ld.lld -m elf_x86_64 -r -static -T "$target/component.ld" "$tmp/"{c,cpp,rs}.o \
        "$sdk/lib/libmeridian_bytes_v1.a" -o "$tmp/combined.o"
    nm -u "$tmp/combined.o"
    test -z "$(nm -u "$tmp/combined.o")"
    test -z "$(llvm-objdump -d "$tmp/combined.o" | grep -E '[[:space:]]syscall([[:space:]]|$)' || :)"
    echo 'PASS C17 C++17 Rust 2021 no_std target static link, no undefined symbols or syscall'
done
