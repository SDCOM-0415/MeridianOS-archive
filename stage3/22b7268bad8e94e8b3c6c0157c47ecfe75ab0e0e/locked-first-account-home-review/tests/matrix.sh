#!/bin/bash
# Inputs: two local source trees, host Rust 1.85.1 including UEFI and bare
# core, and the accompanying synthetic host checker beside this script.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
before="$(cd "$1" && pwd)"
after="$(cd "$2" && pwd)"
build="$(mkdir -p "$3" && cd "$3" && pwd)"
common=(--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1)
first=(--cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_first_install)
claims=(--cfg os_ext4_first_claims)
for tgt in x86_64-unknown-linux-gnu x86_64-unknown-uefi x86_64-unknown-none; do
  R=rustc
  if [ "$tgt" = x86_64-unknown-none ]; then R="${BARE_RUSTC:-rustc}"; fi
  for opt in 2 z; do
    out="$build/$tgt-$opt";mkdir -p "$out"
    flags=("${common[@]}" "--target=$tgt" "-Copt-level=$opt" -Coverflow-checks=yes)
    echo "start $tgt-$opt"
    cd "$after"
    "$R" "${flags[@]}" "${claims[@]}" --crate-name=first_account src/user/first_account/lib.rs -o "$out/libfirst_account.rlib"
    "$R" "${flags[@]}" "${claims[@]}" "${first[@]}" --crate-name=meridian_slot src/kernel/ext4_probe.rs -o "$out/libmeridian_slot.rlib"
    "$R" "${flags[@]}" "${claims[@]}" --cfg os_ext4_first_install --crate-name=first_setup \
      --extern "first_account=$out/libfirst_account.rlib" --extern "meridian_slot=$out/libmeridian_slot.rlib" \
      src/user/first_account/offline_v1.rs -o "$out/libfirst_setup.rlib"
    echo "3 claims rlibs $tgt-$opt PASS"
    if [ "$tgt" = x86_64-unknown-linux-gnu ]; then
      "$R" --edition=2021 -Dwarnings -Cpanic=abort "-Copt-level=$opt" -Coverflow-checks=yes \
        --extern "meridian_slot=$out/libmeridian_slot.rlib" "$here/locked-home-check.rs" -o "$out/run"
      "$out/run"
    fi
    for profile in plain initial; do
      config=();if [ "$profile" = initial ];then config=("${first[@]}");fi
      for who in before after; do
        if [ "$who" = before ];then cd "$before";else cd "$after";fi
        "$R" "${flags[@]}" "${config[@]}" --crate-name=meridian_slot --emit=obj \
          src/kernel/ext4_probe.rs -o "$out/$who-$profile.o"
      done
      cmp "$out/before-$profile.o" "$out/after-$profile.o"
      echo "unchanged $tgt-$opt $profile $(sha256sum "$out/after-$profile.o" | cut -d' ' -f1)"
    done
  done
done
cd "$after"
neg(){
  local label=$1;local expected=$2;shift 2
  if rustc "${common[@]}" "$@" --crate-name=meridian_slot src/kernel/ext4_probe.rs -o "$build/bad.rlib" >"$build/$label.log" 2>&1;then
    echo "unexpected success $label";exit 1
  fi
  grep -F "$expected" "$build/$label.log" | head -1
  grep -Fq "$expected" "$build/$label.log"
  echo "expected refusal $label $(sha256sum "$build/$label.log"|cut -d' ' -f1)"
}
neg lack_install 'reservation storage requires' "${claims[@]}"
neg with_output 'initial directory inspection requires' "${claims[@]}" "${first[@]}" --cfg os_ext4_home_output
neg with_login 'initial directory inspection requires' "${claims[@]}" "${first[@]}" --cfg os_ext4_login_slot
neg with_pair 'pair preflight requires' "${claims[@]}" "${first[@]}" --cfg os_home_pair_entry
echo 'matrix PASS profiles=6 claims_rlibs=18 baseline_obj_pairs=12 negative=4'
