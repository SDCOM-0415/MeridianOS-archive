#!/usr/bin/env bash
# Run from source tree. Host C/Rust source only: no target executable.
set -euo pipefail
here=$(dirname "$(realpath "$0")")
out=$(mktemp -d)
ln -s "$PWD" "$out/mrd"
cp "$here/leaf.rs" "$out/"
r=(--edition=2021 --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort -C codegen-units=1 -D warnings)
rustc "${r[@]}" src/user/shell/parse.rs -o "$out/parse.o"
rustc "${r[@]}" src/kernel/clock.rs -o "$out/clock.o"
rustc "${r[@]}" "$out/leaf.rs" -o "$out/leaf.o"
for cc in gcc clang; do
  f=(-std=c17 -Wall -Wextra -Werror -I src/user/shell -I sdk/include -Wl,--gc-sections)
  if [[ $cc == gcc ]]; then f+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all); else f+=(-Oz); fi
  for p in stream command output ipc; do
    flags=()
    objects=(src/user/shell/{loop,program}.c sdk/src/{bytes,start_data,start_pack,decimal}.c)
    if [[ $p != stream ]]; then flags+=(-DMRD_INSTALLED_COMMAND=1); fi
    if [[ $p == output || $p == ipc ]]; then flags+=(-DMRD_INSTALLED_OUTPUT=1); objects+=(src/user/shell/output.c); fi
    if [[ $p == ipc ]]; then flags+=(-DMRD_INSTALLED_COMMAND_IPC=1); fi
    for host in 0 1; do
      for clock in 0 1; do
        extra=()
        if ((host)); then extra+=(-DMRD_INSTALLED_HOSTNAME=1); fi
        if ((clock)); then extra+=(-DMRD_INSTALLED_MONOTONIC=1); fi
        "$cc" "${f[@]}" "${flags[@]}" "${extra[@]}" "$here/host.c" "${objects[@]}" "$out"/{parse,clock,leaf}.o -o "$out/verify"
        printf '%s %s hostname=%s uptime=%s ' "$cc" "$p" "$host" "$clock"
        "$out/verify"
      done
    done
  done
done
