#!/usr/bin/env bash
set -euo pipefail
h=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
flags=(-std=c17 -I. -Iinclude -Wall -Wextra -Werror -DOS_AHCI=1 -ffunction-sections -fdata-sections -Wl,--gc-sections)
for cc in gcc clang; do
    opts=(-Oz); if [ "$cc" = gcc ]; then opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all); fi
    "$cc" "${flags[@]}" "${opts[@]}" "$@" "$h/profile.c" -o "$out/$cc"
    printf '%s ' "$cc"
    "$out/$cc"
done
