"""Maintenance-only test for a fresh synthetic layout B file."""
import hashlib
import re
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import qemu

disk = Path(sys.argv[1])
expected, esp, root, home, root_fs, home_fs = sys.argv[2:]
assert disk.absolute() == disk.resolve(strict=True)
m=disk.lstat()
assert stat.S_ISREG(m.st_mode) and m.st_nlink == 1 and stat.S_IMODE(m.st_mode) in (0o400,0o444)
assert m.st_size == 201326592
assert all(re.fullmatch(r'[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}', k) for k in (esp,root,home,root_fs,home_fs))
assert len({esp,root,home,root_fs,home_fs}) == 5
def digest(path):
    with path.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
assert digest(disk) == expected

code, varsource=qemu.ovmf_files()
out=Path.cwd()
for n in (1,2):
    with tempfile.TemporaryDirectory(prefix="mrd-b-ovmf-") as t:
        nvram=Path(t)/'vars.fd'
        shutil.copyfile(varsource,nvram)
        assert digest(nvram)==digest(varsource)
        serial=out/f'cold{n}-serial.log'
        kernel=out/f'cold{n}-firmware.log'
        cmd=[
          'qemu-system-x86_64','-machine','q35,accel=tcg','-m','256M','-smp','1',
          '-drive',f'if=pflash,format=raw,unit=0,readonly=on,file={code}',
          '-drive',f'if=pflash,format=raw,unit=1,file={nvram}',
          '-drive',f'if=none,id=carrier,format=raw,readonly=on,file={disk}',
          '-device','virtio-blk-pci,drive=carrier,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0',
          '-nic','none','-monitor','none','-display','none','-S','-qmp','stdio',
          '-serial',f'file:{serial}','-serial',f'file:{kernel}']
        with (out/f'cold{n}-qmp.log').open('w') as trace, (out/f'cold{n}-stderr.log').open('wb') as err, subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err) as guest:
            try:
                q=qemu.QMP(guest,trace)
                assert 'QMP' in q.read()
                qemu.qmp_command(q,'qmp_capabilities')
                assert not qemu.qmp_command(q,'query-kvm')['enabled']
                attached={v['inserted']['file']:v['inserted']['ro'] for v in qemu.qmp_command(q,'query-block') if v.get('inserted')}
                assert attached=={str(code):True,str(nvram):False,str(disk):True},attached
                def pci(devs):
                    for device in devs:
                        ids=device.get('id',{})
                        if ids.get('vendor')==0x1af4 and ids.get('device')==0x1001:
                            yield device['bus'],device['slot'],device['function']
                        yield from pci(device.get('pci_bridge',{}).get('devices',[]))
                found=list(pci([d for b in qemu.qmp_command(q,'query-pci') for d in b['devices']]))
                assert len(found)==1 and found[0][0]==0,found
                _,slot,f=found[0]
                path=f'PciRoot(0x0)/Pci(0x{slot:X},0x{f:X})'
                qemu.qmp_command(q,'cont')
                # No guest input before independent firmware auto boot and maintenance prompt.
                step=qemu.expect(serial,guest,r'TTY1 OS:/> ',timeout=60)[0]
                qemu.expect(kernel,guest,r'BdsDxe: starting Boot[0-9A-Fa-f]{4}.* from ' + re.escape(path),timeout=3)
                def shell(text,*patterns):
                    global step
                    for ch in text:
                        qemu.press(q,{' ':'spc','-':'minus'}.get(ch,ch))
                    qemu.press(q,'ret')
                    old=step
                    step=qemu.expect(serial,guest,r'TTY1 OS:/> ',after=old,timeout=16)[0]
                    actual=serial.read_text(errors='replace')[old:step]
                    for pattern in patterns:
                        assert re.search(pattern,actual), (text,actual,pattern)
                    print(f'OVMF cold {n}: {text} OK\n{actual}',flush=True)
                shell('disk partuuid',r'GPT: read-only disks=1 partitions=3 shown=3',
                      rf'PARTUUID={esp} first=2048 sectors=126976',
                      rf'PARTUUID={root} first=129024 sectors=131072',
                      rf'PARTUUID={home} first=260096 sectors=131072')
                shell('disk ext4 '+root,rf'ext4: read-only UUID={root_fs} blocks=16384 bs=4096',
                      r'root inode=2 uid=0 gid=0 mode=0755')
                shell('disk ext4 '+home,r'ext4: invalid metadata\.')
                shell('disk partuuid '+home_fs,r'GPT: PARTUUID not found\.')
                qemu.qmp_command(q,'screendump',{'filename':str(out/f'cold{n}.ppm')})
                print(f'OVMF cold {n}: TCG / PCI {path} / maintenance-only PASS',flush=True)
            finally:
                guest.terminate()
                try: guest.wait(timeout=5)
                except subprocess.TimeoutExpired: guest.kill(); guest.wait(timeout=5)
    assert digest(disk)==expected
