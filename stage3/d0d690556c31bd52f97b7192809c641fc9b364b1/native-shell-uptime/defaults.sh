#!/usr/bin/env bash
set -euo pipefail
out=$1
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check sdk-dist iso usb \
  native-shell native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc \
  native-deviced native-init native-logind native-mountd native-mrdargs native-mrdargs-ipc
(
  cd build
  sha256sum esp/EFI/BOOT/BOOTX64.EFI meridian-bios.img live/BOOTX64.EFI MeridianOS-x86_64.iso \
    MeridianOS-x86_64-usb.img virtio-test.img native-shell/shell.o native-mrdsh{,-command,-output,-ipc}/mrdsh \
    native-{mrdargs,mrdargs-ipc}/mrdargs native-deviced/deviced native-init/init native-logind/logind native-mountd/mountd
  find sdk-dist -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum
) > "$out"
