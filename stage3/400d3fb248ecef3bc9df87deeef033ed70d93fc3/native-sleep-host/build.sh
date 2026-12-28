#!/bin/bash
set -euo pipefail
root=$(pwd)
before=$(cd "$1" && pwd)
logs=$(cd "$2" && pwd)
common=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1
        NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 INSTALLED_DEFAULTS=1 INSTALLED_COMMAND=1)
p=build/installed-root/boot
common_targets=(build/obj/src/kernel/native_abi.rs.obj "$p/process.obj" native-mrdargs native-mrdsh-command)
(cd "$before" && make -j2 "${common[@]}" "${common_targets[@]}")
(cd "$root" && make -j2 "${common[@]}" INSTALLED_SLEEP=0 "${common_targets[@]}")
for f in build/obj/src/kernel/native_abi.rs.obj "$p/process.obj" build/native-mrdargs/mrdargs build/native-mrdsh-command/mrdsh; do
    cmp "$f" "$before/$f"
done
echo 'PASS four disabled objects/ELFs byte-identical'
make -j2 "${common[@]}" INSTALLED_SLEEP=1 "$p/sleep-abi.obj" "$p/process.obj"
cp "$p/process.obj" "$logs/sleep-on.obj"
llvm-objdump --syms "$p/process.obj" | grep -E '(wake_sleep|SLEEP_QUEUE|os_thread_park_v1|os_thread_wake_v1)'
! cmp -s "$p/process.obj" "$before/$p/process.obj"
make -j2 "${common[@]}" INSTALLED_SLEEP=1 INSTALLED_COMMAND_IPC=1 INSTALLED_HOSTNAME=1 INSTALLED_MONOTONIC=1 \
    "$p/hostname-monotonic-sleep-abi.obj" "$p/process.obj"
make -j2 "${common[@]}" INSTALLED_SLEEP=0 "$p/process.obj"
cmp "$p/process.obj" "$before/$p/process.obj"
echo 'PASS disabled → enabled → combined → disabled route'
