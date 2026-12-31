#!/usr/bin/env bash
set -eu
ulimit -c 0
base=build/native-logind/obj
d=$(mktemp -d)
trap 'rm -rf -- "$d"' EXIT
if test -f "$base/profile" && test "$(cat "$base/profile")" = verifier; then p=1; else p=0; fi
printf 'entry verifier=%d ' "$p"
for cc in gcc clang; do
    "$cc" --version | head -n1
    "$cc" -DWORKER="$p" -std=c17 -Wall -Wextra -Werror -O2 -Isdk/include -fno-omit-frame-pointer \
        -fsanitize=undefined -fno-sanitize-recover=all -c "$(dirname "$0")/entry.c" -o "$d/entry.o"
    gcc -fsanitize=undefined "$d/entry.o" \
        "$base"/{native.o,bytes.o,start_data.o,liblogind.rlib,libfirst_account.rlib} \
        -Wl,--gc-sections -Wl,--defsym=memset=meridian_memset_v1 -Wl,--defsym=memcmp=meridian_memcmp_v1 -Wl,--defsym=memcpy=meridian_memcpy_v1 -o "$d/entry"
    "$d/entry"
done
