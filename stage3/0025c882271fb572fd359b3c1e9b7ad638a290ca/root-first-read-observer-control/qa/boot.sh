set -eu
mkdir -p boot
p=repo/build/meridian-tools/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts/bios_image.py
nasm -f bin -Wall -Werror repo/src/boot/bios/mbr.asm -o boot/mbr.bin
python3 "$p" layout out/B/dense.efi boot/bios-kernel.inc
nasm -f bin -Wall -Werror -Iboot/ repo/src/boot/bios/stage2.asm -o boot/stage2.bin
for q in dense low; do
    python3 "$p" image "out/B/$q.efi" boot/mbr.bin boot/stage2.bin "boot/bios-B-$q.img"
    truncate -s 128M "boot/bios-B-$q.img"
done
export MTOOLS_SKIP_CHECK=1
truncate -s 64M boot/uefi-B-dense.img
mkfs.fat -F 32 boot/uefi-B-dense.img >/dev/null
mmd -i boot/uefi-B-dense.img ::/EFI ::/EFI/BOOT
mcopy -i boot/uefi-B-dense.img out/B/dense.efi ::/EFI/BOOT/BOOTX64.EFI
python3 - <<'PY'
from pathlib import Path
dense=Path('out/B/dense.efi').read_bytes()
low=Path('out/B/low.efi').read_bytes()
i=next(i for i,(a,b) in enumerate(zip(dense,low)) if a!=b)
marker=dense[i-15:i+1]
for name in ('bios','uefi'):
    high=Path(f'boot/{name}-B-dense.img').read_bytes()
    assert high.count(marker)==1
    expected=high.replace(marker, marker[:-1]+b'\0')
    f=Path(f'boot/{name}-B-low.img')
    if name=='uefi': f.write_bytes(expected)
    else: assert f.read_bytes()==expected
PY
for q in dense low; do
    mcopy -i "boot/uefi-B-$q.img" ::/EFI/BOOT/BOOTX64.EFI "boot/$q.readback.efi"
    cmp "boot/$q.readback.efi" "out/B/$q.efi"
    chmod 0400 "boot/bios-B-$q.img" "boot/uefi-B-$q.img"
done
