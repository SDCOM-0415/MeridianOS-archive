#!/bin/bash
# Isolated host-only non-deployable prerequisite. Use a clean current tree.
set -euo pipefail
export LC_ALL=C TZ=UTC
unset MRD_PS2_TARGET MRD_SEALED_BYTES MRD_SEALED_SHA256 MRD_COMMAND_GENERATION_V1
T=$(cd "$(dirname -- "$0")" && pwd -P)
W=$1
test ! -e "$W"
mkdir -m700 "$W"
W=$(cd "$W" && pwd -P)
test "$(git rev-parse HEAD)" = dea1489d2a4c23db646de3f2ef76b700d24e5eec
test -z "$(git status --porcelain --untracked-files=normal)"
test ! -e build
git rev-parse HEAD 'HEAD^{tree}'
rustc -V
clang --version | sed -n '1p'
nasm -v
make --version | sed -n '1p'
flags=(VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1
  NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1
  NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1
  INSTALLED_MOUNT_TRACE=1 INSTALLED_ROOT_IMAGE=1 INSTALLED_PS2=0 INSTALLED_TRUST_RDSEED=0)
# No BIOS template/ISO, no volume, generation, secret or input-channel approval.
make -j2 "${flags[@]}" installed-root-programs >"$W/build.log" 2>&1 || {
  tail -12 "$W/build.log" >&2
  exit 1
}
echo 'host production build: OK'
cp src/resources/install_pe.rs "$W/"
cp "$T/read_inputs.rs" "$W/"
rustc --edition=2021 -Dwarnings --cfg mrd_offline_root \
 --extern meridian_installed_root=build/installed-root/libmeridian_installed_root.rlib \
 --extern meridian_elf=build/installed-root/libmeridian_elf.rlib \
 "$W/read_inputs.rs" -o "$W/read_inputs"
"$W/read_inputs"
python3 "$T/check.py" "$W" "${flags[@]}"
git diff --quiet HEAD
