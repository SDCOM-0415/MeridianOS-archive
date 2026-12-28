#!/bin/bash
set -euo pipefail
h=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
for cc in gcc clang; do
    for opt in 0 2; do
        "$cc" -std=c17 -O"$opt" -mgeneral-regs-only -mno-red-zone -Werror -Wall -Wextra \
            -Iinclude "$h/fx.c" "$h/fx.S" src/arch/x86_64/{thread_context.S,fpu.c} \
            -Wl,-z,noexecstack -o "$tmp/run"
        printf '%s -O%s ' "$cc" "$opt"
        "$tmp/run"
    done
done
# Assemble deployed entry and IRQ/switch objects without executing them.
for target in x86_64-unknown-linux-gnu x86_64-w64-windows-gnu; do
    for unit in native_entry interrupt_entry thread_context; do
        clang --target="$target" -DOS_NATIVE_GATE=1 -DOS_EARLY_RUN=0 \
            -c "src/arch/x86_64/$unit.S" -o "$tmp/$unit.o"
        llvm-objdump -d -r "$tmp/$unit.o" > "$tmp/$unit.txt"
    done
    for item in "thread_context 1 1" "interrupt_entry 1 2" "native_entry 2 2"; do
        read -r unit saves restores <<<"$item"
        test "$(grep -c 'fxsave64' "$tmp/$unit.txt")" = "$saves"
        test "$(grep -c 'fxrstor64' "$tmp/$unit.txt")" = "$restores"
    done
    grep -q 'os_x86_native_interrupt_v1' "$tmp/interrupt_entry.txt"
    grep -q 'os_x86_clean_fx_v1' "$tmp/thread_context.txt"
    grep -q 'iretq' "$tmp/native_entry.txt"
    echo "$target: PASS target assembly save/restore and interrupt route shapes only"
done
