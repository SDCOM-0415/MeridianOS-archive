#!/bin/bash
set -euo pipefail
common=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1
        NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 INSTALLED_DEFAULTS=1 INSTALLED_COMMAND=1)
tmp=$(mktemp -d)
p=build/installed-root/kernel.base
for flag in 0 1 0; do
    make -j4 "${common[@]}" REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798450000 INSTALLED_SLEEP="$flag" installed-root-base
    if [[ "$flag" == 0 && -f "$tmp/off" ]]; then
        cmp "$p" "$tmp/off"
    elif [[ "$flag" == 0 ]]; then
        cp "$p" "$tmp/off"
    else
        ! cmp -s "$p" "$tmp/off"
    fi
    size=$(wc -c < "$p")
    test "$size" -le 1031680
    printf 'PASS INSTALLED_SLEEP=%s PE bytes=%s SHA256=' "$flag" "$size"
    sha256sum "$p" | cut -d' ' -f1
done
