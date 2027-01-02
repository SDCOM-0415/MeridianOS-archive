set -euo pipefail
: "Use Rust 1.85.1 on PATH and the host OpenSSL development library."
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(cd "${MERIDIAN_SRC:?Set MERIDIAN_SRC to this checked out source}" && pwd -P)
for opt in 0 2; do
  r=(rustc --edition=2021 -C opt-level=$opt -D warnings -L dependency=.)
  "${r[@]}" --crate-type=rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 "$src/src/resources/installed_root.rs" -o libmeridian_installed_root.rlib
  "${r[@]}" --crate-type=rlib --crate-name meridian_pair_reader --cfg os_home_pair_entry --cfg os_home_pair_split_identity --cfg os_installed_system --extern meridian_installed_root=libmeridian_installed_root.rlib "$src/src/kernel/ext4_probe.rs" -o libmeridian_pair_reader.rlib
  "${r[@]}" --crate-type=rlib --crate-name meridian_provider --cfg os_home_pair --cfg os_home_pair_watch --cfg os_home_pair_entry --cfg os_home_pair_split_identity --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib "$src/src/kernel/partuuid.rs" -o libmeridian_provider.rlib
  "${r[@]}" host.rs --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_provider=libmeridian_provider.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib -o host
  for name in good swap root-changed expired-recheck reorder home-contents wrong-uuid same-source stale-queue bad-gpt bad-boot short-home bad-crc post-gpt lock-home short-geometry aliased-drive same-generation revoked; do printf 'O%s: ' "$opt"; ./host "$name"; done
done
