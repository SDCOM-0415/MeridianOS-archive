#!/usr/bin/env bash
set -euo pipefail
flags=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1)
reject() {
  local why=$1 status=0 output
  shift
  output=$(make -n VERSION=dev "$@" installed-root-programs 2>&1) || status=$?
  [[ $status == 2 && $output == *"$why"* ]] || { echo "$output"; return 1; }
  printf 'expected: %s\n' "$why"
}
reject 'INSTALLED_MONOTONIC must be 0 or 1' INSTALLED_MONOTONIC=2
reject 'INSTALLED_HOSTNAME must be 0 or 1' INSTALLED_HOSTNAME=2
reject 'INSTALLED_MONOTONIC=1 requires installed sessions' INSTALLED_MONOTONIC=1
reject 'INSTALLED_HOSTNAME=1 requires INSTALLED_DEFAULTS=1' "${flags[@]}" INSTALLED_HOSTNAME=1 INSTALLED_MONOTONIC=1
reject 'INSTALLED_COMMAND_IPC=1 requires INSTALLED_COMMAND=1' "${flags[@]}" INSTALLED_COMMAND_IPC=1 INSTALLED_MONOTONIC=1
reject 'INSTALLED_OUTPUT=1 requires INSTALLED_COMMAND=1 INSTALLED_AUTHORITY=1' "${flags[@]}" INSTALLED_COMMAND=1 INSTALLED_OUTPUT=1 INSTALLED_MONOTONIC=1
