#!/bin/bash
set -eu
vars=( PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 INSTALLED_DEFAULTS=1 )
for f in '' -command -output -ipc; do
 opts=(); case "$f" in
    -command) opts=(INSTALLED_COMMAND=1);;
    -output) opts=(INSTALLED_COMMAND=1 INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1);;
    -ipc) opts=(INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1);;
 esac
 for s in -hostname -uptime -hostname-uptime; do
    case "$s" in
        -hostname) query=(INSTALLED_HOSTNAME=1);;
        -uptime) query=(INSTALLED_MONOTONIC=1);;
        -hostname-uptime) query=(INSTALLED_HOSTNAME=1 INSTALLED_MONOTONIC=1);;
    esac
    make -j2 "${vars[@]}" "${opts[@]}" "${query[@]}" "build/native-mrdsh$f$s/mrdsh"
 done
done
