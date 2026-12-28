#!/usr/bin/env bash
# Run after build.sh in the corresponding tree, against the same VERSION.
set -euo pipefail
out=$(realpath "$1")
: > "$out/profiles.sha256"
args=(-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1
      NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1)
for p in '' -command -output -ipc; do
  flags=()
  if [[ -n "$p" ]]; then flags+=(INSTALLED_COMMAND=1); fi
  case "$p" in
    -output) flags+=(INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1);;
    -ipc) flags+=(INSTALLED_COMMAND_IPC=1);;
  esac
  for q in '' -hostname -hostname-uptime -uptime; do
    query=()
    if [[ $q == *-hostname* ]]; then query+=(INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1); fi
    if [[ $q == *-uptime* ]]; then query+=(INSTALLED_MONOTONIC=1); fi
    shell="build/native-mrdsh${p}${q}/mrdsh"
    make "${args[@]}" "${flags[@]}" "${query[@]}" "$shell"
    sha256sum "$shell" >> "$out/profiles.sha256"
    stat -c '%n %a %s' "$shell" >> "$out/sizes"
  done
done
