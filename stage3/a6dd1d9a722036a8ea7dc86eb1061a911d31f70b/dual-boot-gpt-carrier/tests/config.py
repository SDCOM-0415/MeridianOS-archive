"""Cross-check existing profiles against the prior source; no QEMU."""
import hashlib, os, subprocess as sp, sys, tempfile
from pathlib import Path
if not __debug__ or os.geteuid()==0: raise RuntimeError('ordinary user and Python checks required')
os.umask(0o077)
base='5e58bc325d3d22867be6beae82a3f5c03086d634'
src=Path.cwd()
asm=Path('src/boot/bios')
tools=src/'build/meridian-tools/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts/bios_image.py'
assert hashlib.sha256(tools.read_bytes()).hexdigest()=='99bf82f996c3394a1efa0fef3333a21cb28c0781a139a7201cf55e0c0180976b'
sp.run(['make','tools'],check=True)
def assemble(folder,part,flags,bad=False):
    path=folder/asm
    name=folder/'image'
    args=['nasm','-f','bin','-Wall','-Werror','-I'+str(path)+'/',*[f'-D{x}' for x in flags],path/(part+'.asm'),'-o',name]
    run=sp.run(args,cwd=folder,stdin=sp.DEVNULL,stderr=sp.PIPE)
    if bad:
        assert run.returncode!=0 and b'error:' in run.stderr,run.stderr
        return
    assert run.returncode==0,run.stderr
    return name.read_bytes()
with tempfile.TemporaryDirectory() as tmp:
    d=Path(tmp)
    old=d/'before'
    new=d/'after'
    for root in old,new:
        (root/asm).mkdir(parents=True)
        for n in ['mbr.asm','stage2.asm','live_data.inc','gpt.inc']:
            path=asm/n
            if root==old and n=='gpt.inc': continue
            data=sp.check_output(['git','show',base+':'+str(path)]) if root==old else path.read_bytes()
            (root/path).write_bytes(data)
        sp.run(['python3','-B',tools,'layout',src/'build/esp/EFI/BOOT/BOOTX64.EFI',root/'bios-kernel.inc'],check=True)
    live=['MRD_LIVE_BOUNCE=65536','MRD_DATA_BYTES=23040']
    profiles={'mbr':[[],['BOOT_CD=1'],['BOOT_USB=1','USB_ESP_LBA=2048','USB_ESP_SECTORS=129024'],['UPGRADE_STAGE=128'],['UPGRADE_STAGE=160']],
        'stage2':[[],['BOOT_CD=1'],['INSTALL_LBA=4131'],['INSTALL_LBA=8222'],['INSTALL_LBA=10270'],
          ['BOOT_CD=1',*live],['MRD_USB_BASE=2048','MRD_USB_SECTORS=129024',*live]]}
    for part,cases in profiles.items():
        for flags in cases:
            raw=assemble(new,part,flags)
            assert raw==assemble(old,part,flags)
            print(part,flags,'identical',len(raw),hashlib.sha256(raw).hexdigest())
        for conflict in ['BOOT_CD=1','BOOT_USB=1','UPGRADE_STAGE=128','INSTALL_LBA=4131','MRD_DATA_BYTES=23040']:
            assemble(new,part,['BOOT_GPT=1',conflict],bad=True)
        for value in ['0','2']:
            assemble(new,part,['BOOT_GPT='+value],bad=True)
        raw=assemble(new,part,['BOOT_GPT=1'])
        assert len(raw)==(440 if part=='mbr' else 16384)
        print('GPT',part,len(raw),hashlib.sha256(raw).hexdigest(),'7 incompatible variants rejected')
    layout=new/'bios-kernel.inc'
    template=layout.read_text()
    line=next(x for x in template.splitlines() if x.startswith('%define KERNEL_SECTORS '))
    # NASM-only guard checks; never place a boundary placeholder on disk.
    for n in [0,1,2015,2016,2048]:
        layout.write_text(template.replace(line,'%define KERNEL_SECTORS '+str(n)))
        assemble(new,'stage2',['BOOT_GPT=1'],bad=(n not in [1,2015]))
    print('PASS compiler sector guard: 1/2015 accepted, 0/2016/2048 rejected')
