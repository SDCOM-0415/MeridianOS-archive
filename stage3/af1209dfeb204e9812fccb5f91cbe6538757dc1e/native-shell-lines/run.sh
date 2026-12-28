#!/usr/bin/env bash
set -eu -o pipefail
q=$(dirname "$(realpath "$0")")
o=$(mktemp -d)
trap 'rm -f -- "$o/parse.o" "$o/lines"; rmdir "$o"' EXIT
rustc --edition=2021 --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort \
   -C codegen-units=1 -D warnings src/user/shell/parse.rs -o "$o/parse.o"
for cc in gcc clang; do
   flags=(-std=c17 -Wall -Wextra -Werror -Isrc/user/shell -Isdk/include -Wl,--gc-sections)
   if [[ $cc == gcc ]]; then flags+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
   else flags+=(-Oz); fi
   for mode in plain query; do
      opts=()
      if [[ $mode == query ]]; then
         opts+=(-DMRD_INSTALLED_HOSTNAME=1 -DMRD_INSTALLED_MONOTONIC=1)
      fi
      "$cc" "${flags[@]}" "${opts[@]}" "$q/lines.c" src/user/shell/{loop,program}.c \
        sdk/src/{bytes,start_data,start_pack,decimal}.c "$o/parse.o" -o "$o/lines"
      printf '%s %s: ' "$cc" "$mode"
      "$o/lines"
   done
done
