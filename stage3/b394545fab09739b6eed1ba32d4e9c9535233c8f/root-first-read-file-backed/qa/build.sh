#!/bin/bash
set -euo pipefail
d=$(realpath "$(dirname "$0")/..")
q="$d/qa"
out="$d/obj"
mkdir -p "$out"
umask 077
flags=(-std=c17 -O2 -ffunction-sections -fdata-sections -I. -Iinclude -Ibuild/generated -Isdk/include -Isrc/user/storage_services -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_FIRST=1 -DOS_INSTALLED_LOGIN_FILES=1 -DOS_INSTALLED_AUTHORITY=1 -DOS_INSTALLED_MOUNT_TRACE=1 -DOS_NATIVE_GATE=1 -DOS_NATIVE_CONTEXT=1 -DOS_PROCESS_TASKS=1 -DOS_SERVICE_TASKS=1 -DOS_EXT4_PROBE=1 -DOS_EARLY_ELF=1 -DOS_SHELL_TOOLS=1 -DOS_SHELL_LOCALE=1 -DOS_SHELL_RAMFS=1 -DOS_SHELL_FAT32=1 -DOS_SHELL_INSTALLER=1 -DMRD_STORAGE_ELF=1)
cc=${CC:-clang}
if [ "$cc" = gcc ];then flags+=(-fsanitize=undefined -fno-sanitize-recover=all);fi
for i in init mountd deviced logind mrdsh; do
   hash=$(sha256sum < "build/native-$i/$i")
   export "MERIDIAN_DEPLOYED_${i^^}_SHA256=${hash%% *}"
done
if [ "${1:-all}" != fast ];then
 rflags=(--edition=2021 -C opt-level=2 -C panic=abort -C no-vectorize-loops -C no-vectorize-slp -D warnings)
 rustc "${rflags[@]}" --crate-type=rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs -o "$out/libmeridian_installed_root.rlib"
 for unit in src/arch/x86_64/early_elf.rs src/kernel/ipc.rs src/kernel/native_abi.rs src/kernel/module.rs src/kernel/partuuid.rs src/kernel/ext4_probe.rs src/kernel/vfs_read.rs src/boot/installed/reader.rs; do
   rustc "${rflags[@]}" --cfg os_installed_selection --cfg os_installed_broker --cfg os_installed_system --cfg os_installed_authority --cfg os_installed_login_files --cfg os_installed_mount_trace -C no-redzone=yes --crate-type=lib --emit=obj --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" "$unit" -o "$out/$(basename "$unit").o"
 done
fi
for unit in src/kernel/module_services.c src/boot/installed/reader.c src/vendor/bearssl/{dec32be,enc32be,sha2small}.c sdk/src/start_pack.c;do
 "$cc" "${flags[@]}" -c "$unit" -o "$out/$(basename "$unit").o"
done
if [ "${1:-all}" = pre ];then exit 0;fi
for unit in "$q"/{drive,probe}.c;do "$cc" "${flags[@]}" -c "$unit" -o "$out/$(basename "$unit").o";done
for l in A B;do
 "$cc" "${flags[@]}" -Wl,--gc-sections "$out"/*.o build/native-storage-services/{bytes,start_data,service,mountd}.o "$out/libmeridian_installed_root.rlib" "$d"/data/$l/host_fixture.c -o "$d"/"$cc"-$l
done
