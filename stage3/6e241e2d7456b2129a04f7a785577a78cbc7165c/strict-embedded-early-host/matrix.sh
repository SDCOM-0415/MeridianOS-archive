#!/bin/bash
# Usage: bash matrix.sh BASE_CHECKOUT CHANGED_CHECKOUT NEW_DIRECTORY
# Configure the project's pinned toolchain and checked tools first.
set -euo pipefail
umask 077
old=$(realpath "$1"); new=$(realpath "$2"); dst=$(realpath -m "$3")
mydir=$(cd "$(dirname "$0")" && pwd)
mkdir "$dst"
export SOURCE_DATE_EPOCH=1798050328
for stage in before candidate; do
    if [[ $stage == before ]]; then cd "$old"; else cd "$new"; fi
    for ab in 00 01 11 10 00b; do
        d="$dst/$stage-$ab"
        mkdir "$d"
        make -j3 REPRODUCIBLE=1 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_COMMAND="${ab:0:1}" INSTALLED_ROOT_IMAGE="${ab:1:1}" installed-root-programs installed-root-tool >"$d/build.log" 2>&1
        cp build/early.img build/installed-root/{kernel.base,mrd-installed-programs,mrd-installed-root} "$d/"
        (cd "$d"; echo "$stage-$ab"; sha256sum build.log early.img kernel.base mrd-installed-*)
    done
done
make -j3 REPRODUCIBLE=1 all check >"$dst/check.log" 2>&1
python3 "$mydir/verify.py" "$dst"
bash "$mydir/exercise.sh" "$new" "$dst/unit" "$dst/candidate-01" "$dst/candidate-11"
