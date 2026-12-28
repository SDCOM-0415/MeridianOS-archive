#!/bin/bash
# From an exclusive trusted main source tree. No firmware, dual output,
# deployment inputs, device or live installer encountered.
set -eu
export VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 LC_ALL=C TZ=UTC
umask 077
dest=$(mktemp -d)
trap 'rm -rf -- "$dest"' EXIT
make -j2 all check
a=build/installed-root
t=$a/mrd-installed-programs
for profile in off uefi dual dual2 uefi2 off2; do
    case "$profile" in
        off*) root=0; both=0;;
        uefi*) root=1; both=0;;
        dual*) root=1; both=1;;
    esac
    echo "RECEIVER $profile"
    make -j2 INSTALLED_ROOT_IMAGE=$root INSTALLED_DUAL_IMAGE=$both installed-root-programs
    sha256sum "$a/kernel.base" "$t"
    test -z "$(find "$a" -name '.gpt.*' -print -quit)"
    if [ -f "$dest/base" ]; then cmp "$a/kernel.base" "$dest/base"; else cp "$a/kernel.base" "$dest/base"; fi
    case "$profile" in
        *2) cmp "$dest/${profile%2}" "$t";;
        *) cp "$t" "$dest/$profile";;
    esac
    if [ "$both" = 1 ]; then
        grep -aFq -- '--dual-image' "$t"
    elif grep -aFq -- '--dual-image' "$t"; then
        echo "unexpected dual image path"; exit 1
    fi
done
for spec in 'INSTALLED_DUAL_IMAGE=2' 'INSTALLED_DUAL_IMAGE=1 INSTALLED_ROOT_IMAGE=0'; do
    if make -n $spec installed-root-programs >"$dest/error" 2>&1; then exit 1; fi
    grep 'INSTALLED_DUAL_IMAGE' "$dest/error"
done
sha256sum build/esp/EFI/BOOT/BOOTX64.EFI build/bios-{mbr,stage2}.bin build/meridian-bios.img
echo 'PASS configs and on/off restoration'
