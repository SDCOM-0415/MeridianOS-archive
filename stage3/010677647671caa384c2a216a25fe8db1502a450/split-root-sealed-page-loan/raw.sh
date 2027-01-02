set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
fixture=$(cd "${ROOT_LOAN_FIXTURE:?}" && pwd -P)
(cd "$fixture"; sha256sum -c media.sha)
rustc --edition=2021 -D warnings -C opt-level=2 -L dependency=. raw-page.rs --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib --extern meridian_provider=libmeridian_provider.rlib -o raw-page
for c in allocated free boundary unconfirmed; do
 ./raw-page "$fixture/system.img" "$fixture/home.img" "$fixture/stage/installed-root.v1" "$c"
done
(cd "$fixture"; sha256sum -c media.sha)
