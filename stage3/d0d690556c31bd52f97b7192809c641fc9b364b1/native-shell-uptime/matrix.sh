#!/usr/bin/env bash
# Build profile switches in place; do not execute target files.
set -euo pipefail
dir=$1; mode=$2
mkdir -p "$dir"
makeargs=(-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1)
function build {
  local p=$1 host=$2 time=$3 label=$4 profile= flag= flags=() query=
  case "$p" in
    stream) ;;
    command) profile=-command; flags=(INSTALLED_COMMAND=1);;
    output) profile=-output; flags=(INSTALLED_COMMAND=1 INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1);;
    ipc) profile=-ipc; flags=(INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1);;
    *) return 2;;
  esac
  if ((host)); then query=-hostname; flags+=(INSTALLED_DEFAULTS=1); fi
  if ((time)); then query+=-uptime; fi
  local shell="build/native-mrdsh${profile}${query}/mrdsh"
  make "${makeargs[@]}" "${flags[@]}" INSTALLED_HOSTNAME="$host" INSTALLED_MONOTONIC="$time" installed-root-programs
  python3 "$here/elf.py" "$shell" "$host" "$time" build/installed-root/kernel.base
  sha256sum "$shell" build/installed-root/{kernel.base,mrd-installed-programs} > "$dir/$label.sha"
}
here="$(dirname "$(realpath "$0")")"
for p in stream command output ipc; do
  build "$p" 0 0 "$p-plain"
  build "$p" 1 0 "$p-host"
  if [[ "$mode" == new ]]; then
    build "$p" 1 1 "$p-both"
    build "$p" 0 1 "$p-time"
    build "$p" 0 0 "$p-revert"
    cmp "$dir/$p-plain.sha" "$dir/$p-revert.sha"
  fi
done
