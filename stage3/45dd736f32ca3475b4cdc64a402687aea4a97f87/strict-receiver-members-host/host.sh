#!/usr/bin/env bash
# Usage: bash host.sh BASE_CHECKOUT CANDIDATE_CHECKOUT EMPTY_OUTPUT
# Requires the project compiler suite, including both target cores.
# Builds only public unsealed objects. Never run native target programs here.
set -euo pipefail
here=$(dirname "$(realpath "$0")")
before=$(realpath "$1"); after=$(realpath "$2"); out=$(realpath "$3")
[[ -d "$out" && ! -L "$out" && -z "$(ls -A "$out")" ]]
rustc -V
export SOURCE_DATE_EPOCH=1798050328
for n in 0 1; do
  for side in before after; do
    cd "${!side}"
    d="$out/$n-$side"
    mkdir -m 0700 "$d"
    make -j3 REPRODUCIBLE=1 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
      NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_COMMAND="$n" \
      installed-root-programs installed-root-tool >"$d/build.log" 2>&1
    sha256sum "$d/build.log" build/installed-root/{kernel.base,mrd-installed-root,mrd-installed-programs}
    cp build/installed-root/{kernel.base,mrd-installed-root,mrd-installed-programs} "$d"
    (
      cd "$d"
      for tool in mrd-installed-programs mrd-installed-root; do
        for t in no-args missing-receipt empty-check empty-manifest; do
          case "$t" in
            no-args) args=();;
            missing-receipt) args=(verify-system);;
            empty-check) args=(check-system);;
            empty-manifest) args=(manifest);;
          esac
          rc=0
          ./"$tool" "${args[@]}" </dev/null >"$tool-$t.out" 2>"$tool-$t.err" || rc=$?
          [[ $rc == 1 && ! -s "$tool-$t.out" && -s "$tool-$t.err" ]]
        done
      done
    )
  done
  for name in kernel.base mrd-installed-root; do
    cmp "$out/$n-before/$name" "$out/$n-after/$name"
  done
  for result in "$out/$n-before/"*.err; do cmp "$result" "$out/$n-after/$(basename "$result")"; done
  echo "profile=$n generic binary, unsealed kernel and 8 rejected CLI cases matched"
  # Make passes the same public product digests to the installed program checker.
  pin() { local digest; digest=$(sha256sum < "$2"); export "MERIDIAN_DEPLOYED_${1}_SHA256=${digest%% *}"; }
  export MERIDIAN_DEPLOYED_VERSION=$(cut -d '"' -f2 < build/generated/os_build_version.h)
  pin KERNEL build/installed-root/kernel.base
  pin EARLY build/early.img
  pin DEFAULTS src/resources/defaults.conf
  pin LICENSE LICENSE
  pin TTY build/live-resources/MERIDIAN.RSC
  for name in deviced init logind mountd; do pin "${name^^}" "build/native-$name/$name"; done
  opts=(--cfg mrd_pinned_programs)
  if (( n )); then
    opts+=(--cfg os_installed_command)
    pin MRDSH build/native-mrdsh-command/mrdsh
    pin MRDARGS build/native-mrdargs/mrdargs
  else
    pin MRDSH build/native-mrdsh/mrdsh
  fi
  copy="$out/src-$n"
  mkdir -p "$copy/system_package"
  cp src/resources/{install_bundle,install_pe,installed_pins,system_package}.rs "$copy/"
  cp "$here/members.rs" "$copy/system_package/"
  printf '\n#[cfg(test)] mod members;\n' >> "$copy/system_package.rs"
  for opt in 2 z; do
    temp="$out/cases-$n-$opt"
    mkdir -m 0700 "$temp"
    rustc --edition=2021 --test -D warnings -C opt-level="$opt" -C overflow-checks=yes \
      "${opts[@]}" --extern meridian_installed_root=build/installed-root/libmeridian_installed_root.rlib \
      --extern meridian_elf=build/installed-root/libmeridian_elf.rlib \
      "$copy/install_bundle.rs" -o "$temp/test"
    echo "command=$n opt=$opt"
    (cd "$temp"; ./test --test-threads=1 --nocapture)
  done
done
