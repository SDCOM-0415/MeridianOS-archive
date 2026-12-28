#!/usr/bin/env bash
# Run in a clean copy of the named MeridianOS revision. Test files live elsewhere.
set -euo pipefail
export LC_ALL=C
ulimit -c 0
lab=$(cd -- "$(dirname -- "$0")" && pwd -P)
src=$(git rev-parse HEAD)
test "$src" = fbd96bd59add31ec94ca4ba2aff168fd92e6c027
test -z "$(git status --porcelain)"
echo "source=$src tree=$(git rev-parse 'HEAD^{tree}')"
rustc -V; gcc -dumpfullversion; clang --version | head -1; uname -m
b=$(mktemp -d)
for opt in 2 z; do
    flags=(--edition=2021 -Dwarnings -Cpanic=abort -Ccodegen-units=1 "-Copt-level=$opt"
           -Coverflow-checks=yes -Cdebug-assertions=yes -Cno-redzone=yes
           -Cno-vectorize-loops -Cno-vectorize-slp)
    lib() {
        local name=$1 file=$2
        shift 2
        rustc "${flags[@]}" --crate-type=rlib --crate-name="$name" "$file" "$@" -o "$b/lib$name.rlib"
    }
    lib accounts src/kernel/accounts.rs
    lib registry src/kernel/module.rs
    lib first src/user/first_account/lib.rs
    lib home src/kernel/ext4_probe.rs --cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_home_output
    rustc "${flags[@]}" --crate-type=staticlib "$lab/components.rs" -o "$b/libcomponents.a" \
        --extern "accounts=$b/libaccounts.rlib" --extern "registry=$b/libregistry.rlib" \
        --extern "first=$b/libfirst.rlib" --extern "home=$b/libhome.rlib"
    for cc in gcc clang; do
        echo "host rust=-O$opt cc=$cc"
        if [[ "$cc" = gcc ]]; then cflags=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
        else cflags=(-Oz); fi
        "$cc" -std=c11 -Wall -Wextra -Werror -Iinclude "${cflags[@]}" "$lab/catalogue.c" \
            "$b/libcomponents.a" -Wl,--gc-sections -ldl -lpthread -lm -o "$b/contracts"
        "$b/contracts"
    done
done
test -z "$(git status --porcelain)"
echo '4/4 host cases passed; main clean'
