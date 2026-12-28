#!/bin/bash
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d);trap 'rm -rf "$tmp"' EXIT
python3 -B "$here/module-footer.py" >"$tmp/fixture.c"
for cc in gcc clang; do
  for flag in 0 1; do
    "$cc" -std=c17 -Wall -Wextra -Werror -DOS_MODULE_STOP_DIAG="$flag" -Iinclude "$tmp/fixture.c" -o "$tmp/run"
    printf '%s flag=%s ' "$cc" "$flag"; "$tmp/run"
  done
done
