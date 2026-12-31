#!/bin/bash
set -euo pipefail
root=$(pwd -P)
testdir=$(cd "$(dirname "$0")" && pwd -P)
out=$(mktemp -d)
trap 'rm -rf -- "$out"' EXIT
ulimit -c 0
cp -R src sdk "$out/"
native=build/native-logind/obj
entry=()
for o in native.o bytes.o start_data.o liblogind.rlib libfirst_account.rlib; do entry+=("-Clink-arg=$native/$o"); done
echo "Host $(rustc --version) $("${CC:-clang}" --version | head -n1)"
for prog in mrdsh deviced init logind mountd; do
  digest=$(sha256sum < "build/native-$prog/$prog")
  export "MERIDIAN_DEPLOYED_${prog^^}_SHA256=${digest%% *}"
done
export MERIDIAN_NATIVE_CLOCK="$root/build/native-clock.elf"
cat "$testdir/view.rs" >> "$out/src/kernel/installed_storage_broker.rs"
cat "$testdir/guard.rs" >> "$out/src/kernel/installed_child_io.rs"
echo 'pub(crate) use io::host;' >> "$out/src/kernel/installed_children.rs"
echo 'extern crate std; extern crate meridian_installed_root; fn main() { process_init::children::host(); }' >> "$out/src/kernel/process.rs"
base=(--edition=2021 -Dwarnings -Cpanic=abort -Cno-redzone=yes)
flags=(--cfg os_installed_init --cfg os_installed_authority --cfg os_installed_login_files)
ccparams=(-std=c17 -Iinclude -Isdk/include -Ibuild/generated -Isrc/kernel -DOS_EXT4_PROBE=1 -DOS_NATIVE_GATE=1 -DOS_SERVICE_TASKS=1 -DOS_INSTALLED_LOGIN_FILES=1 -DOS_INSTALLED_AUTHORITY=1 -DOS_NATIVE_SESSIONS=1 -DOS_NATIVE_HANDLES=1 -DOS_NATIVE_STREAMS=1 -DOS_PTY_PAIRS=1 -Wall -Wextra -Werror -ffunction-sections -fdata-sections)
for opt in ${OPT:-2}; do
  rs=(rustc "${base[@]}" -Copt-level="$opt")
  "${rs[@]}" --crate-type=lib --emit=obj "${flags[@]}" src/kernel/ipc.rs -o "$out/ipc.o"
  "${rs[@]}" --crate-type=lib --emit=obj src/kernel/native_abi.rs -o "$out/abi.o"
  "${rs[@]}" --crate-type=rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o "$out/libmeridian_installed_root.rlib"
  "${CC:-clang}" -O"$opt" "${ccparams[@]}" -c src/boot/installed/reader.c -o "$out/borrow.o"
  "${CC:-clang}" -O"$opt" "${ccparams[@]}" -c "$testdir/providers.c" -o "$out/providers.o"
  for layout in ${LAYOUT:-a b}; do
    "${rs[@]}" --crate-type=lib --emit=obj --cfg "host_$layout" --cfg os_installed_broker --cfg os_installed_login_files --cfg os_installed_selection --cfg os_installed_authority \
      --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" "$out/src/boot/installed/reader.rs" -o "$out/reader.o"
    "${rs[@]}" --cfg "host_$layout" "${flags[@]}" --cfg os_native_gate --cfg os_native_streams --cfg os_service_tasks --cfg os_native_context --cfg os_native_sessions --cfg os_native_handles \
      "${entry[@]}" -Clink-arg="$out/borrow.o" -Clink-arg="$out/providers.o" -Clink-arg="$out/reader.o" -Clink-arg="$out/libmeridian_installed_root.rlib" -Clink-arg="$out/ipc.o" -Clink-arg="$out/abi.o" \
      --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" "$out/src/kernel/process.rs" -o "$out/guard"
    printf 'host profile opt=%s layout=%s\n' "$opt" "$layout"
    for scenario in ${CASES:-0 1 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 34 36 39 40 41 44 45 48 70}; do
      "$out/guard" "$scenario"
    done
  done
done
