#!/bin/bash
# Run from the built candidate's root, with an independent pristine source tree.
set -euo pipefail
here=$(pwd -P)
pristine=$(cd "${1:?expected baseline directory}" && pwd -P)
[[ "$pristine" != "$here" && -f "$pristine/src/kernel/process.rs" ]]
out=$(mktemp -d)
for prog in mrdsh deviced init logind mountd; do
  digest=$(sha256sum < "build/native-$prog/$prog")
  export "MERIDIAN_DEPLOYED_${prog^^}_SHA256=${digest%% *}"
done
export MERIDIAN_NATIVE_CLOCK="$here/build/native-clock.elf" MERIDIAN_NATIVE_PARENT="$here/build/native-parent.elf" MERIDIAN_NATIVE_CHILD="$here/build/native-child.elf"
args=(--edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp --target x86_64-unknown-uefi -C no-redzone=yes -C opt-level=s --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks --cfg os_native_handles --cfg os_native_streams --cfg os_native_sessions)
for enabled in 0 1; do
  cfg=()
  if [[ $enabled = 1 ]]; then cfg+=(--cfg os_installed_authority --cfg os_installed_mount_trace); fi
  for candidate in pristine src; do
    src=$here
    if [[ $candidate = pristine ]]; then src=$pristine; fi
    (cd "$src" && rustc "${args[@]}" "${cfg[@]}" src/kernel/process.rs -o "$out/$candidate-$enabled.obj")
    (cd "$out" && sha256sum "$candidate-$enabled.obj")
  done
  (cd "$out" && cmp "pristine-$enabled.obj" "src-$enabled.obj")
done
