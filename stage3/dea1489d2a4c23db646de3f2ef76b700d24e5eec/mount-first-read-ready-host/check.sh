#!/bin/bash
# Run from a clean checkout after building the normal five native programs.
set -eu -o pipefail
export LC_ALL=C
T=$(cd "$(dirname "$0")" && pwd -P)
W=$1
test ! -e "$W"
mkdir -m700 "$W"
W=$(cd "$W" && pwd -P)
git rev-parse HEAD HEAD^{tree}
git diff --quiet HEAD -- src sdk
for name in init mrdsh mountd deviced logind; do
    sha=$(sha256sum "build/native-$name/$name" | cut -d' ' -f1)
    export "MERIDIAN_DEPLOYED_$(printf '%s' "$name" | tr a-z A-Z)_SHA256=$sha"
    printf '%s %s\n' "$sha" "$name"
done
cp -r src sdk "$W"
cp "$T/host.rs" "$W/"
cd "$W"
mkdir process
python3 "$T/blocks.py"
# Temporary test-only sibling access. All tested methods remain unchanged.
cat "$T/broker.rs" >>src/kernel/installed_storage_broker.rs
for name in installed_storage:broker installed_view:storage; do
    printf '\npub(crate) use %s::fixture;\n' "$(echo "$name"|cut -d: -f2)" >> "src/kernel/$(echo "$name"|cut -d: -f1).rs"
done
printf '\npub(crate) use installed_view::fixture;\n' >>src/boot/installed/selection.rs
printf '\npub(crate) use selection::fixture;\n' >>src/boot/installed/reader.rs
cat "$T/ext4.rs" >>src/kernel/ext4_mount.rs
printf '\npub(crate) use ext4_mount::qa_pin;\n' >>src/kernel/ext4_probe.rs
rustc --edition=2021 --crate-name meridian_installed_root --crate-type rlib \
    --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o libmeridian_installed_root.rlib
for cc in gcc clang; do
    echo "compiler=$cc"
    if [[ "$cc" = gcc ]]; then
        opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
        flags=(-C link-arg=-lubsan -C opt-level=2)
    else
        opts=(-Oz)
        flags=(-C opt-level=0)
    fi
    "$cc" -std=c17 -DMRD_STORAGE_ELF=1 -Isdk/include -Wall -Wextra -Werror "${opts[@]}" -c \
        src/user/storage_services/{service,mountd}.c sdk/src/{start_data,bytes}.c
    rustc --edition=2021 -D warnings --cfg os_installed_selection --cfg os_installed_broker \
        --cfg os_installed_mount_trace --cfg os_installed_init --cfg os_installed_authority \
        --cfg os_installed_system --extern meridian_installed_root=libmeridian_installed_root.rlib \
        -C link-args="service.o mountd.o start_data.o bytes.o -lcrypto" "${flags[@]}" host.rs -o run
    for layout in A B; do
        for mode in single batch; do
            for fault in normal first-pending first-check second-pending second-check \
                after-read send-before send-during read-revoke read-io send-io recv-io \
                bind-timeout margin blocked-early per-call per-page; do
                ./run "$layout" "$mode" "$fault"
            done
        done
    done
done
