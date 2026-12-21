#!/bin/sh
set -eu
d=$(dirname "$0")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
c++ -std=c++17 -ffreestanding -fno-exceptions -fno-rtti -Iinclude -Wall -Wextra -Werror -c src/ui/pixel_codec.cpp -o "$tmp/codec.o"
for locale in 0 1; do
    cc -std=c17 -DOS_SHELL_LOCALE=$locale -Iinclude -Isrc/kernel -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all -fno-pie -no-pie "$d/test_text.c" src/kernel/text.c src/kernel/surface.c "$tmp/codec.o" -o "$tmp/test"
    ASAN_OPTIONS=detect_leaks=0 "$tmp/test"
done
