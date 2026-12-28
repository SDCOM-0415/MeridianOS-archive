#!/usr/bin/env bash
# Clean copy of MeridianOS sources, preinstalled SDK cross toolchain. Host tests and static files only.
set -euo pipefail
out=$1
if [[ -n ${TOOLS_CACHE:-} ]]; then
  cache=$(make -s tools-dir)
  test "${TOOLS_CACHE##*/}" = "${cache##*/}"
  mkdir -p "${cache%/*}"
  cp -r "$TOOLS_CACHE" "$cache"
fi
args=(-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328)
make "${args[@]}" all check iso usb sdk-dist native-shell native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc
(
  cd build
  sha256sum esp/EFI/BOOT/BOOTX64.EFI meridian-bios.img live/BOOTX64.EFI MeridianOS-x86_64.iso MeridianOS-x86_64-usb.img virtio-test.img early.img
  find sdk-dist -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum
) > "$out-default.sha"
args+=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1)
for front in '' -command -output -ipc; do
  opts=()
  if [[ -n $front ]]; then opts+=(INSTALLED_COMMAND=1); fi
  if [[ $front == -output ]]; then opts+=(INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1); fi
  if [[ $front == -ipc ]]; then opts+=(INSTALLED_COMMAND_IPC=1); fi
  for query in -hostname -uptime -hostname-uptime; do
    flags=()
    if [[ $query == *-hostname* ]]; then flags+=(INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1); fi
    if [[ $query == *-uptime ]]; then flags+=(INSTALLED_MONOTONIC=1); fi
    make "${args[@]}" "${opts[@]}" "${flags[@]}" "build/native-mrdsh$front$query/mrdsh"
  done
done
(
  cd build
  sha256sum native-shell/shell.o native-mrdsh*/mrdsh
) > "$out-shell.sha"
test -z "$(nm -u build/native-shell/shell.o)"
python3 - <<'PY'
import pathlib, struct
files = sorted(pathlib.Path("build").glob("native-mrdsh*/mrdsh"))
assert len(files) == 16
for path in files:
    elf = path.read_bytes()
    hdr = struct.unpack_from("<16sHHIQQQIHHHHHH", elf)
    assert path.stat().st_mode & 0o777 == 0o444 and len(elf) <= 65536
    assert hdr[0][:7] == b"\x7fELF\x02\x01\x01" and hdr[1:4] == (2,62,1)
    assert hdr[5:] == (64,0,0,64,56,3,0,0,0)
    r,rx,rw = [struct.unpack_from("<IIQQQQQQ",elf,64+i*56) for i in range(3)]
    assert [r[1],rx[1],rw[1]] == [4,5,6]
    for x in (r,rx,rw):
        assert x[0] == 1 and x[4] == 0 and x[7] == 4096 and x[2] % 4096 == 0
        assert x[3] == 0x8000000000+x[2] and x[2]+x[5] <= len(elf)
    assert r[2] == 0 and 232 <= r[5] == r[6] <= rx[2]
    assert rx[5] == rx[6] and rx[3] <= hdr[4] < rx[3]+rx[5] <= rw[3]
    assert rw[2] == len(elf) and not rw[5] and 0 < rw[6] <= 20480
    print(path.parent.name, "ELF",len(elf),"rx",rx[5],"fill",rw[2]-rx[2]-rx[5])
PY
