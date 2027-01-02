#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(cd "${MERIDIAN_SRC:?}" && pwd -P)
for opt in 0 2; do
 rustc --edition=2021 --crate-type=rlib --crate-name split_storage_frame -D warnings -C "opt-level=$opt" "$src/src/kernel/installed_split_frame.rs" -o libsplit_storage_frame.rlib
 for cc in gcc clang; do
  "$cc" -O"$opt" -std=c17 -Wall -Wextra -Werror -fsanitize=undefined -fno-sanitize-recover=all -c "$src/src/user/storage_services/split_frame.c" -o frame.o
  rustc --edition=2021 -D warnings -C "opt-level=$opt" -Clink-arg=frame.o -Clink-arg=-lubsan --extern split_storage_frame=libsplit_storage_frame.rlib interop.rs -o interop
  printf '%s O%s\n' "$cc" "$opt"
  ./interop
 done
done
