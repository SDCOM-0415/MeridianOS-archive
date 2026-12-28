#!/usr/bin/env bash
# Invoke from a clean Meridian OS root; logs go under the named temporary directory.
set -eu
out=$1
label=$2
shift 2
make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 "$@" all check iso usb >"$out/$label.log" 2>&1 || { tail -10 "$out/$label.log" | cut -c1-220; exit 1; }
files=(build/esp/EFI/BOOT/BOOTX64.EFI build/meridian-bios.img build/virtio-test.img build/live/BOOTX64.EFI
       build/*iso build/*usb.img)
case "$label" in
    *-default) ;;
    *) files+=(build/native-parent.elf build/native-child.elf);;
esac
sha256sum "${files[@]}" >"$out/$label.sha"
printf '%s\n' "$label"
stat -c '%n %s' "${files[@]}"
tail -4 "$out/$label.log"
