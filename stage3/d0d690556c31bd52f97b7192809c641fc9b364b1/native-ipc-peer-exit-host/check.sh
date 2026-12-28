#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$(realpath "$0")")
out=$(mktemp -d)
r=(--edition=2021 --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort -C codegen-units=1 -D warnings)
rustc "${r[@]}" --cfg os_native_context --cfg os_native_handles src/kernel/process.rs -o "$out/process.o"
rustc "${r[@]}" src/kernel/native_abi.rs -o "$out/abi.o"
rustc "${r[@]}" src/kernel/ipc.rs -o "$out/ipc.o"
for cc in gcc clang; do
  flags=(-std=c17 -Wall -Wextra -Werror -Iinclude -Isrc/kernel -Isdk/include -Wl,--gc-sections)
  if [[ $cc == gcc ]]; then flags+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all); else flags+=(-Oz); fi
  "$cc" "${flags[@]}" "$here/exit-close.c" "$out"/{process,abi,ipc}.o -o "$out/check"
  printf '%s ' "$cc"
  "$out/check"
done
