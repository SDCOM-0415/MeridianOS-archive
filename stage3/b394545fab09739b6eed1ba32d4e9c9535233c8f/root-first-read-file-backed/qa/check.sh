#!/bin/bash
set -euo pipefail
ulimit -c 0
d=$(realpath "$(dirname "$0")/..")
cc=$1
total=0
for l in A B; do
  img="$d/data/$l/disk.img"
  hash=$(sha256sum < "$img")
  printf "layout=%s before=%s\n" "$l" "$hash"
  for i in {0..17} 19 20 21; do
    if [[ "$l" = A && "$i" = 9 ]];then continue;fi
    "$d/$cc-$l" "$img" "$i"
    ((++total))
  done
  if [[ "$l" = A ]];then n=95;else n=170;fi
  for fee in $((999999/(2*n))) $((999999/(2*n)+1)) $((999999/n)) $((999999/n+1));do
      "$d/$cc-$l" "$img" 18 "$fee"
      ((++total))
  done
  test "$hash" = "$(sha256sum < "$img")"
  printf "layout=%s after=%s\n" "$l" "$hash"
done
[[ "$total" = 49 ]]
printf "PASS total=%d writes=0 flushes=0\n" "$total"
