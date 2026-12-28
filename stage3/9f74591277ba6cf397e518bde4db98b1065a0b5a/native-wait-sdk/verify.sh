#!/bin/bash
# Run from a clean source checkout with the five files in its parent.
# Set RUSTC to the compiler with x86_64-unknown-none core; rustc on PATH
# needs the host and x86_64-unknown-uefi sysroots.
set -euo pipefail
out=$(mktemp -d)
sdk="$PWD/build/sdk-dist"
export MERIDIAN_SDK_DIR="$sdk"
inc=(-I"$sdk/include" -Iinclude)
target="$sdk/share/meridian/targets/x86_64"
make -s -j2 sdk-dist
for mode in 0 1; do
    f=()
    if [ "$mode" = 1 ]; then
        f=(--cfg os_installed_monotonic --cfg os_installed_hostname)
    fi
    common=(--edition=2021 --crate-type=lib --emit=obj -C panic=abort -D warnings)
    for opt in 2 z; do
        rustc "${common[@]}" -C opt-level="$opt" "${f[@]}" src/kernel/native_abi.rs -o "$out/abi.o"
        rustc "${common[@]}" -C opt-level="$opt" "${f[@]}" --target x86_64-unknown-uefi src/kernel/native_abi.rs -o "$out/abi.obj"
        rustc "${common[@]}" -C opt-level="$opt" src/kernel/sched_policy.rs -o "$out/policy.o"
        rustc "${common[@]}" -C opt-level="$opt" ../wait.rs -o "$out/wire.o"
        for compiler in gcc g++ clang clang++; do
            case "$compiler" in
                g*) opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all);;
                *) opts=(-Oz);;
            esac
            case "$compiler" in
                *++) lang=(-x c++ -std=c++17);;
                *) lang=(-x c -std=c17);;
            esac
            common_c=(-Wall -Wextra -Werror "${inc[@]}" "${opts[@]}")
            gcc -std=c17 -iquote src/kernel "${common_c[@]}" -c ../rules.c -o "$out/rules.o"
            "$compiler" "${lang[@]}" "${common_c[@]}" -c ../wait.c -o "$out/checked.o"
            "$compiler" -Wl,--gc-sections "${opts[@]}" "$out/"{checked,abi,rules,policy,wire}.o -o "$out/check"
            printf "abi=%s rust=-O%s %s " "$mode" "$opt" "$compiler"
            "$out/check"
        done
    done
done
clang @"$target/clang.rsp" -std=c17 -I"$sdk/include" -c ../target.c -o "$out/c.o"
clang++ @"$target/clang.rsp" @"$target/cxx.rsp" -I"$sdk/include" -x c++ -c ../target.c -o "$out/cpp.o"
"${RUSTC:-rustc}" @"$target/rustc.rsp" ../wait.rs -o "$out/rs.o"
ld.lld -m elf_x86_64 -r -static -T "$target/component.ld" "$out/"{c,cpp,rs}.o -o "$out/combined.o"
test -z "$(nm -u "$out/combined.o")"
test -z "$(llvm-objdump -d "$out/combined.o" | grep -E '[[:space:]]syscall([[:space:]]|$)' || :)"
nm -g --defined-only "$out/combined.o"
printf 'PASS freestanding C/C++/Rust, no undefined symbols or syscall instructions\n'
