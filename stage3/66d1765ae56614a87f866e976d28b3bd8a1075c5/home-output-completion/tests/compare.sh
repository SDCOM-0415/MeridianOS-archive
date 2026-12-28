#!/usr/bin/env bash
set -euo pipefail
# Input: candidate and reference output-only rlibs; no image files or external media.
ulimit -c 0
here=$(cd "$(dirname "$0")" && pwd)
work=${1:?output root}
level=${2:-2}
expected=''
for mode in before compact detailed; do
    features=()
    lib="$work/o$level/libmeridian_home.rlib"
    if [[ "$mode" = before ]]; then lib="$work/before$level/libmeridian_home.rlib"; fi
    if [[ "$mode" != detailed ]]; then features=(--cfg compact); fi
    rustc --edition=2021 -Dwarnings "${features[@]}" --extern meridian_home="$lib" \
        -Cpanic=abort -Copt-level="$level" "$here/check.rs" -o "$work/runner-$mode$level"
    echo "host level=$level method=$mode"
    sum=$("$work/runner-$mode$level" | sha256sum)
    echo "trace $sum"
    if [[ -z "$expected" ]]; then expected="$sum"; else test "$expected" = "$sum"; fi
done
echo "PASS identical command order, writes, page states and compact results"
