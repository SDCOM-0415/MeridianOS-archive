#!/bin/bash
set -eu
t=$(cd "$(dirname "$0")" && pwd)
work=$1
cc=$2
mkdir -p "$work"
flags=(-std=c17 -I. -Iinclude -Ibuild/generated -DOS_INSTALLED_FIRST=1 -DOS_INSTALLED_SELECTION=1 -DOS_SHELL_TOOLS=1 -DOS_EXT4_PROBE=1 -DOS_EXT4_RUN_SAMPLE=0 -DOS_EARLY_ELF=1 -ffunction-sections -fdata-sections -Wall -Wextra -Werror -Wno-unused-function -Wno-unused-const-variable)
if [[ $cc == gcc ]]; then flags+=(-O2 -fsanitize=undefined -fno-sanitize-recover=all);else flags+=(-Oz);fi
for c in "$t/io.c" "$t/modules.c" src/boot/installed/reader.c src/vendor/bearssl/{sha2small,dec32be,enc32be}.c;do
 "$cc" "${flags[@]}" -c "$c" -o "$work/$(basename "$c" .c).o"
done
