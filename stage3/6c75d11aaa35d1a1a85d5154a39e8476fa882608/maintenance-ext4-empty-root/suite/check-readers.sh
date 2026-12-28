#!/bin/bash
# Run in the candidate checkout. Compile separate read and transaction
# libraries as in docs/home.md; do not link, boot or run them.
set -euo pipefail
work=$(mktemp -d)
flags=(--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2
       -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1)
for target in host x86_64-unknown-uefi; do
    args=()
    [[ $target == host ]] || args+=(--target="$target")
    path="$work/$target"
    mkdir "$path"
    codec="$path/libmeridian_installed_root.rlib"
    rustc "${flags[@]}" "${args[@]}" --cfg mrd_system_manifest_v1 --crate-name=meridian_installed_root \
        src/resources/installed_root.rs -o "$codec"
    for kind in entry system account reopen ordered callback; do
        name=meridian_pair_reader
        mode=(--cfg os_home_pair_entry)
        case "$kind" in
            entry) ;;
            system|account|reopen)
                mode+=(--cfg os_home_pair_system --extern meridian_installed_root="$codec")
                [[ $kind == system ]] || mode+=(--cfg os_home_pair_account)
                [[ $kind != reopen ]] || mode+=(--cfg os_home_pair_reopen)
                ;;
            ordered|callback)
                name=meridian_home
                mode=(--cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_first_slot --cfg os_ext4_home_output)
                [[ $kind == ordered ]] || mode+=(--cfg os_home_callbacks)
                ;;
        esac
        rustc "${flags[@]}" "${args[@]}" --crate-name="$name" "${mode[@]}" \
            src/kernel/ext4_probe.rs -o "$path/lib$kind.rlib"
        echo "OK $target $kind"
    done
done
rustc --edition=2021 --crate-type=rlib --crate-name meridian_root_probe \
    --cfg mrd_offline_root -Dwarnings src/kernel/ext4_probe.rs -o "$work/libmeridian_root_probe.rlib"
echo "OK host offline"
