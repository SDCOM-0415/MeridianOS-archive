#!/usr/bin/env bash
# Three representative unsealed build profiles. Do not launch target binaries.
set -euo pipefail
qa=$(dirname "$(realpath "$0")")
args=(-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1
      NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1)
make "${args[@]}" installed-root-programs
python3 "$qa/pins.py" "$1" "$2" build/native-mrdsh/mrdsh
make "${args[@]}" INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 INSTALLED_HOSTNAME=1 \
     INSTALLED_DEFAULTS=1 INSTALLED_MONOTONIC=1 installed-root-programs
python3 "$qa/pins.py" "$1" "$2" build/native-mrdsh-ipc-hostname-uptime/mrdsh
make "${args[@]}" INSTALLED_COMMAND=1 INSTALLED_HOSTNAME=1 INSTALLED_DEFAULTS=1 \
     INSTALLED_MONOTONIC=1 installed-root-programs
python3 "$qa/pins.py" "$1" "$2" build/native-mrdsh-command-hostname-uptime/mrdsh
