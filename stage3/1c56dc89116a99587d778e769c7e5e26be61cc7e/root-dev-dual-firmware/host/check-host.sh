#!/bin/bash
set -eo pipefail
# Run from the matching MeridianOS checkout. Expected Rust 1.85.1, LLVM 19 and GCC 14.
dir="$(cd "$(dirname "$0")" && pwd)"
umask 077
prefix="$(mktemp -d)"
printf 'toolchain: '; rustc --version
"${CC:-clang}" --version | head -1
printf 'opt=%s\n' "${OPT:-2}"
printf 'extern crate login_owner;\n' >"$prefix/wrap.rs"
SAN=()
if [[ "${CC:-clang}" == gcc ]]; then SAN=(-fsanitize=undefined -fno-sanitize-recover=all); fi
mkdir -p "$prefix"
rust() { rustc --cfg os_installed_verifier --edition=2021 --crate-type=rlib -D warnings -C panic=abort -C opt-level="${OPT:-2}" -C codegen-units=1 --crate-name "$1" -o "$prefix/lib$1.rlib" -L dependency="$prefix" "${@:2}"; }
rust first_account --cfg os_ext4_first_claims src/user/first_account/lib.rs
rust logind --extern first_account="$prefix/libfirst_account.rlib" src/user/logind/lib.rs
rust meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs
for src in sha256 crypto_verify_bytes; do "${CC:-clang}" "${SAN[@]}" -ffreestanding -O"${OPT:-2}" -DPBKDF2_SHA256=mrd_login_pbkdf2_sha256_v1 -Dcrypto_verify_bytes=mrd_login_compare_v1 -c src/vendor/libcperciva/$src.c -o "$prefix/$src.o"; done
llvm-ar rcsD "$prefix/liblogin_crypto_v1.a" "$prefix"/{sha256,crypto_verify_bytes}.o
rust login_password --cfg os_installed_login_vault --extern first_account="$prefix/libfirst_account.rlib" --extern logind="$prefix/liblogind.rlib" -L native="$prefix" src/user/login_password/lib.rs
rust login_owner --cfg os_installed_dev_admission --extern first_account="$prefix/libfirst_account.rlib" --extern logind="$prefix/liblogind.rlib" --extern meridian_installed_root="$prefix/libmeridian_installed_root.rlib" --extern login_password="$prefix/liblogin_password.rlib" src/user/login_password/resident_v1.rs
rustc --edition=2021 --crate-type=staticlib -C panic=abort --extern login_owner="$prefix/liblogin_owner.rlib" -L dependency="$prefix" -o "$prefix/libowner.a" "$prefix/wrap.rs"
"${CC:-clang}" -O"${OPT:-2}" -g -Wall -Werror -std=c17 "${SAN[@]}" -Iinclude -Isrc/kernel -Iinclude/os -Isdk/include "$dir/host-test.c" "$prefix/libowner.a" -ldl -lpthread -lm -o "$prefix/exercise"
python3 "$dir/fixture.py" "$prefix"
