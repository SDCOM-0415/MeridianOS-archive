#!/usr/bin/env bash
# Run from a candidate MeridianOS checkout after building installed-root-base.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
ulimit -c 0
cc=${CC:-cc}
opt=${OPT:-2}
cf=(-std=c17 -O2 -Wall -Wextra -Werror -fno-lto -ffreestanding -fno-builtin
    -ffunction-sections -fdata-sections -Iinclude -Ibuild/generated -Isrc/kernel
    -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 -DOS_NATIVE_GATE=1 -DOS_SERVICE_TASKS=1
    -DOS_NATIVE_CONTEXT=1 -DOS_PROCESS_TASKS=1 -DOS_INSTALLED_FIRST=1 -DOS_INSTALLED_LOGIN_FILES=1)
extra=()
obs=()
if [[ ${OBSERVE:-1} == 1 ]]; then
    cf+=(-DOBSERVE_IN_KDF)
    extra+=(-Dmemcpy=observed_copy)
    obs+=(--cfg observed)
fi
"$cc" "${cf[@]}" -c src/boot/installed/reader.c -o "$tmp/reader.o"
"$cc" "${cf[@]}" -c "$here/host_adapter.c" -o "$tmp/adapter.o"
for unit in sha256 crypto_verify_bytes; do
    "$cc" "${cf[@]}" "${extra[@]}" -DPBKDF2_SHA256=mrd_login_pbkdf2_sha256_v1 \
        -Dcrypto_verify_bytes=mrd_login_compare_v1 -c src/vendor/libcperciva/$unit.c -o "$tmp/$unit.o"
done
ar rcsD "$tmp/liblogin_crypto_v1.a" "$tmp/sha256.o" "$tmp/crypto_verify_bytes.o"
rs=(rustc --edition=2021 -Dwarnings -Cpanic=abort -Copt-level="$opt" -Ccodegen-units=1
    -L dependency="$tmp" -L native="$tmp")
"${rs[@]}" --crate-type rlib --crate-name first_account --cfg os_ext4_first_claims \
    src/user/first_account/lib.rs -o "$tmp/libfirst_account.rlib"
rs+=(--extern first_account="$tmp/libfirst_account.rlib")
"${rs[@]}" --crate-type rlib --crate-name logind src/user/logind/lib.rs -o "$tmp/liblogind.rlib"
rs+=(--extern logind="$tmp/liblogind.rlib")
"${rs[@]}" --crate-type rlib --crate-name login_password --cfg os_installed_login_vault \
    src/user/login_password/lib.rs -o "$tmp/liblogin_password.rlib"
# Expose just the production private identity predicate. No copied predicate,
# no modified parser: include! the unmodified repository ext4_login.rs.
mkdir "$tmp/parser"
for x in vfs_read_abi ext4_system ext4_mount installed_io; do
    ln -s "$PWD/src/kernel/$x.rs" "$tmp/parser/$x.rs"
done
ln -s "$PWD/src/resources" "$tmp/resources"
cp src/kernel/ext4_probe.rs "$tmp/parser/ext4_probe.rs"
echo 'pub use ext4_login::probe;' >> "$tmp/parser/ext4_probe.rs"
cat > "$tmp/parser/ext4_login.rs" <<'EOF'
include!(concat!(env!("ROOT"), "/src/kernel/ext4_login.rs"));
pub fn probe(bytes: &[u8;304], slot: &[u8;256]) -> bool {
    let mut records = Records { mfac: [0;120], mlpv:[0;184] };
    records.mfac.copy_from_slice(&bytes[..120]);
    records.mlpv.copy_from_slice(&bytes[120..]);
    identity(&records, slot).is_ok()
}
EOF
"${rs[@]}" --crate-type rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 \
    src/resources/installed_root.rs -o "$tmp/libmeridian_installed_root.rlib"
ROOT=$PWD "${rs[@]}" --crate-type rlib --crate-name kernel_identity --cfg os_installed_system \
    --cfg os_installed_login_files --extern meridian_installed_root="$tmp/libmeridian_installed_root.rlib" \
    "$tmp/parser/ext4_probe.rs" -o "$tmp/libkernel_identity.rlib"
"${rs[@]}" "${obs[@]}" --extern kernel_identity="$tmp/libkernel_identity.rlib" \
    --extern login_password="$tmp/liblogin_password.rlib" -Clink-arg="$tmp/reader.o" \
    -Clink-arg="$tmp/adapter.o" -Clink-arg=-Wl,--wrap=mrd_login_pbkdf2_sha256_v1 \
    "$here/host.rs" -o "$tmp/host"
echo "host=$("$cc" --version | head -n1), $(rustc --version), opt=$opt"
python3 "$here/fixtures.py" | "$tmp/host"
