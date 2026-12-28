#!/bin/bash
set -euo pipefail
S="$(cd "$1" && pwd)"; O="$(mkdir -p "$2" && cd "$2" && pwd)"
cd "$S"
core=(
  --target=x86_64-pc-win32-coff -std=c17 -O2 -ffreestanding -fno-builtin
  -Wall -Wextra -Werror -Iinclude
  -DOS_SHELL_TOOLS=1 -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1
  -DOS_EARLY_ELF=1 -DOS_AHCI=0 -DOS_SHELL_INSTALLER=0 -DOS_CONFIG_DATA_IMPORT=0
)
review=(
  -DOS_INSTALLED_PAIR_REVIEW=1 -DOS_INSTALLED_PAIR_SYSTEM=1
  -DOS_INSTALLED_PAIR_ENTRY=1 -DOS_INSTALLED_PAIR_WATCH=1 -DOS_INSTALLED_PAIR_ADMISSION=1
)
# Assemble the actual driver translation unit with two trivial, local
# observation functions. Static code generation only; no driver is loaded.
cp src/arch/x86_64/virtio_blk.c "$O/unit.c"
cat >>"$O/unit.c" <<'C'
bool audit_write(void) { return request(48u, BLK_OUT, 8); }
bool audit_flush(void) { return request(0u, BLK_FLUSH, 0); }
C
for kind in installed pair-review; do
    flags=()
    if [ "$kind" = pair-review ]; then flags=("${review[@]}"); fi
    clang "${core[@]}" "${flags[@]}" -Isrc/arch/x86_64 -S -emit-llvm "$O/unit.c" -o "$O/$kind.ll"
    python3 - "$O/$kind.ll" <<'PY'
import re,sys
text=open(sys.argv[1]).read()
for name in ('audit_write','audit_flush'):
    match=re.search(r'define[^\n]*@'+name+r'\(\)[^\n]*\{\n(.*?)^}',text,re.M|re.S)
    assert match, name
    # Optimized functions have exactly one return and no call or store.
    assert [x.strip() for x in match[1].splitlines() if x.strip()]==['ret i1 false'],match[1]
print("actual driver returns false with zero transfer for BLK_OUT and FLUSH")
PY
    echo "$kind PASS"
done
for opt in OS_INSTALLED_OUTPUT OS_INSTALLED_FIRST OS_INSTALLED_AUTHORITY; do
    if clang "${core[@]}" "${review[@]}" "-D$opt=1" -fsyntax-only src/arch/x86_64/virtio_blk.c >"$O/$opt.log" 2>&1; then exit 1;fi
    grep -q 'pair preflight requires the isolated read-only observation driver' "$O/$opt.log"
    grep -q 'pair review requires its own read-only installed entry and legacy Virtio driver' "$O/$opt.log"
    sha256sum "$O/$opt.log" | awk -v label="$opt" '{ print $1"  "label".expected-refusal" }'
done
echo 'PASS 2 write/flush refusals each in 2 configurations; 3 unsupported build combinations refused'
