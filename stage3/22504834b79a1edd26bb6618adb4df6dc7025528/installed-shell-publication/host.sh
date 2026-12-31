#!/usr/bin/env bash
# Run from the candidate repository after building the five installed programs.
set -euo pipefail
umask 077
ulimit -c 0
here=$(cd "$(dirname "$0")" && pwd -P)
d=$(mktemp -d)
trap 'rm -rf -- "$d"' EXIT
cc=${CC:-cc}
opt=${OPT:-2}
echo "Host $(rustc --version) $("$cc" --version | head -n1) opt=$opt"
# No boot or credential material in the source tree or on disk. Hash only
# the public program files here. Generate the synthetic account in a pipe.
export MERIDIAN_NATIVE_CLOCK=$PWD/build/native-clock.elf
for n in mrdsh deviced init logind mountd; do
    pin=$(sha256sum <"build/native-$n/$n")
    export "MERIDIAN_DEPLOYED_${n^^}_SHA256=${pin%% *}"
done
cf=(-std=c17 -O2 -Wall -Wextra -Werror -fno-lto -ffunction-sections -fdata-sections
    -Iinclude -Ibuild/generated -Isrc/kernel -Isdk/include -DOS_EXT4_PROBE=1
    -DOS_INSTALLED_SELECTION=1 -DOS_NATIVE_GATE=1 -DOS_SERVICE_TASKS=1 -DOS_NATIVE_SESSIONS=1
    -DOS_NATIVE_CONTEXT=1 -DOS_PROCESS_TASKS=1 -DOS_INSTALLED_FIRST=1 -DOS_INSTALLED_LOGIN_FILES=1 -DOS_INSTALLED_VERIFIER=1)
"$cc" "${cf[@]}" -c src/boot/installed/reader.c -o "$d/reader.o"
"$cc" "${cf[@]}" -c "$here/sched.c" -o "$d/sched.o"
"$cc" "${cf[@]}" -c "$here/host.c" -o "$d/host.o"
for unit in sha2small dec32be enc32be; do
    "$cc" "${cf[@]}" -c src/vendor/bearssl/$unit.c -o "$d/$unit.o"
done
for unit in sha256 crypto_verify_bytes; do
    "$cc" "${cf[@]}" -DPBKDF2_SHA256=mrd_login_pbkdf2_sha256_v1 \
        -Dcrypto_verify_bytes=mrd_login_compare_v1 -c src/vendor/libcperciva/$unit.c -o "$d/$unit.o"
done
ar rcsD "$d/liblogin_crypto_v1.a" "$d/sha256.o" "$d/crypto_verify_bytes.o"
rs=(rustc --edition=2021 -Dwarnings -Cpanic=abort -Copt-level="$opt" -Ccodegen-units=1
    -L dependency="$d" -L native="$d")
build() {
    local crate="$1"; shift
    "${rs[@]}" --crate-type rlib --crate-name "$crate" "$@" -o "$d/lib$crate.rlib"
    rs+=(--extern "$crate=$d/lib$crate.rlib")
}
login=src/user/login_password
build first_account --cfg os_ext4_first_claims src/user/first_account/lib.rs
build logind src/user/logind/lib.rs
build login_password --cfg os_installed_verifier --cfg os_installed_login_vault "$login/lib.rs"
build meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs
build login_owner --cfg os_installed_verifier "$login/resident_v1.rs"
obj() {
    local crate="$1"; shift
    "${rs[@]}" --crate-type lib --emit=obj "$@" "$kernel/$crate.rs" -o "$d/$crate.o"
    rs+=("-Clink-arg=$d/$crate.o")
}
python3 "$here/service.py" "$d/boundary"
kernel="$d/boundary/src/kernel"
obj process --cfg os_installed_verifier --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks \
    --cfg os_native_handles --cfg os_native_streams --cfg os_installed_login_files \
    --cfg os_installed_authority --cfg os_native_sessions
kernel=src/kernel
obj user_space --cfg os_installed_verifier --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_native_handles --cfg os_native_streams
kernel=src/arch/x86_64
obj early_elf
kernel=src/kernel
obj protected_console --cfg os_installed_login_files --cfg os_installed_login_random
obj sched_policy
obj ipc --cfg os_installed_init --cfg os_installed_authority
obj native_abi
obj tty_input
obj pty
python3 - "$d" <<'META'
from pathlib import Path
from hashlib import sha256
from struct import pack
import sys
out=Path(sys.argv[1])
pins=b''.join(sha256(Path(f'build/native-{n}/{n}').read_bytes()).digest()
              for n in ('mrdsh','deviced','init','logind','mountd'))
(out/'pins').write_bytes(pins)
for layout in (1,2):
    ids=bytes([1])*16+bytes([2])*16+(bytes([3])*16+bytes([4])*16 if layout==2 else bytes(32))
    root=pack('<8sHHHBBB7x48s',b'MRDROOT',1,256,0x8664,1,layout,3,b'dev')
    root+=b''.join(pack('<Q32s',i,bytes([i])*32) for i in (13,14,15))+ids
    assert len(root)==256
    (out/f'root{layout}').write_bytes(root)
META
for layout in 1 2; do
DATA=$d LAYOUT=$layout \
"${rs[@]}" -Clink-arg="$d/sched.o" -Clink-arg=-Wl,--wrap=os_process_run_v1 -Clink-arg="$d/reader.o" -Clink-arg="$d/host.o" \
  -Clink-arg=-Wl,--wrap=os_process_boot_credentials_v1 \
  -Clink-arg="$d/sha2small.o" -Clink-arg="$d/dec32be.o" -Clink-arg="$d/enc32be.o" \
  -Clink-arg=-Wl,--wrap=os_process_login_publish_v1 -Clink-arg=-Wl,--wrap=os_user_space_shell_seal_v1 \
  -Clink-arg=-Wl,--wrap=os_scheduler_init_finish_v1 -Clink-arg=-Wl,--wrap=os_process_login_issuer_v1 -Clink-arg=-Wl,--wrap=os_console_vault_v1 \
  -Clink-arg=-Wl,--wrap=mrd_login_pbkdf2_sha256_v1 "$here/host.rs" -o "$d/test"
LAYOUT=$layout python3 "$here/fixture.py" "$d/test" "$@"
done
