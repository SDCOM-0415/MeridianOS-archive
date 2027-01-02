set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
for opt in 0 2; do
 rustc --edition=2021 -C opt-level="$opt" -D warnings -L dependency=split-host --extern meridian_provider=split-host/libmeridian_provider.rlib --extern meridian_home=split-host/libmeridian_home.rlib --extern meridian_installed_root=split-host/libmeridian_installed_root.rlib witness-host.rs -o host
 for c in good unordered-mounts incarnation-alias switch-witness withdrawn replacement home-changed explicit-veto open-live-control open-revoked root-missing home-missing root-lost-mid home-lost-mid wrong-record wrong-approval wrong-view wrong-inventory root-now-writable home-now-readonly home-lost-flush wrong-queue wrong-epoch wrong-route wrong-device wrong-gpt wrong-fs wrong-mount torn no-witness aliased-sources aliased-site enroll-fails; do
  printf 'O%s: ' "$opt"; ./host "$c"
 done
done
