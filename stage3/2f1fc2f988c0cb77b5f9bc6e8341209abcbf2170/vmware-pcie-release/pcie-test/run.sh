#!/bin/sh
# Usage: sh run.sh /path/to/MeridianOS [fixed|before]
set -eu
H=$(cd "$(dirname "$0")" && pwd)
cd "$1"
mode=${2:-fixed}
case "$mode" in
    before) old=-DEXPECT_OLD ;;
    fixed) old= ;;
    *) exit 2 ;;
esac
t=$(mktemp -d)
trap 'rm -f "$t/pcie.c" "$t/vmware.h" "$t/host" "$t/pcie.obj"; rmdir "$t"' EXIT
# Isolate CPUID selection in a throwaway header, not the production tree.
cp src/arch/x86_64/pcie.c "$t/"
python3 - "$t/vmware.h" <<'PY'
import sys
from pathlib import Path
s=Path("src/arch/x86_64/vmware.h").read_text()
start=s.index("static inline bool vmware_guest(void) {")
end=s.index("\n}",start)+2
Path(sys.argv[1]).write_text(s[:start]+"static inline bool vmware_guest(void) { return guest; }"+s[end:])
PY
sha256sum src/arch/x86_64/pcie.c src/arch/x86_64/pci_caps.c src/arch/x86_64/vmware.h
for cc in gcc clang; do
    "$cc" --version | head -n 1
    case "$cc" in
        gcc) opts='-O2 -fsanitize=undefined -fno-sanitize-recover=all' ;;
        clang) opts='-Oz' ;;
    esac
    "$cc" $opts $old -std=c17 -Wall -Wextra -Werror -DOS_AHCI=1 -DOS_EDU_MSI=0 -DOS_RP_MSIX=0 \
        -I"$t" -Iinclude -Isrc/arch/x86_64 "$H/pcie_guard.c" src/arch/x86_64/pci_caps.c -o "$t/host"
    "$t/host"
done
# Cross-compile the original unmodified TU (including its CPUID and real MMIO helpers).
for opt in -O2 -Oz; do
    for ahci in 0 1; do
        for msi in 0 1; do
            clang --target=x86_64-pc-win32-coff "$opt" -std=c17 -ffreestanding -fno-builtin -Wall \
                -Wextra -Werror -Iinclude -DOS_AHCI="$ahci" -DOS_EDU_MSI="$msi" -DOS_RP_MSIX="$msi" \
                -c src/arch/x86_64/pcie.c -o "$t/pcie.obj"
        done
    done
done
echo "PASS $mode freestanding COFF: O2/Oz x AHCI=0/1 x EDU_MSI+RP_MSIX=0/1 (8 compiles)"
