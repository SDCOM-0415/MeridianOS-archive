#!/usr/bin/env bash
# Run in the candidate MeridianOS checkout with project rustc and the reference commit in Git.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
base=${1:-a7f4ece4588abb7fb7f84312c8a64924481b72e3}
work=$(mktemp -d)
echo "Private build directory: $work"
rustc --version
mkdir -p "$work/reference"
git archive "$base" src | tar -xf - -C "$work/reference"
for level in 2 z; do
    mkdir -p "$work/before$level"
    rustc --edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level="$level" \
        -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 \
        --crate-name=meridian_home --cfg os_ext4_ordered --cfg os_ext4_home_create \
        --cfg os_ext4_home_output "$work/reference/src/kernel/ext4_probe.rs" \
        -o "$work/before$level/libmeridian_home.rlib"
    bash "$here/compile.sh" "$work/o$level" "$level" x86_64-unknown-linux-gnu
    bash "$here/compare.sh" "$work" "$level"
    bash "$here/compile.sh" "$work/uefi$level" "$level" x86_64-unknown-uefi
done
