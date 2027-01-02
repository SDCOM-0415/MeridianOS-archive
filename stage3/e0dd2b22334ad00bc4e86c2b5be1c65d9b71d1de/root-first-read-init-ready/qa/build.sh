#!/usr/bin/env bash
# Usage: bash qa/build.sh CLEAN_MAIN EMPTY_OR_NEW_OUTPUT clang 2
set -euo pipefail
q=$(cd "$(dirname "$0")" && pwd -P)
src=$(cd "$1" && pwd -P)
mkdir "$2"
d=$(cd "$2" && pwd -P)
cc=$3
opt=$4
case "$opt" in 0|2) ;; *) exit 2 ;; esac
case "$cc" in gcc|clang) ;; *) exit 2 ;; esac
test "$(uname -sm)" = 'Linux x86_64'
test "$(git -C "$src" rev-parse HEAD)" = e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de
test -z "$(git -C "$src" status --porcelain --untracked-files=no)"
export QA_TREE="$d/copy"
mkdir "$QA_TREE"
git -C "$src" checkout-index --all --prefix="$QA_TREE/"
cd "$QA_TREE"
cat "$q/reader.rs" >> src/kernel/installed_storage_broker.rs
cat "$q/providers.rs" >> src/kernel/installed_providers.rs
cat "$q/exchange.rs" >> src/kernel/installed_child_io.rs
cat >> src/kernel/process_native.rs <<'RS'

#[cfg(all(test, qa_exchange, target_os="linux",target_arch="x86_64"))]
pub(crate) fn qa_dispatch(call: wire::Call)->wire::Reply { dispatch(call,true) }
RS
printf '#define OS_BUILD_VERSION "dev"\n' > "$d/os_build_version.h"
export MERIDIAN_NATIVE_CLOCK="$d/clock.bin"
nasm -f bin -Wall -Werror -DCLOCK_FX=0 src/user/x86_64/clock.asm -o "$MERIDIAN_NATIVE_CLOCK"
for role in INIT MOUNTD DEVICED LOGIND MRDSH; do
    h=$(printf 'exchange linux host compile-only %s' "$role" | sha256sum)
    export MERIDIAN_DEPLOYED_${role}_SHA256=${h%% *}
done
rf=(--edition=2021 -Dwarnings -C opt-level="$opt" -C codegen-units=1)
flags=(--cfg os_installed_mount_trace --cfg qa_exchange --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks --cfg os_installed_authority)
rustc "${rf[@]}" --crate-name meridian_installed_root --crate-type=rlib --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o "$d/libmeridian_installed_root.rlib"
rustc "${rf[@]}" "${flags[@]}" --cfg test --crate-name qa_reader --crate-type=rlib --cfg os_installed_selection --cfg os_installed_broker --extern meridian_installed_root="$d/libmeridian_installed_root.rlib" src/boot/installed/reader.rs -o "$d/libqa_reader.rlib"
rustc "${rf[@]}" "${flags[@]}" --crate-name qa_ipc --crate-type=rlib src/kernel/ipc.rs -o "$d/libqa_ipc.rlib"
rustc "${rf[@]}" --crate-name qa_abi --crate-type=rlib src/kernel/native_abi.rs -o "$d/libqa_abi.rlib"
cf=(-O"$opt" -std=c17 -ffunction-sections -fdata-sections -DMRD_STORAGE_ELF=1 -Isdk/include -Iinclude -I"$d" -DQA_EXCHANGE -DOS_EXT4_PROBE=1 -DOS_NATIVE_GATE=1 -DOS_SERVICE_TASKS=1 -DOS_INSTALLED_AUTHORITY=1 -Wall -Wextra -Werror)
link=()
for f in src/user/storage_services/{service,mountd}.c sdk/src/{bytes,start_data,start_pack}.c src/user/init/init.c "$q/parallel.c" src/boot/installed/reader.c "$q/module.c"; do
    o="$d/$(basename "$f").o"
    "$cc" "${cf[@]}" -c "$f" -o "$o"
    link+=(-C link-arg="$o")
done
rustc "${rf[@]}" "${flags[@]}" --test --crate-name exchange_host -L dependency="$d" --extern qa_ipc="$d/libqa_ipc.rlib" --extern qa_reader="$d/libqa_reader.rlib" --extern qa_abi="$d/libqa_abi.rlib" "${link[@]}" src/kernel/process.rs -o "$d/test"
