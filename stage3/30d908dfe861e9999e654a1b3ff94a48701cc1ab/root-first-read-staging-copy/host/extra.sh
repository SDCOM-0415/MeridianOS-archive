#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
d=$PWD
for v in original candidate; do
 cd "$d/repo"
 cp "$d/$v.c" src/arch/x86_64/virtio_blk.c
 make -j2 VERSION=dev PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=0 build/installed-root/boot/storage.obj build/live/storage.obj > "$d/logs/$v-notrace-live.log" 2>&1
 cp build/installed-root/boot/storage.obj "$d/artifacts/$v-notrace.obj"
 cp build/live/storage.obj "$d/artifacts/$v-live.obj"
 cd "$d"
 for group in notrace live; do objdump -dr "artifacts/$v-$group.obj" | sed '1,3d' >"artifacts/$v-$group.asm"; done
done
cmp artifacts/{original,candidate}-live.asm
for group in live notrace active passive generic runtime;do
 sha256sum artifacts/{original,candidate}-$group.asm
 for v in original candidate; do objdump -h "artifacts/$v-$group.obj" | grep -m1 -E '[.]text[ ]+'; done
done
for v in original candidate; do
 sed -n '/<request>:/,/^$/p' artifacts/$v-notrace.asm | grep -E 'memcpy|dma_(un)?map|add +\$0x8,'
done
