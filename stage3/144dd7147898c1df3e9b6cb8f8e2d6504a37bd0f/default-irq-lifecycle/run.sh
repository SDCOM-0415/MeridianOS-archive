#!/bin/bash
set -euo pipefail
h=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
for opt in 2 z; do
    rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level="$opt" \
        -D warnings src/kernel/irq.rs -o "$tmp/irq-$opt.o"
    rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level="$opt" \
        --target x86_64-unknown-uefi -D warnings src/kernel/irq.rs -o "$tmp/irq-uefi-$opt.obj"
done
gcc -std=c17 -Wall -Wextra -Werror -O2 -fsanitize=undefined -fno-sanitize-recover=all \
    -Iinclude "$h/irq.c" "$tmp/irq-2.o" -o "$tmp/gcc"
clang -std=c17 -Wall -Wextra -Werror -Oz -Iinclude "$h/irq.c" "$tmp/irq-z.o" -o "$tmp/clang"
for cc in gcc clang; do printf '%s ' "$cc"; "$tmp/$cc"; done
echo 'PASS independent UEFI COFF compilation O2/Oz; no linked PE or guest executed'
