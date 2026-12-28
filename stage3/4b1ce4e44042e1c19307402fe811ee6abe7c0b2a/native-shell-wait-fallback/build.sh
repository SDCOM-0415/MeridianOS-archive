#!/bin/bash
set -euo pipefail
make -j2 native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc native-mrdargs native-mrdargs-ipc
common=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1
        NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 INSTALLED_DEFAULTS=1)
for f in '' -command -output -ipc; do
    extra=()
    case "$f" in
        -command) extra=(INSTALLED_COMMAND=1);;
        -output) extra=(INSTALLED_COMMAND=1 INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1);;
        -ipc) extra=(INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1);;
    esac
    for q in -hostname -uptime -hostname-uptime; do
        flags=()
        if [[ $q == *hostname* ]]; then flags+=(INSTALLED_HOSTNAME=1); fi
        if [[ $q == *uptime* ]]; then flags+=(INSTALLED_MONOTONIC=1); fi
        make -j2 "${common[@]}" "${extra[@]}" "${flags[@]}" "build/native-mrdsh$f$q/mrdsh"
    done
done
