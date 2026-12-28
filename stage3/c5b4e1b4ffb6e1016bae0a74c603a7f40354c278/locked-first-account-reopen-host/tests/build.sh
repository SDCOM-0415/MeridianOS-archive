#!/bin/bash
set -euo pipefail
umask 077
test "$(id -u)" != 0
here=$(dirname "$(realpath "$0")")
cd "$(realpath "$1")"
out=$(realpath "$2")
rustc -V
for profile in checked small uefi; do
  b="$out/$profile"
  mkdir -p "$b"
  opts=(--edition=2021 -Dwarnings -Cpanic=abort -Cno-redzone=yes -Ccodegen-units=1 -Cno-vectorize-loops -Cno-vectorize-slp)
  case "$profile" in
    checked) opts+=(-Copt-level=2 -Coverflow-checks=yes -Cdebug-assertions=yes);;
    small) opts+=(-Copt-level=z);;
    uefi) opts+=(-Copt-level=2 --target=x86_64-unknown-uefi);;
  esac
  echo "profile=$profile"
  rustc "${opts[@]}" --crate-type=rlib --crate-name=first_account \
    src/user/first_account/lib.rs -o "$b/libfirst_account.rlib"
  rustc "${opts[@]}" --crate-type=rlib --crate-name=meridian_slot --cfg os_ext4_ordered \
    --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_first_install \
    src/kernel/ext4_probe.rs -o "$b/libmeridian_slot.rlib"
  deps=(-L dependency="$b" --extern first_account="$b/libfirst_account.rlib" --extern meridian_slot="$b/libmeridian_slot.rlib")
  rustc "${opts[@]}" --crate-type=rlib --crate-name=first_setup --cfg os_ext4_first_install \
    "${deps[@]}" src/user/first_account/offline_v1.rs -o "$b/libfirst_setup.rlib"
  if [[ "$profile" != uefi ]]; then
    rustc "${opts[@]}" "${deps[@]}" --extern first_setup="$b/libfirst_setup.rlib" \
      "$here/reopen.rs" -o "$b/test"
  fi
done
echo 'independent build: OK'
