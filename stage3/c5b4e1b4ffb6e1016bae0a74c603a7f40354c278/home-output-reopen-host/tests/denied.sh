#!/bin/bash
# Run after build.sh. Use the identical lower rlib but do not link the mock.
set -euo pipefail
umask 077
test "$(id -u)" != 0
here=$(dirname "$(realpath "$0")")
cd "$(realpath "$1")"
out=$(realpath "$2")
for profile in checked small uefi; do
  b="$out/$profile"
  opts=(--edition=2021 -Dwarnings -Cpanic=abort -Cno-redzone=yes -Ccodegen-units=1 -Cno-vectorize-loops -Cno-vectorize-slp)
  case "$profile" in
    checked) opts+=(-Copt-level=2 -Coverflow-checks=yes -Cdebug-assertions=yes);;
    small) opts+=(-Copt-level=z);;
    uefi) opts+=(-Copt-level=2 --target=x86_64-unknown-uefi);;
  esac
  echo "profile=$profile"
  rustc "${opts[@]}" --crate-type=rlib --crate-name=meridian_installed_root --cfg mrd_system_manifest_v1 \
    src/resources/installed_root.rs -o "$b/libmeridian_installed_root.rlib"
  for shape in single pair; do
    f=()
    if [[ $shape == pair ]]; then f+=(--cfg os_home_pair); fi
    deps=(-L dependency="$b" --extern meridian_home="$b/libmeridian_home.rlib" \
          --extern meridian_installed_root="$b/libmeridian_installed_root.rlib")
    rustc "${opts[@]}" "${deps[@]}" --crate-type=rlib --crate-name=meridian_provider \
      --cfg os_home_provider "${f[@]}" src/kernel/partuuid.rs -o "$b/libprovider_$shape.rlib"
    if [[ $profile != uefi ]]; then
      rustc "${opts[@]}" "${deps[@]}" "${f[@]}" --extern meridian_provider="$b/libprovider_$shape.rlib" \
        "$here/denied.rs" -o "$b/denied_$shape"
      "$b/denied_$shape"
    else
      echo "$shape compiled only"
    fi
  done
done
