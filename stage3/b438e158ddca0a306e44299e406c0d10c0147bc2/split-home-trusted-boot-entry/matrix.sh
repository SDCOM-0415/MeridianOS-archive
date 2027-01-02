set -euo pipefail
# Rust 1.85.1 and the host OpenSSL development library must be available.
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(cd "${MERIDIAN_SRC:?Set MERIDIAN_SRC to the checked-out source}" && pwd -P)
for opt in 0 2; do
 r=(rustc --edition=2021 -C opt-level=$opt -D warnings -L dependency=.)
 "${r[@]}" --crate-type=rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 "$src/src/resources/installed_root.rs" -o libmeridian_installed_root.rlib
 "${r[@]}" --crate-type=rlib --crate-name meridian_pair_reader --cfg os_home_pair_entry --cfg os_home_pair_split_identity --cfg os_installed_system --extern meridian_installed_root=libmeridian_installed_root.rlib "$src/src/kernel/ext4_probe.rs" -o libmeridian_pair_reader.rlib
 "${r[@]}" --crate-type=rlib --crate-name meridian_provider --cfg os_home_pair --cfg os_home_pair_watch --cfg os_home_pair_entry --cfg os_home_pair_split_identity --cfg os_home_pair_admission --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib "$src/src/kernel/partuuid.rs" -o libmeridian_provider.rlib
 for role in enrollment custody; do
  "${r[@]}" --crate-type=rlib --crate-name "meridian_pair_$role" --extern meridian_provider=libmeridian_provider.rlib "$role.rs" -o "libmeridian_pair_$role.rlib"
 done
 "${r[@]}" --crate-type=rlib --crate-name meridian_pair_boot --cfg os_installed_pair_review --cfg os_pair_sources --cfg os_pair_admission --cfg os_pair_controller --cfg os_pair_split_identity --extern meridian_provider=libmeridian_provider.rlib --extern meridian_pair_enrollment=libmeridian_pair_enrollment.rlib --extern meridian_pair_custody=libmeridian_pair_custody.rlib "$src/src/boot/installed/pair.rs" -o libmeridian_pair_boot.rlib
 "${r[@]}" host.rs --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_provider=libmeridian_provider.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib --extern meridian_pair_boot=libmeridian_pair_boot.rlib --extern meridian_pair_enrollment=libmeridian_pair_enrollment.rlib --extern meridian_pair_custody=libmeridian_pair_custody.rlib -o host
 for c in good swap no-plan no-custody independent-plans-disagree driver-reject no-enrollment-site bad-stamps lock-home bad-gpt bad-boot wrong-uuid short-home bad-crc withdrawal late-withdrawal post-gpt; do
   printf 'O%s: ' "$opt"; ./host "$c"
 done
done
