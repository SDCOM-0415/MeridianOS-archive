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
# Host-only metadata samples: invalid as login inputs, no password or
# derivation. Never use these files as boot media or approval material.
python3 - "$d" <<'PY'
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
    name=b'specimen'.ljust(24,b'\0')
    row=pack('<4sBBBBQIIQ',b'MFAC',1,layout,1,0,73,1000,1000,0o700)+ids+name
    row+=pack('<4sBBBBIBB2xQQQII',b'MLPV',1,1,1,layout,600000,16,32,
              73,24,39,1000,1000)+name+ids+bytes([22])*16+bytes([23])*32
    assert len(row)==304
    (out/f'digest{layout}').write_bytes(sha256(row).digest())
    (out/f'loan{layout}').write_bytes(pack('<QQQQ',11,12,13,0 if layout==1 else 14)+ids+row)
PY
export MERIDIAN_NATIVE_CLOCK=$PWD/build/native-clock.elf
for n in mrdsh deviced init logind mountd; do
    pin=$(sha256sum <"build/native-$n/$n")
    export "MERIDIAN_DEPLOYED_${n^^}_SHA256=${pin%% *}"
done
cf=(-std=c17 -O2 -Wall -Wextra -Werror -fno-lto -ffunction-sections -fdata-sections
    -Iinclude -Ibuild/generated -Isrc/kernel -Isdk/include -DOS_EXT4_PROBE=1
    -DOS_INSTALLED_SELECTION=1 -DOS_NATIVE_GATE=1 -DOS_SERVICE_TASKS=1 -DOS_NATIVE_SESSIONS=1
    -DOS_NATIVE_CONTEXT=1 -DOS_PROCESS_TASKS=1 -DOS_INSTALLED_FIRST=1 -DOS_INSTALLED_LOGIN_FILES=1)
"$cc" "${cf[@]}" -c src/boot/installed/reader.c -o "$d/reader.o"
"$cc" "${cf[@]}" -c "$here/host.c" -o "$d/host.o"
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
build first_account --cfg os_ext4_first_claims src/user/first_account/lib.rs
build logind src/user/logind/lib.rs
build login_password --cfg os_installed_login_vault src/user/login_password/lib.rs
build meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs
build login_owner src/user/login_password/resident_v1.rs
obj() {
    local crate="$1"; shift
    "${rs[@]}" --crate-type lib --emit=obj "$@" "src/kernel/$crate.rs" -o "$d/$crate.o"
    rs+=("-Clink-arg=$d/$crate.o")
}
obj process --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks \
    --cfg os_native_handles --cfg os_native_streams --cfg os_installed_login_files \
    --cfg os_installed_authority --cfg os_native_sessions
obj protected_console --cfg os_installed_login_files
obj ipc --cfg os_installed_init --cfg os_installed_authority
obj native_abi
for layout in 1 2; do
    DATA=$d LAYOUT=$layout "${rs[@]}" -Clink-arg="$d/reader.o" -Clink-arg="$d/host.o" \
        -Clink-arg=-Wl,--wrap=os_process_boot_credentials_v1 "$here/host.rs" -o "$d/test"
    "$d/test" "$@"
done
