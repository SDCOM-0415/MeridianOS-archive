"""Use the prior PUBLIC inert B fixture solely as a source of two offline ext4 volumes."""
import hashlib, os, stat, struct, subprocess, sys, tempfile, zlib
from pathlib import Path
if not __debug__ or os.geteuid()==0 or len(sys.argv)!=4: raise RuntimeError('ordinary user and Python checks required')
os.umask(0o077)
src=Path(sys.argv[1]).resolve(strict=True)
inert=Path(sys.argv[2]).absolute()
out=Path(sys.argv[3]).absolute()
assert stat.S_ISREG(inert.lstat().st_mode) and inert.stat().st_size==201326592
assert stat.S_ISDIR(out.lstat().st_mode) and out.stat().st_uid==os.geteuid() and stat.S_IMODE(out.stat().st_mode)==0o700
assert not list(out.iterdir())
def sha(p):
    with p.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
assert sha(inert)=='172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082'
pe=src/'build/esp/EFI/BOOT/BOOTX64.EFI'
assert stat.S_ISREG(pe.lstat().st_mode) and pe.stat().st_size==476672
assert sha(pe)=='16ce873de64ece104d0c39ad35317af49d85285959f647f8362eae387872c6b4'
assert b'.mrdroot' not in subprocess.check_output(['objdump','-h',pe])
bios=src/'build/meridian-tools/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts/bios_image.py'
assert sha(bios)=='99bf82f996c3394a1efa0fef3333a21cb28c0781a139a7201cf55e0c0180976b'
def run(*args,cwd=None):
    subprocess.run(args,cwd=cwd,stdin=subprocess.DEVNULL,check=True)
def assemble(t):
    run('python3','-B',bios,'layout',pe,t/'bios-kernel.inc')
    for part in ['mbr','stage2']:
        asm=src/'src/boot/bios'
        run('nasm','-DBOOT_GPT=1','-f','bin','-Wall','-Werror','-I'+str(asm)+'/',asm/(part+'.asm'),'-o',part+'.bin',cwd=t)
        print('template',part,sha(t/(part+'.bin')),flush=True)
with tempfile.TemporaryDirectory() as tmp:
    t=Path(tmp)
    assemble(t)
    resources=src/'src/resources'
    s=(resources/'install_bundle.rs').read_text()
    fixture=(Path(__file__).parent/'fixture.rs').read_text()
    (t/'fixture-main.rs').write_text('#![forbid(unsafe_code)]\n'+s[s.index('fn hex<'):s.index('fn artifact(')]+
        'mod system_package { #[path="'+str(resources/'uefi_image.rs')+'"] mod uefi_image;\n'+fixture+'}\nfn main(){system_package::run()}\n')
    os.environ.update(MERIDIAN_GPT_BOOT=str(t),PUBLIC_EFI=str(pe))
    args=['rustc','--edition=2021','-Dwarnings','-Copt-level=2','-Coverflow-checks=yes']
    libs=[]
    for name,path,flag in [('meridian_installed_root','resources/installed_root.rs','mrd_system_manifest_v1'),
                           ('meridian_root_probe','kernel/ext4_probe.rs','mrd_offline_root'),
                           ('meridian_gpt_probe','kernel/partuuid.rs','mrd_offline_root')]:
        dst=t/('lib'+name+'.rlib')
        run(*args,'--crate-type=rlib','--crate-name',name,'--cfg',flag,src/'src'/path,'-o',dst)
        libs+=['--extern',name+'='+str(dst)]
    run(*args,*libs,'--cfg','mrd_offline_root','--cfg','mrd_offline_dual',t/'fixture-main.rs','-o',t/'fixture')
    run(t/'fixture',inert,cwd=out)
for name in ['A.raw','B.raw']:
    disk=out/name
    print(name,sha(disk),flush=True)
    with disk.open('rb') as f:
        pre=f.read(2048*512)
        assert not any(pre[34*512:64*512]) and not any(pre[96*512:])
        assert pre[440:444]==b'MRDN' and pre[446]==0 and pre[450]==0xee and not any(pre[462:510])
        assert pre[424:440]==struct.pack('<BBHHHQ',16,0,32,0,0x800,64)
        stage=pre[64*512:96*512]
        assert struct.unpack_from('<I',pre,420)[0]==zlib.crc32(stage)
        pkt,counter,lo,hi,size,entry,crc=struct.unpack_from('<4H3I',stage,len(stage)-20)
        assert stage[pkt:pkt+16]==struct.pack('<BBHHHQ',16,0,1,0,0x1000,4131)
        sectors=struct.unpack_from('<H',stage,counter)[0]
        f.seek(4131*512)
        body=f.read(sectors*512)
        assert len(body)==sectors*512 and body==pe.read_bytes() and zlib.crc32(body)==crc
        recovered=subprocess.check_output(['mcopy','-i',str(disk)+'@@1048576','::/EFI/BOOT/BOOTX64.EFI','-'],stdin=subprocess.DEVNULL)
        assert recovered==body
        print(f"PASS EDD+FAT32 same PE sectors={sectors} entry={entry:#x} copies={(hi-lo)//17} stage={zlib.crc32(stage):08x} pe={crc:08x}",flush=True)
