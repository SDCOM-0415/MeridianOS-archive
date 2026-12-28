#!/usr/bin/env bash
set -euo pipefail
qa=$(dirname "$(realpath "$0")")
out=$(mktemp -d)
trap 'rm -f -- "$out/parser.o" "$out/instances"; rmdir "$out"' EXIT
rustc --edition=2021 --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort \
      -C codegen-units=1 -D warnings src/user/shell/parse.rs -o "$out/parser.o"
for cc in gcc clang; do
    opts=(-std=c17 -Wall -Wextra -Werror -Isrc/user/shell -Isdk/include)
    if [[ $cc == gcc ]]; then opts+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
    else opts+=(-Oz); fi
    "$cc" "${opts[@]}" "$qa/instances.c" src/user/shell/loop.c \
       sdk/src/{bytes,start_data,start_pack,decimal}.c "$out/parser.o" -o "$out/instances"
    printf '%s: ' "$cc"
    "$out/instances"
done
