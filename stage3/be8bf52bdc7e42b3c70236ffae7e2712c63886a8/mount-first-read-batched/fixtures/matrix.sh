#!/bin/bash
set -euo pipefail
files=(src/arch/x86_64/virtio_blk.c src/kernel/module_services.c)
for cc in gcc clang; do
  flags=(-std=c17 -Iinclude -Ibuild/generated -DOS_EXT4_PROBE=1 -DOS_SHELL_TOOLS=1 -DOS_EARLY_ELF=1 -DOS_EXT4_RUN_SAMPLE=0 -Werror -fsyntax-only)
  for field in 0 1;do
    for first in 0 1;do
      "$cc" "${flags[@]}" -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_FIRST="$first" -DOS_DISK_INFO="$field" "${files[@]}"
      echo "$cc: installed first=$first endpoint=$field PASS"
    done
  done
  for profile in '' '-DOS_INSTALLED_PAIR_ENTRY=1' '-DOS_INSTALLED_PAIR_ENTRY=1 -DOS_INSTALLED_PAIR_SYSTEM=1' '-DOS_INSTALLED_PAIR_ENTRY=1 -DOS_INSTALLED_PAIR_SYSTEM=1 -DOS_INSTALLED_PAIR_REVIEW=1';do
    "$cc" "${flags[@]}" -DOS_INSTALLED_SELECTION=1 -DOS_SHELL_INSTALLER=0 -DOS_INSTALLED_PAIR_WATCH=1 $profile "${files[0]}"
    echo "$cc: separate pair watch $profile PASS"
    if "$cc" "${flags[@]}" -DOS_INSTALLED_SELECTION=1 -DOS_SHELL_INSTALLER=0 -DOS_INSTALLED_PAIR_WATCH=1 -DOS_INSTALLED_FIRST=1 $profile "${files[0]}" >"$1" 2>&1;then echo "BUG: mixed pair accepted";exit 1;fi
    grep -q 'pair observation requires the read-only installed driver' "$1"
    echo "$cc: mixed first + pair watch $profile rejected"
  done
done
