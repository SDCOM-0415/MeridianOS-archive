#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
src=$(cd "${MERIDIAN_SRC:?}" && pwd -P)
rustc --edition=2021 -D warnings --crate-type=rlib --crate-name split_storage_frame "$src/src/kernel/installed_split_frame.rs" -o libsplit_storage_frame.rlib
rustc --edition=2021 -D warnings --extern split_storage_frame=libsplit_storage_frame.rlib emit.rs -o emit
./emit
for cc in gcc clang; do
 for opt in 0 2; do
  for role in 1 2; do
   out="host-$cc-O$opt-role$role"; mkdir -p "$out"
   for source in service-test.c "$src/src/user/storage_services/"{split_service.c,split_frame.c} \
                 "$src/sdk/src/"{bytes.c,start_data.c,start_pack.c}; do
     "$cc" -std=c17 -O"$opt" -Wall -Wextra -Werror -fsanitize=undefined -fno-sanitize-recover=all \
        -DMRD_STORAGE_SPLIT_ROLE_V2="$role" -I"$src/sdk/include" -I"$src/src/user/storage_services" \
        -c "$source" -o "$out/$(basename "$source").o"
   done
   # Link the installed UBSan runtime for both sets of compiler objects.
   gcc -fsanitize=undefined "$out/"*.o -o service-test
   printf '%s O%s: ' "$cc" "$opt"
   ./service-test
  done
 done
done
