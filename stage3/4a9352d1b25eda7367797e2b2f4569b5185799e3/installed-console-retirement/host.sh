#!/bin/bash
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
python3 -B "$here/fixture.py" >"$tmp/fixture.c"
for cc in gcc clang; do
 for opt in 0 2; do
  "$cc" -std=c17 -O"$opt" -Wall -Wextra -Werror "$tmp/fixture.c" -o "$tmp/run"
  printf '%s O%s ' "$cc" "$opt"
  "$tmp/run"
 done
done
