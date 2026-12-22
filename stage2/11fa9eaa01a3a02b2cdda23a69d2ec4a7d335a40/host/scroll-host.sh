#!/bin/sh
# Run in the main checkout, with the baseline commit available locally.
set -eu
base=73235d2f4a09ceaabecadd687c2d16cf44eec4ad
src=$(dirname "$0")
tmp=$(mktemp -d)
trap 'rm -f "$tmp"/reference.c "$tmp"/ref.o "$tmp"/pixel.o "$tmp"/test; rmdir "$tmp"' EXIT
git show "$base":src/kernel/text.c > "$tmp"/reference.c
flags="-Wall -Wextra -Werror -g -O2 -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer -Iinclude -Isrc/kernel"
cc --version | head -1
c++ -std=c++17 $flags -c src/ui/pixel_codec.cpp -o "$tmp"/pixel.o
for locale in 1 0; do
    cc -std=c17 $flags -DOS_SHELL_LOCALE=$locale -Dos_text_init=reference_init \
       -Dos_text_hide=reference_hide -Dos_text_show=reference_show -Dos_text_clear=reference_clear \
       -Dos_text_put=reference_put -Dos_text_replay_line=reference_replay_line \
       -c "$tmp"/reference.c -o "$tmp"/ref.o
    cc -std=c17 $flags -no-pie -DOS_SHELL_LOCALE=$locale -Wl,--wrap=os_surface_fill \
       "$src"/scroll-host.c src/kernel/text.c src/kernel/surface.c "$tmp"/ref.o "$tmp"/pixel.o \
       -o "$tmp"/test
    ASAN_OPTIONS=detect_leaks=0 "$tmp"/test "$@"
done
