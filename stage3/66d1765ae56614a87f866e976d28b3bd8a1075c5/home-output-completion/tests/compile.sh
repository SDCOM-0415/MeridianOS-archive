#!/usr/bin/env bash
set -euo pipefail
# In a source checkout, provide a private, empty output folder.
out=${1:?output directory}
level=${2:-2}
target=${3:-x86_64-unknown-linux-gnu}
mkdir -p "$out"
flags=(--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level="$level" -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 --target="$target")
echo "Build: $target level=$level"
rustc "${flags[@]}" --crate-name=meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o "$out/libmeridian_installed_root.rlib"
home=(--cfg os_ext4_ordered --cfg os_ext4_home_create)
rustc "${flags[@]}" --crate-name=meridian_home "${home[@]}" src/kernel/ext4_probe.rs -o "$out/create-only.rlib"
rustc "${flags[@]}" --crate-name=meridian_home "${home[@]}" --cfg os_ext4_home_output src/kernel/ext4_probe.rs -o "$out/libmeridian_home.rlib"
echo 'create-only and output-only: PASS'
for mode in standalone callbacks; do
    defs=()
    if [[ "$mode" = callbacks ]]; then defs=(--cfg os_home_callbacks); fi
    mkdir -p "$out/$mode"
    rustc "${flags[@]}" --crate-name=meridian_home "${home[@]}" --cfg os_ext4_home_output --cfg os_ext4_first_slot "${defs[@]}" src/kernel/ext4_probe.rs -o "$out/$mode/libmeridian_home.rlib"
    for setup in single pair; do
        pair=()
        if [[ "$setup" = pair ]]; then pair=(--cfg os_home_pair); fi
        rustc "${flags[@]}" --crate-name=meridian_provider --cfg os_home_provider "${defs[@]}" "${pair[@]}" --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" --extern meridian_home="$out/$mode/libmeridian_home.rlib" src/kernel/partuuid.rs -o "$out/$mode/libmeridian_provider_$setup.rlib"
        echo "provider $mode $setup: PASS"
    done
done
