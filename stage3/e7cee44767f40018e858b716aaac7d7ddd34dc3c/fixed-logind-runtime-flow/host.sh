#!/bin/bash
set -euo pipefail
root=$(pwd -P)
testdir=$(cd "$(dirname "$0")" && pwd -P)
out=$(mktemp -d)
trap 'rm -rf -- "$out"' EXIT
ulimit -c 0
cp -R src sdk "$out/"
native=build/native-logind/obj
test "$(cat "$native/profile")" = verifier
entry=()
for o in native.o bytes.o start_data.o liblogind.rlib libfirst_account.rlib; do entry+=("-Clink-arg=$native/$o"); done
echo "Host $(rustc --version) $("${CC:-clang}" --version | head -n1)"
for prog in mrdsh deviced init logind mountd; do
  digest=$(sha256sum < "build/native-$prog/$prog")
  export "MERIDIAN_DEPLOYED_${prog^^}_SHA256=${digest%% *}"
done
export BIN="$root/build"
export MERIDIAN_NATIVE_CLOCK="$root/build/native-clock.elf"
cat "$testdir/view.rs" >> "$out/src/kernel/installed_storage_broker.rs"
# Expose only the existing post-hardware dispatch to this host binary.
echo 'pub(crate) fn host_dispatch(c: wire::Call)->wire::Reply { dispatch(c,true) }' >> "$out/src/kernel/process_native.rs"
cat "$testdir/guard.rs" >> "$out/src/kernel/installed_child_io.rs"
echo 'pub(crate) use io::host;' >> "$out/src/kernel/installed_children.rs"
echo 'extern crate std; extern crate meridian_installed_root; fn main() { process_init::children::host(); }' >> "$out/src/kernel/process.rs"
export PROFILE_PATH=$out
cat "$testdir/owner.rs" >> "$out/src/kernel/process.rs"
python3 -c 'import pathlib,hashlib,sys;sys.stdout.buffer.write(b"".join(hashlib.sha256(pathlib.Path(f"build/native-{n}/{n}").read_bytes()).digest() for n in ("mrdsh","deviced","init","logind","mountd")))' >"$out/pins"
base=(--edition=2021 -Dwarnings -Cpanic=abort -Cno-redzone=yes)
flags=(--cfg os_installed_init --cfg os_installed_authority --cfg os_installed_login_files)
ccparams=(-std=c17 -DOS_INSTALLED_VERIFIER=1 -Iinclude -Isdk/include -Ibuild/generated -Isrc/kernel -DOS_EXT4_PROBE=1 -DOS_NATIVE_GATE=1 -DOS_SERVICE_TASKS=1 -DOS_INSTALLED_LOGIN_FILES=1 -DOS_INSTALLED_AUTHORITY=1 -DOS_NATIVE_SESSIONS=1 -DOS_NATIVE_HANDLES=1 -DOS_NATIVE_STREAMS=1 -DOS_PTY_PAIRS=1 -Wall -Wextra -Werror -ffunction-sections -fdata-sections)
for c in sha256 crypto_verify_bytes; do
  "${CC:-clang}" -O2 "${ccparams[@]}" -DPBKDF2_SHA256=mrd_login_pbkdf2_sha256_v1 -Dcrypto_verify_bytes=mrd_login_compare_v1 -c "src/vendor/libcperciva/$c.c" -o "$out/$c.o"
done
ar rcsD "$out/liblogin_crypto_v1.a" "$out/sha256.o" "$out/crypto_verify_bytes.o"
for opt in ${OPT:-2}; do
  rs=(rustc "${base[@]}" -Copt-level="$opt")
  "${rs[@]}" --crate-type=lib --emit=obj "${flags[@]}" src/kernel/ipc.rs -o "$out/ipc.o"
  "${rs[@]}" --crate-type=lib --emit=obj src/kernel/native_abi.rs -o "$out/abi.o"
  "${rs[@]}" --crate-type=rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o "$out/libmeridian_installed_root.rlib"
  "${CC:-clang}" -O"$opt" "${ccparams[@]}" -c src/boot/installed/reader.c -o "$out/borrow.o"
  "${CC:-clang}" -O"$opt" "${ccparams[@]}" -c "$testdir/providers.c" -o "$out/providers.o"
  for c in sha2small dec32be enc32be; do
    "${CC:-clang}" -O2 "${ccparams[@]}" -c "src/vendor/bearssl/$c.c" -o "$out/$c.o"
  done
  extra=()
  for unit in src/kernel/user_space src/arch/x86_64/early_elf src/kernel/tty_input src/kernel/pty; do
    obj="$out/${unit##*/}.o"
    "${rs[@]}" --crate-type lib --emit=obj --cfg os_installed_verifier --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_native_handles --cfg os_native_streams "$unit.rs" -o "$obj"
    extra+=("-Clink-arg=$obj")
  done
  for f in os_user_space_native_current_v1 os_user_space_installed_live_v1 os_user_space_installed_output_v1 os_user_copy_from_v1 os_user_space_init_receive_v1; do
    extra+=("-Clink-arg=-Wl,--wrap=$f")
  done
  "${rs[@]}" --crate-type=lib --emit=obj --cfg os_installed_verifier --cfg os_installed_login_files --cfg os_installed_login_random src/kernel/protected_console.rs -o "$out/console.o"
  owner=(-L dependency="$out" -L native="$out" --extern meridian_installed_root="$out/libmeridian_installed_root.rlib")
  build() {
    local name="$1"; shift
    "${rs[@]}" "${owner[@]}" -Cmetadata=auth_host --crate-type=rlib --crate-name "$name" "$@" -o "$out/lib$name.rlib"
    owner+=(--extern "$name=$out/lib$name.rlib")
  }
  build first_account --cfg os_ext4_first_claims src/user/first_account/lib.rs
  build logind src/user/logind/lib.rs
  build login_password --cfg os_installed_verifier --cfg os_installed_login_vault src/user/login_password/lib.rs
  build login_owner --cfg os_installed_verifier src/user/login_password/resident_v1.rs
  for layout in ${LAYOUT:-a b}; do
    "${rs[@]}" --crate-type=lib --emit=obj --cfg "host_$layout" --cfg os_installed_broker --cfg os_installed_login_files --cfg os_installed_selection --cfg os_installed_authority \
      --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" "$out/src/boot/installed/reader.rs" -o "$out/reader.o"
    "${rs[@]}" "${owner[@]}" --cfg os_installed_verifier --cfg os_installed_login_random --cfg "host_$layout" "${flags[@]}" --cfg os_native_gate --cfg os_native_streams --cfg os_service_tasks --cfg os_native_context --cfg os_native_sessions --cfg os_native_handles \
      "${entry[@]}" -Clink-arg="$out/borrow.o" -Clink-arg="$out/providers.o" -Clink-arg="$out/reader.o" -Clink-arg="$out/console.o" "${extra[@]}" \
      -Clink-arg="$out/sha2small.o" -Clink-arg="$out/dec32be.o" -Clink-arg="$out/enc32be.o" -Clink-arg="$out/ipc.o" -Clink-arg="$out/abi.o" \
      "$out/src/kernel/process.rs" -o "$out/guard"
    printf 'host profile opt=%s layout=%s\n' "$opt" "$layout"
    number=1; if test "$layout" = b; then number=2; fi
    python3 "$testdir/fixture.py" "$number" "$out/guard" ${CASES:-0 1 2 3 4 5 6 7 8 9 10 11}
  done
done
