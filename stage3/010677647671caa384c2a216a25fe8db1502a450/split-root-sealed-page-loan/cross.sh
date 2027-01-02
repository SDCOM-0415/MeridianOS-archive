set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(cd "${MERIDIAN_SRC:?}" && pwd -P)
mkdir -p coff
cd coff
r=(rustc --edition=2021 --target x86_64-unknown-uefi --crate-type=rlib -C no-redzone=yes -C panic=abort -C opt-level=2 -C codegen-units=1 -D warnings -L dependency=.)
common=(--cfg os_home_pair_entry --cfg os_home_pair_split_identity)
"${r[@]}" --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 "$src/src/resources/installed_root.rs" -o libmeridian_installed_root.rlib
"${r[@]}" --crate-name meridian_pair_reader "${common[@]}" --cfg os_installed_system --extern meridian_installed_root=libmeridian_installed_root.rlib "$src/src/kernel/ext4_probe.rs" -o libbaseline_reader.rlib
"${r[@]}" --crate-name meridian_provider "${common[@]}" --cfg os_home_pair --cfg os_home_pair_watch --cfg os_home_pair_admission --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libbaseline_reader.rlib "$src/src/kernel/partuuid.rs" -o libbaseline_provider.rlib
"${r[@]}" --crate-name meridian_pair_reader "${common[@]}" --cfg os_installed_system --cfg os_home_pair_split_root_loan --extern meridian_installed_root=libmeridian_installed_root.rlib "$src/src/kernel/ext4_probe.rs" -o libmeridian_pair_reader.rlib
"${r[@]}" --crate-name meridian_provider "${common[@]}" --cfg os_home_pair --cfg os_home_pair_watch --cfg os_home_pair_admission --cfg os_home_pair_split_root_loan --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib "$src/src/kernel/partuuid.rs" -o libmeridian_provider.rlib
if "${r[@]}" --crate-name meridian_pair_reader --cfg os_home_pair_split_root_loan "$src/src/kernel/ext4_probe.rs" -o ignored.rlib > no-reader-profile.log 2>&1; then exit 1; fi
grep -q 'requires its isolated split reader' no-reader-profile.log
if "${r[@]}" --crate-name meridian_provider "${common[@]}" --cfg os_home_pair --cfg os_home_pair_watch --cfg os_home_pair_split_root_loan --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib "$src/src/kernel/partuuid.rs" -o ignored.rlib > no-pair-admission.log 2>&1; then exit 1; fi
grep -q 'requires two-source split admission' no-pair-admission.log
if "${r[@]}" --crate-name meridian_provider "${common[@]}" --cfg os_home_pair --cfg os_home_pair_watch --cfg os_home_pair_admission --cfg os_home_pair_split_root_loan --cfg os_home_callbacks --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_pair_reader=libmeridian_pair_reader.rlib "$src/src/kernel/partuuid.rs" -o ignored.rlib > mixed-writer.log 2>&1; then exit 1; fi
grep -q 'isolated guarded pair preflight' mixed-writer.log
llvm-nm-19 libmeridian_pair_reader.rlib 2>/dev/null >reader-symbols.log
grep -q read_confirmed reader-symbols.log
! llvm-nm-19 libbaseline_reader.rlib 2>/dev/null | grep -q read_confirmed
printf 'Ordinary split libraries and explicit original ROOT reader/provider cross-compiled; incomplete profiles rejected.\n'
rustc --edition=2021 --target x86_64-unknown-uefi --crate-type=lib --emit=obj -C no-redzone=yes -C panic=abort -C opt-level=2 -C codegen-units=1 -D warnings -L dependency=. --extern meridian_provider=libmeridian_provider.rlib ../coff-probe.rs -o root-loan-probe.obj
llvm-nm-19 root-loan-probe.obj > probe-symbols.log
for sym in root_loan_coff_probe os_disk_installed_pair_step_v1 os_disk_installed_pair_visit_v1; do grep -q "$sym" probe-symbols.log; done
llvm-nm-19 libmeridian_provider.rlib 2>/dev/null > provider-symbols.log
grep -q os_disk_pair_confirm_v1 provider-symbols.log
! grep -q __imp_.*ATTEMPTED probe-symbols.log
! grep -E ' U (os_.*(write|flush)|_Unwind_|rust_eh_personality)' probe-symbols.log
printf 'Concrete Controller/RootPages call path compiled to COFF, retains original admission and paired read references, no writer symbols.\n'
