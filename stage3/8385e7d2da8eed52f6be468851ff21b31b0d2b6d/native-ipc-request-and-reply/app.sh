#!/bin/bash
set -euo pipefail
h=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
new="$PWD"
old=$(cd "$1" && pwd)
for cc in gcc clang; do
    if [ "$cc" = gcc ]; then
        opt=2; flags=(-O2 -fsanitize=undefined,address -fno-sanitize-recover=all -fno-pie)
    else
        opt=z; flags=(-Oz)
    fi
    for profile in normal both; do
        query=()
        if [ "$profile" = both ]; then query=(-DMRD_INSTALLED_HOSTNAME=1 -DMRD_INSTALLED_MONOTONIC=1); fi
        for tree in "$old" "$new"; do
            cd "$tree"
            "$cc" "${flags[@]}" "${query[@]}" -std=c17 -Wall -Wextra -Werror -no-pie \
                -DMRD_INSTALLED_COMMAND=1 -DMRD_INSTALLED_COMMAND_IPC=1 -DMRD_INSTALLED_OUTPUT=1 \
                -Ibuild/sdk-dist/include -Iinclude -Isrc/user/shell \
                "$h/app.c" src/user/args/args.c src/user/shell/{program,loop,output}.c \
                sdk/src/{bytes,decimal,start_data,start_pack}.c build/native-mrdsh/parse.o \
                "build/abi-x86_64-unknown-linux-gnu-$opt.o" -o "$tmp/app"
            out=after; if [ "$tree" = "$old" ]; then out=before; fi
            printf "%s %s %s " "$cc" "$profile" "$out"
            "$tmp/app" > "$tmp/$out"
        done
        cmp "$tmp/before" "$tmp/after"
        printf "PASS equal normalized records SHA256="
        sha256sum "$tmp/after" | cut -d' ' -f1
    done
done
