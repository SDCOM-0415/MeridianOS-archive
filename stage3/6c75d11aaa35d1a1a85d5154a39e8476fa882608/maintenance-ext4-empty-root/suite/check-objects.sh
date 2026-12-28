#!/bin/bash
set -euo pipefail
# Run in the clean candidate checkout. The project's pinned tools are
# materialized and verified through the same build process as 'all'.
flags=(REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000)
expect() {
    local obj=$1
    local yes=$2 no=$3
    local names
    names=$(llvm-nm "$obj")
    grep -E " [UT] $yes$" <<<"$names"
    if grep -qE " [UT] $no$" <<<"$names"; then echo "unexpected $no"; return 1; fi
    echo "OK: $obj"
}
expected=os_ext4_maintenance_root_v1
old=os_ext4_probe_v1
make -j2 "${flags[@]}" EXT4_DIR_DIAG=1 EXT4_JOURNAL_CHECK=1 VFS_EXT4_DATA=1 \
    build/live/ext4_probe.obj build/live/module_services.obj \
    build/installed-root/boot/ext4-system.obj build/installed-root/boot/modules.obj \
    build/obj/src/kernel/ext4_probe.rs.obj build/obj/src/kernel/module_services.c.obj
for obj in build/obj/src/kernel/module_services.c.obj build/live/module_services.obj; do
    expect "$obj" "$expected" "$old"
done
for obj in build/obj/src/kernel/ext4_probe.rs.obj build/live/ext4_probe.obj; do
    for name in "$expected" "$old"; do
        llvm-nm "$obj" | grep -E " T $name$"
    done
done
for obj in build/installed-root/boot/{modules,ext4-system}.obj; do
    expect "$obj" "$old" "$expected"
done
temp=$(mktemp -d)
for cfg in os_installed_system os_ext4_ordered os_home_pair_entry os_home_callbacks mrd_offline_root; do
    if rustc --edition=2021 --crate-type=lib --emit=metadata -Dwarnings \
             --cfg os_ext4_root_diag --cfg "$cfg" src/kernel/ext4_probe.rs -o "$temp/reject.rmeta" \
             >"$temp/$cfg.log" 2>&1; then
        echo "unexpected cfg accepted $cfg"; exit 1
    fi
    grep -q 'maintenance root reporting must stay separate' "$temp/$cfg.log"
    echo "OK expected separate-build rejection: $cfg"
done
