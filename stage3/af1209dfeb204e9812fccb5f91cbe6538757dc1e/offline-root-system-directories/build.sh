#!/bin/sh
set -eu
out=$1
shift
mkdir -p "$out"
make -j2 "$@" all check installed-root-tool installed-root-programs
(cd build && sha256sum esp/EFI/BOOT/BOOTX64.EFI meridian-bios.img virtio-test.img early.img installed-root/kernel.base native-mrdsh/mrdsh native-deviced/deviced native-mountd/mountd native-logind/logind native-init/init installed-root/mrd-installed-root installed-root/mrd-installed-programs) > "$out/outputs"
