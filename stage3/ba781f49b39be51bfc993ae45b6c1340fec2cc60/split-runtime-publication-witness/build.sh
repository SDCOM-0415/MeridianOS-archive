set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(cd "${MERIDIAN_SRC:?}" && pwd -P)
for selected in split legacy; do
 d="$selected-${TARGET_KIND:-host}"; mkdir -p "$d"; cd "$d"
 if test "$selected" = split; then feature=(--cfg os_home_split_root); else feature=(); fi
 if test "${TARGET_KIND:-host}" = coff; then target=(--target x86_64-unknown-uefi -C panic=abort -C no-redzone=yes); else target=(); fi
 r=(rustc --edition=2021 --crate-type=rlib -D warnings -C opt-level=2 -C codegen-units=1 "${target[@]}" -L dependency=.)
 "${r[@]}" --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 "$src/src/resources/installed_root.rs" -o libmeridian_installed_root.rlib
 "${r[@]}" --crate-name meridian_home --cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_home_output --cfg os_home_callbacks "${feature[@]}" "$src/src/kernel/ext4_probe.rs" -o libmeridian_home.rlib
 "${r[@]}" --crate-name meridian_provider --cfg os_home_provider --cfg os_home_pair --cfg os_home_callbacks "${feature[@]}" --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_home=libmeridian_home.rlib "$src/src/kernel/partuuid.rs" -o libmeridian_provider.rlib
 printf '%s %s libraries compiled\n' "$selected" "${TARGET_KIND:-host}"
 cd ..
done
