set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
for profile in split legacy; do
 target="$profile-coff"
 args=(rustc --edition=2021 --target x86_64-unknown-uefi --crate-type=lib --emit=obj -C panic=abort -C no-redzone=yes -C opt-level=2 -C codegen-units=1 -D warnings -L "dependency=$target" "--extern=meridian_provider=$target/libmeridian_provider.rlib" "--extern=meridian_home=$target/libmeridian_home.rlib")
 if test "$profile" = split; then
  if "${args[@]}" direct.rs -o forbidden.obj >negative-direct.log 2>&1; then exit 1; fi
  grep -q 'associated function .* is private' negative-direct.log
  "${args[@]}" coff-probe.rs -o witness-probe.obj
  llvm-nm-19 witness-probe.obj >probe-symbols.log
  llvm-nm-19 "$target/libmeridian_provider.rlib" 2>/dev/null >provider-symbols.log
  grep -q split_publication_coff_probe probe-symbols.log
  grep -q split_station_coff_probe probe-symbols.log
  grep -q os_process_home_source_v1 probe-symbols.log
  grep -q probe_current_mount probe-symbols.log
  grep -q 'LivePublication7current' probe-symbols.log
  grep -q 'LivePublication7current' provider-symbols.log
  echo 'Split registration and live-state sampling compile; direct Provider constructor rejected.'
 else
  "${args[@]}" direct.rs -o legacy-direct.obj
  echo 'Legacy direct constructor still compiles.'
 fi
done
