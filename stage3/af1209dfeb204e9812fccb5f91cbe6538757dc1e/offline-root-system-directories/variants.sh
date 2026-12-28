#!/bin/bash
set -eu
# Invoke from the new checkout. No media, device, plan or credentials.
base=$(cd "$1" && pwd)
out=$(cd "$2" && pwd)
qa=$(cd "$(dirname "$0")" && pwd)
program=build/installed-root/mrd-installed-programs
prepare(){
    local name=$1; shift
    make -j2 installed-root-tool installed-root-programs "$@" > "$out/$name.log" 2>&1
    sha256sum "$program" build/installed-root/kernel.base build/early.img
}
(cd "$base"; prepare old-vanilla)
prepare new-vanilla
python3 "$qa/cli.py" "$base" --no-image
python3 "$qa/check-tools.py" "$base/$program" "$program" "$base"
export PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1
export NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 INSTALLED_AUTHORITY=1
export INSTALLED_LOGIN_FILES=1 INSTALLED_ROOT_IMAGE=1 INSTALLED_COMMAND=1 INSTALLED_DUAL_IMAGE=1
(cd "$base"; prepare old-combined)
prepare new-combined INSTALLED_ROOT_DIRS=1
python3 "$qa/cli.py" "$base" --combined
python3 "$qa/run.py" --dirs --command --login
cmp "$base/build/installed-root/kernel.base" build/installed-root/kernel.base
cmp "$base/build/early.img" build/early.img
prepare off-combined INSTALLED_ROOT_DIRS=0
python3 "$qa/cli.py" "$base" --combined
python3 "$qa/run.py" --command --login
python3 "$qa/check-tools.py" "$base/$program" "$program" "$base"
