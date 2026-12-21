#!/bin/sh
# From the MeridianOS source root; pass your own temporary build dir.
set -eu
test -d "$1"
base=$(dirname "$0")
date -u
git rev-parse HEAD
rustc -V
cc --version | head -1
for unit in ramfs fat32 tty_input; do
    rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort \
        -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp src/kernel/"$unit".rs -o "$1/$unit.o"
done
cc -std=c17 -Werror -Wall -Wextra -g -Iinclude -fsanitize=address,undefined -no-pie \
    -fno-sanitize-recover=all -ffunction-sections -fdata-sections -Wl,--gc-sections \
    "$base"/completion.c src/kernel/shell.c src/kernel/shell_files.c src/kernel/tty.c \
    "$1/ramfs.o" "$1/fat32.o" "$1/tty_input.o" -o "$1/completion"
"$1/completion" ram
"$1/completion" fat
