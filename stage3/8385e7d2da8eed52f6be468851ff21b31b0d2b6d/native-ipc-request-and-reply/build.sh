#!/bin/bash
# Run in both baseline and candidate trees. RUSTC targets x86_64-unknown-none.
set -euo pipefail
for c in gcc g++ clang clang++ rustc ld.lld; do "$c" --version | head -1; done
make -j2 sdk-dist sdk-sysroot native-mrdargs native-mrdargs-ipc native-mrdsh \
    native-mrdsh-command native-mrdsh-output native-mrdsh-ipc native-init native-logind native-storage-services
common=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1
        NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 INSTALLED_DEFAULTS=1)
for profile in '' -command -output -ipc; do
    extra=()
    case "$profile" in
        -command) extra=(INSTALLED_COMMAND=1);;
        -output) extra=(INSTALLED_COMMAND=1 INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1);;
        -ipc) extra=(INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1);;
    esac
    for query in -hostname -uptime -hostname-uptime; do
        flags=()
        if [[ $query == *hostname* ]]; then flags+=(INSTALLED_HOSTNAME=1); fi
        if [[ $query == *uptime* ]]; then flags+=(INSTALLED_MONOTONIC=1); fi
        make -j2 "${common[@]}" "${extra[@]}" "${flags[@]}" "build/native-mrdsh$profile$query/mrdsh"
    done
done
for sdk in build/sdk-dist build/sdk-sysroot/usr; do
    cmp sdk/include/meridian/native.h "$sdk/include/meridian/native.h"
    cmp sdk/rust/native_v1.rs "$sdk/share/meridian/rust/native_v1.rs"
done
for opt in 2 z; do
    for target in x86_64-unknown-linux-gnu x86_64-unknown-uefi x86_64-unknown-none; do
        rc=rustc
        if [[ "$target" == x86_64-unknown-none ]]; then rc="${RUSTC:-rustc}"; fi
        "$rc" --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C no-redzone=yes \
          -C opt-level="$opt" --target "$target" src/kernel/native_abi.rs -o "build/abi-$target-$opt.o"
    done
done
sha256sum build/native-{mrdargs*/mrdargs,mrdsh*/mrdsh,init/init,logind/logind,mountd/mountd,deviced/deviced} build/abi-*.o
wc -c build/native-mrdargs*/mrdargs build/native-mrdsh*/mrdsh
