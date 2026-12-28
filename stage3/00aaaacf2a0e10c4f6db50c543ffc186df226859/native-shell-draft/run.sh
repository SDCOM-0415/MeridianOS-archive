#!/usr/bin/env bash
# Run from the candidate source root. No target executable is run.
set -euo pipefail
qa=$(dirname "$(realpath "$0")")
out=$(mktemp -d)
trap 'rm -f -- "$out/parser.o" "$out/draft-test"; rmdir "$out"' EXIT
rustc --edition=2021 --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort \
      -C codegen-units=1 -D warnings src/user/shell/parse.rs -o "$out/parser.o"
for cc in gcc clang; do
  opts=(-std=c17 -Wall -Wextra -Werror -Isrc/user/shell -Isdk/include -Wl,--gc-sections)
  if [[ $cc == gcc ]]; then opts+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
  else opts+=(-Oz); fi
  for p in stream command output ipc; do
    files=(src/user/shell/{loop,program}.c sdk/src/{bytes,start_data,start_pack,decimal}.c)
    f=()
    if [[ $p != stream ]]; then f+=(-DMRD_INSTALLED_COMMAND=1); fi
    if [[ $p == output || $p == ipc ]]; then
      f+=(-DMRD_INSTALLED_OUTPUT=1)
      files+=(src/user/shell/output.c)
    fi
    if [[ $p == ipc ]]; then f+=(-DMRD_INSTALLED_COMMAND_IPC=1); fi
    for q in plain hostname uptime both; do
      defs=()
      if [[ $q == hostname || $q == both ]]; then defs+=(-DMRD_INSTALLED_HOSTNAME=1); fi
      if [[ $q == uptime || $q == both ]]; then defs+=(-DMRD_INSTALLED_MONOTONIC=1); fi
      "$cc" "${opts[@]}" "${f[@]}" "${defs[@]}" "$qa/draft.c" "${files[@]}" "$out/parser.o" -o "$out/draft-test"
      printf '%s/%s/%s: ' "$cc" "$p" "$q"
      "$out/draft-test"
    done
  done
done
