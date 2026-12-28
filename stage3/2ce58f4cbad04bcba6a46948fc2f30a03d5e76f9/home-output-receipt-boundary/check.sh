#!/bin/bash
# From a clean MeridianOS checkout, with host rustc, gcc and clang on PATH.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
trap 'rm -f "$out"/check "$out"/parse.o; rmdir "$out"' EXIT
rustc --edition=2021 --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort \
  -C codegen-units=1 -D warnings src/user/shell/parse.rs -o "$out/parse.o"
failed=0
for cc in gcc clang; do
    flags=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
    if [[ $cc == clang ]]; then flags=(-Oz); fi
    for ipc in 0 1; do
        profile=(-DMRD_INSTALLED_COMMAND=1 -DMRD_INSTALLED_OUTPUT=1)
        if ((ipc)); then profile+=(-DMRD_INSTALLED_COMMAND_IPC=1); fi
        echo "host=$cc ipc_fields=$ipc"
        "$cc" -std=c17 -Wall -Wextra -Werror -I src/user/shell -I sdk/include \
          "${flags[@]}" "${profile[@]}" "$here/mho1-stage.c" \
          src/user/shell/{loop,output}.c sdk/src/{bytes,start_data,start_pack,decimal}.c \
          "$out/parse.o" -o "$out/check"
        "$out/check" || failed=1
    done
done
exit "$failed"
