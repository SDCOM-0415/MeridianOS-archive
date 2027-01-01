set -euo pipefail
cd "$(dirname "$0")"
d=$PWD
p=src/arch/x86_64/virtio_blk.c
for v in original candidate; do
 cp "$v.c" "$d/repo/$p"
 cd "$d/repo"
 make -j2 VERSION=dev PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 build/installed-root/boot/storage.obj build/obj/src/kernel/runtime.c.obj build/obj/src/arch/x86_64/virtio_blk.c.obj > "$d/logs/$v-objects.log" 2>&1
 cp build/installed-root/boot/storage.obj "$d/artifacts/$v-active.obj"
 cp build/obj/src/kernel/runtime.c.obj "$d/artifacts/$v-runtime.obj"
 cp build/obj/src/arch/x86_64/virtio_blk.c.obj "$d/artifacts/$v-generic.obj"
 make VERSION=dev build/installed-root/boot/storage.obj >"$d/logs/$v-no-first.log" 2>&1
 cp build/installed-root/boot/storage.obj "$d/artifacts/$v-passive.obj"
 cd "$d"
 for group in active generic passive runtime; do objdump -dr "artifacts/$v-$group.obj" | sed '1,3d' >"artifacts/$v-$group.asm"; done
done
for group in generic passive runtime;do cmp "artifacts/original-$group.asm" "artifacts/candidate-$group.asm";done
