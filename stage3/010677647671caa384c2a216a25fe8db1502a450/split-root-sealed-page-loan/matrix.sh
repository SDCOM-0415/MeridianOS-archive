set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(cd "${MERIDIAN_SRC:?}" && pwd -P)
for opt in 0 2; do
 r=(rustc --edition=2021 -C opt-level=$opt -D warnings -L dependency=.)
 "${r[@]}" --crate-type=rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 "$src/src/resources/installed_root.rs" -o libmeridian_installed_root.rlib
 "${r[@]}" --crate-type=rlib --crate-name meridian_pair_reader --cfg os_home_pair_entry --cfg os_home_pair_split_identity --cfg os_installed_system --cfg os_home_pair_split_root_loan --extern meridian_installed_root=libmeridian_installed_root.rlib "$src/src/kernel/ext4_probe.rs" -o libmeridian_pair_reader.rlib
 "${r[@]}" --crate-type=rlib --crate-name meridian_provider --cfg os_home_pair --cfg os_home_pair_watch --cfg os_home_pair_entry --cfg os_home_pair_split_identity --cfg os_home_pair_admission --cfg os_home_pair_split_root_loan --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib "$src/src/kernel/partuuid.rs" -o libmeridian_provider.rlib
 for role in enrollment custody; do
  "${r[@]}" --crate-type=rlib --crate-name "meridian_pair_$role" --extern meridian_provider=libmeridian_provider.rlib "$role.rs" -o "libmeridian_pair_$role.rlib"
 done
 "${r[@]}" root-loan-host.rs --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_provider=libmeridian_provider.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib --extern meridian_pair_enrollment=libmeridian_pair_enrollment.rlib --extern meridian_pair_custody=libmeridian_pair_custody.rlib -o host
 for c in good swap two-reads backwards unaligned end free-page gate-loss home-link-changed root-changed short-root read-withdrawal after-copy post-record no-plan no-custody independent-plans-disagree driver-reject no-enrollment-site bad-stamps lock-home bad-gpt bad-boot wrong-uuid short-home bad-crc withdrawal post-gpt stale-queue; do
   printf 'O%s: ' "$opt"; ./host "$c"
 done
done
