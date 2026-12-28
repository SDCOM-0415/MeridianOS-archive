set -eux
: "${D:?set D to the build workspace}"
R=${R:-rustc}
for opt in 0 2 z; do
 for target in x86_64-unknown-linux-gnu x86_64-unknown-none x86_64-unknown-uefi; do
  P="$D/build/$target-$opt"; mkdir -p "$P"
  flags="--target=$target --edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=$opt -Cno-redzone=yes -Ccodegen-units=1"
  "$R" $flags --crate-name=first_account src/user/first_account/lib.rs -o "$P/libfirst_account.rlib"
  "$R" $flags --crate-name=logind --extern first_account="$P/libfirst_account.rlib" src/user/logind/lib.rs -o "$P/liblogind.rlib"
  "$R" $flags --crate-name=meridian_slot --cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_login_slot -Cno-vectorize-loops -Cno-vectorize-slp src/kernel/ext4_probe.rs -o "$P/libmeridian_slot.rlib"
  C_TARGET="$target"; if [ "$target" = x86_64-unknown-uefi ]; then C_TARGET=x86_64-pc-windows-msvc; fi
  clang --target="$C_TARGET" -ffreestanding -mno-red-zone -c src/vendor/libcperciva/sha256.c -o "$P/sha256.o" -DPBKDF2_SHA256=mrd_login_pbkdf2_sha256_v1 
  C_TARGET="$target"; if [ "$target" = x86_64-unknown-uefi ]; then C_TARGET=x86_64-pc-windows-msvc; fi
  clang --target="$C_TARGET" -ffreestanding -mno-red-zone -c src/vendor/libcperciva/crypto_verify_bytes.c -o "$P/crypto_verify_bytes.o" -Dcrypto_verify_bytes=mrd_login_compare_v1
  llvm-ar rcs "$P/liblogin_crypto_v1.a" "$P/sha256.o" "$P/crypto_verify_bytes.o"
  "$R" $flags --crate-name=login_password_slot --cfg os_ext4_login_slot --extern meridian_slot="$P/libmeridian_slot.rlib" --extern first_account="$P/libfirst_account.rlib" --extern logind="$P/liblogind.rlib" -L "dependency=$P" -L "native=$P" src/user/login_password/lib.rs -o "$P/liblogin_password_slot.rlib"
 done
done
