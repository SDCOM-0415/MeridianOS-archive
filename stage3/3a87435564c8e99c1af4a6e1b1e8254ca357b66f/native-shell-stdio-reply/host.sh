#!/usr/bin/env bash
# From the source tree after build.sh. No target executable is run.
set -euo pipefail
case "$1" in prior) prior=1 ;; fixed) prior=0 ;; *) exit 2 ;; esac
dir=$(dirname "$(realpath "$0")")
out=$2
mkdir -p "$out"
export DISTRIBUTION="$PWD/build/sdk-dist"
inc=(-I "$DISTRIBUTION/include" -I include -I src/user/shell)
for cc in gcc clang; do
    if [[ $cc == gcc ]]; then
        cxx=g++
        opt=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
        ropt=2
    else
        cxx=clang++
        opt=(-Oz)
        ropt=z
    fi
    r=(--edition=2021 --crate-type=lib --emit=obj -C "opt-level=$ropt" -C panic=abort -C codegen-units=1 -D warnings)
    rustc "${r[@]}" "$dir/wire.rs" -o "$out/rs.o"
    rustc "${r[@]}" src/kernel/native_abi.rs -o "$out/codec.o"
    rustc "${r[@]}" src/user/shell/parse.rs -o "$out/parse.o"
    opts=(-Wall -Wextra -Werror -ffunction-sections "${inc[@]}" "${opt[@]}")
    "$cxx" -std=c++17 "${opts[@]}" -fno-exceptions -fno-rtti -c "$dir/wire.cpp" -o "$out/cpp.o"
    c=(-std=c17 "${opts[@]}" -Wl,--gc-sections -no-pie)
    "$cc" "${c[@]}" "$dir/wire.c" "$out"/{cpp,rs,codec}.o -o "$out/wire"
    printf '%s ' "$cc"; "$out/wire"
    "$cc" "${c[@]}" "$dir/pending.c" -o "$out/pending"
    printf '%s ' "$cc"; "$out/pending"
    for source in bytes start_data start_pack decimal; do
        "$cc" -std=c17 "${opts[@]}" -c "sdk/src/$source.c" -o "$out/$source.o"
    done
    for front in stream command output ipc; do
        flags=()
        src=(src/user/shell/{loop,program}.c)
        if [[ $front != stream ]]; then flags+=(-DMRD_INSTALLED_COMMAND=1); fi
        if [[ $front == output || $front == ipc ]]; then
            flags+=(-DMRD_INSTALLED_OUTPUT=1)
            src+=(src/user/shell/output.c)
        fi
        if [[ $front == ipc ]]; then flags+=(-DMRD_INSTALLED_COMMAND_IPC=1); fi
        for host in 0 1; do for time in 0 1; do
            extra=()
            if ((host)); then extra+=(-DMRD_INSTALLED_HOSTNAME=1); fi
            if ((time)); then extra+=(-DMRD_INSTALLED_MONOTONIC=1); fi
            "$cc" "${c[@]}" "${flags[@]}" "${extra[@]}" -DPRIOR="$prior" \
                "$dir/stream.c" "${src[@]}" "$out"/{bytes,start_data,start_pack,decimal,parse}.o -o "$out/stream"
            printf '%s %s host=%s uptime=%s ' "$cc" "$front" "$host" "$time"
            "$out/stream"
        done; done
    done
done
