#!/usr/bin/env bash
set -euo pipefail
root=$(pwd)
params=(REPRODUCIBLE=1 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1)
for n in 0 1; do
  for tuple in base-src:0 src:0 src:1 src:0; do
    tree=${tuple%:*}; value=${tuple#*:}; cd "$root/$tree"
    echo "building $tree command $n image $value"
    make -j3 "${params[@]}" INSTALLED_COMMAND="$n" INSTALLED_ROOT_IMAGE="$value" installed-root-programs installed-root-tool
    cd build/installed-root
    sha256sum kernel.base mrd-installed-programs mrd-installed-root
    if [[ $tree == src ]]; then
      baseline="$root/base-src/build/installed-root"
      cmp kernel.base "$baseline/kernel.base"
      cmp mrd-installed-root "$baseline/mrd-installed-root"
      if [[ $value == 0 ]]; then
        cmp mrd-installed-programs "$baseline/mrd-installed-programs"
      else
        python3 "$root/suite/cli.py" mrd-installed-programs "$baseline/mrd-installed-programs" mrd-installed-root
      fi
    fi
  done
done
for tree in base-src src; do
  cd "$root/$tree"
  echo "normal all check $tree"
  make -j3 REPRODUCIBLE=1 all check
done
cd "$root/src"
for f in build/esp/EFI/BOOT/BOOTX64.EFI build/early.img build/meridian-bios.img build/virtio-test.img; do
  cmp "$f" "$root/base-src/$f"
  sha256sum "$f"
done
echo 'PASS matrix'
