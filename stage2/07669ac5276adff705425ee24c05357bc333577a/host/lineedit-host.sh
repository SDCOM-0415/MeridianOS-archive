#!/bin/bash
set -euxo pipefail
export ASAN_OPTIONS=detect_leaks=0
date -u
git rev-parse HEAD
t=$(make -s tools-dir)
base=$(cd "$(dirname "$0")" && pwd)
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
cc -std=c17 -g -O1 -fsanitize=address,undefined -fno-omit-frame-pointer -no-pie -DOS_SHELL_HOST_TEST -Iinclude -Ibuild/generated -I. -I"$t" -Wall -Wextra -Werror "$base/lineedit-check.c" src/kernel/{text,surface,shell,shell_tools,shell_files,tty,locale}.c src/arch/x86_64/platform.c build/host/{tty_input,ramfs,pixel_codec}.o -o "$temp/check-lines"
"$temp/check-lines"
