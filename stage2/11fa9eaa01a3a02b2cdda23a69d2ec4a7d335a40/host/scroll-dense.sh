#!/bin/sh
set -eu
base=73235d2f4a09ceaabecadd687c2d16cf44eec4ad
src=$(dirname "$0")
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/reference.c "$tmp"/pixel.o "$tmp"/dense; rmdir "$tmp"' EXIT
git show "$base":src/kernel/text.c > "$tmp"/reference.c
flags="-Wall -Wextra -Werror -g -O2 -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer -Iinclude -Isrc/kernel"
c++ -std=c++17 $flags -c src/ui/pixel_codec.cpp -o "$tmp"/pixel.o
for input in "$tmp"/reference.c src/kernel/text.c; do
    cc -std=c17 $flags -no-pie -Wl,--wrap=os_surface_fill "$src"/scroll-dense.c \
       "$input" src/kernel/surface.c "$tmp"/pixel.o -o "$tmp"/dense
    if [ "$input" = src/kernel/text.c ]; then
        echo 'After:'
        ASAN_OPTIONS=detect_leaks=0 "$tmp"/dense
    else
        echo 'Before:'
        ASAN_OPTIONS=detect_leaks=0 "$tmp"/dense --baseline
    fi
done
