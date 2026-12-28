#!/bin/bash
set -eu
here=$(cd "$(dirname "$0")" && pwd)
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
R=$(pwd -P)
rustc --edition=2021 --crate-type=rlib --crate-name first_account src/user/first_account/lib.rs -o "$D/libfirst_account.rlib"
rustc --edition=2021 --crate-type=rlib --crate-name logind --extern first_account="$D/libfirst_account.rlib" -L dependency="$D" src/user/logind/lib.rs -o "$D/liblogind.rlib"
sed "s|../../../sdk/rust/|$R/sdk/rust/|g" src/user/logind/native.rs >"$D/negative.rs"
cat "$here/no-handoff.rs" >>"$D/negative.rs"
for opt in 0 2 z; do
 rustc --edition=2021 -Dwarnings -Copt-level="$opt" --test --crate-name native_logind_negative --extern logind="$D/liblogind.rlib" -L dependency="$D" "$D/negative.rs" -o "$D/negative"
 printf 'opt=%s ' "$opt"
 "$D/negative"
done
