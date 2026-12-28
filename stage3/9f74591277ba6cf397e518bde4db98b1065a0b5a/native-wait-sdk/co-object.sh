#!/bin/bash
set -eu
objs=(build/obj/src/kernel/process.rs.obj build/obj/src/kernel/native_abi.rs.obj)
for path in baseline src; do (cd "$path"; RUSTC=rustc make PROCESS_TASKS=1 NATIVE_CONTEXT=1 "${objs[@]}"); done
for obj in "${objs[@]}"; do
  cmp "baseline/$obj" "src/$obj"
  sha256sum "src/$obj"
done
