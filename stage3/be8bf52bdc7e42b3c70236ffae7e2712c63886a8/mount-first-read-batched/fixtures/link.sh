#!/bin/bash
set -eu
t=$(cd "$(dirname "$0")" && pwd)
work=$1;cc=$2
mkdir -p "$work"/{kernel,boot/installed}
cp src/boot/installed/{reader,selection}.rs "$work/boot/installed/"
cp src/kernel/{partuuid,module,ext4_probe,ext4_mount,ext4_system,ext4_login,vfs_read_abi,installed_io,installed_view,installed_storage,installed_programs,early_plan}.rs "$work/kernel/"
cat "$t/loans.rs" >> "$work/kernel/ext4_mount.rs"
cat "$t/sample.rs" >> "$work/kernel/installed_view.rs"
ln -sfn "$PWD/src/resources" "$work/resources"
cp "$t/host.rs" "$work/host.rs"
for n in mrdsh deviced init logind mountd; do
 export "MERIDIAN_DEPLOYED_${n^^}_SHA256=$(sha256sum "build/native-$n/$n"|cut -d' ' -f1)"
done
flags=()
for o in "$work"/*.o; do flags+=(-C "link-arg=$o");done
if [[ "$cc" == gcc ]];then flags+=(-C link-arg=-lubsan);fi
if [[ "${3-}" == "login" ]];then flags+=(--cfg os_installed_login_files);fi
rustc --edition=2021 -C opt-level=2 -C panic=abort --cfg os_installed_selection --cfg os_installed_system --extern meridian_installed_root=build/installed-root/libmeridian_installed_root.rlib "${flags[@]}" "$work/host.rs" -o "$work/host"
