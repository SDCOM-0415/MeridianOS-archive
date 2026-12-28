#!/bin/bash
# Compile unaltered sources in distinct profiles. The standalone locked
# initializer is a fixture producer only; it is NOT linked into output.
set -euo pipefail
umask 077
test "$(id -u)" != 0
here=$(dirname "$(realpath "$0")")
src=$(realpath "$1")
out=$(realpath "$2")
seed=$(realpath "$3")
(
    cd "$seed"
    sha256sum -c <<'SUM'
f013c3140838f7a64dfdf9823ab521535ed13ed87b25c7373b3e0e5952468ba9  build.sh
992124884ca2eaf3d91167d7bb6f6b4dd4f8a38228cfe49497bf6cff302a501a  reopen.rs
SUM
)
mkdir -p "$out/seed"
bash "$seed/build.sh" "$src" "$out/seed"
cd "$src"
for profile in checked small uefi; do
  b="$out/$profile"
  mkdir -p "$b"
  opts=(--edition=2021 -Dwarnings -Cpanic=abort -Cno-redzone=yes -Ccodegen-units=1 -Cno-vectorize-loops -Cno-vectorize-slp)
  case "$profile" in
    checked) opts+=(-Copt-level=2 -Coverflow-checks=yes -Cdebug-assertions=yes);;
    small) opts+=(-Copt-level=z);;
    uefi) opts+=(-Copt-level=2 --target=x86_64-unknown-uefi);;
  esac
  rustc "${opts[@]}" --crate-type=rlib --crate-name=meridian_home --cfg os_ext4_ordered \
    --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_home_output \
    src/kernel/ext4_probe.rs -o "$b/libmeridian_home.rlib"
  if [[ "$profile" != uefi ]]; then
    rustc "${opts[@]}" --extern meridian_home="$b/libmeridian_home.rlib" "$here/output.rs" -o "$b/output"
  fi
  echo "output: $profile OK"
done
