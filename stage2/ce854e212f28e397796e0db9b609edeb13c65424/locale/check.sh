#!/bin/bash
set -eu
base=$(cd "$(dirname "$0")" && pwd)
c++ -Iinclude -std=c++17 -c src/ui/pixel_codec.cpp -o "$base/pixel.o"
gcc -Iinclude -std=c17 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-omit-frame-pointer -no-pie -O1 "$base"/locale_probe.c src/kernel/{locale,text,surface}.c "$base/pixel.o" -o "$base/locale"
ASAN_OPTIONS=detect_leaks=0 "$base/locale"
