#!/usr/bin/env bash
# From the product tree, after building the opt-in implicit-exit profile.
set -euo pipefail
here=$(dirname "$(realpath "$0")")
out=$(mktemp -d)
function reject {
  local expected=$1 status=0 output
  shift
  output=$(make -n VERSION=dev "$@" all 2>&1) || status=$?
  [[ "$status" == 2 && "$output" == *"$expected"* ]] || { echo "$output"; exit 1; }
  echo "rejected: $expected"
}
base=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1)
reject 'NATIVE_WAIT_IPC_EXIT must be 0 or 1' NATIVE_WAIT_IPC_EXIT=2
reject 'NATIVE_WAIT_IPC_EXIT=1 requires NATIVE_WAIT_IPC=1' NATIVE_WAIT_IPC_EXIT=1
reject 'NATIVE_WAIT_IPC_EXIT=1 requires NATIVE_WAIT_IPC=1' "${base[@]}" NATIVE_WAIT_DIAG=1 NATIVE_HANDLES=1 NATIVE_WAIT_IPC_EXIT=1
reject 'NATIVE_WAIT_IPC=1 requires NATIVE_WAIT_DIAG=1 and NATIVE_HANDLES=1' "${base[@]}" NATIVE_WAIT_DIAG=1 NATIVE_WAIT_IPC=1 NATIVE_WAIT_IPC_EXIT=1
reject 'NATIVE_WAIT_IPC=1 requires NATIVE_WAIT_DIAG=1 and NATIVE_HANDLES=1' "${base[@]}" NATIVE_HANDLES=1 NATIVE_WAIT_IPC=1 NATIVE_WAIT_IPC_EXIT=1
if nasm -f bin -Wall -Werror -DPROGRAM_child=1 -DWAIT_IPC_EXIT=1 src/user/x86_64/wait.asm -o "$out/invalid" >"$out/reject.log" 2>&1; then exit 1; fi
grep -F 'WAIT_IPC_EXIT needs WAIT_IPC' "$out/reject.log"
rustc --edition=2021 --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort -C codegen-units=1 -D warnings src/arch/x86_64/early_elf.rs -o "$out/elf.o"
gcc -std=c17 -Wall -Wextra -Werror -O2 -fsanitize=undefined -fno-sanitize-recover=all -Iinclude "$here/plan.c" "$out/elf.o" -o "$out/plan"
for t in parent child; do
  for m in 0 1; do
    nasm -f bin -Wall -Werror -DPROGRAM_"$t"=1 -DWAIT_IPC=1 -DWAIT_IPC_EXIT="$m" src/user/x86_64/wait.asm -o "$out/$t-$m"
    "$out/plan" "$out/$t-$m"
  done
  cmp "$out/$t-1" "build/native-$t.elf"
done
python3 - "$out" <<'PY'
from pathlib import Path
import sys
r=Path(sys.argv[1])
efi=Path('build/esp/EFI/BOOT/BOOTX64.EFI').read_bytes()
live=Path('build/live/BOOTX64.EFI').read_bytes()
assert len(live)<=1031680
for who in ('parent','child'):
    old=(r/f'{who}-0').read_bytes()
    current=(r/f'{who}-1').read_bytes()
    for img in (efi, live):
        assert img.count(old)==0 and img.count(current)>=1
    # Static D-028 operation tags, not measurements of executed system calls.
    def tags(data):
        return {n:data.count((0x4d52000100000000 | n).to_bytes(8,'little')) for n in (3,4,5,6,9,10)}
    if who=='child':
        assert tags(old)=={3:1,4:0,5:0,6:1,9:1,10:0}
        assert tags(current)=={3:1,4:0,5:0,6:0,9:0,10:0}
    else:
        assert tags(current)==tags(old)=={3:1,4:1,5:2,6:1,9:0,10:1}
    print(f'{who}: ELF={len(current)} tags={tags(current)}')
print(f'Live={len(live)} free={1031680-len(live)}')
PY
