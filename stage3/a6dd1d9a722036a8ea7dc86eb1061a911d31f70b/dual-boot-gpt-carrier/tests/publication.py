"""Generate independent inert A/B disks in temporary directories. Never supply a plan or seal."""
import hashlib, os, subprocess, sys, tempfile
from pathlib import Path
if not __debug__ or os.geteuid()==0 or len(sys.argv)!=2:
    raise RuntimeError('ordinary user and Python assertions required; pass private Debian e2fsprogs prefix')
os.umask(0o077)
src=Path.cwd()
e2=Path(sys.argv[1]).resolve(strict=True)
here=Path(__file__).resolve().parent
def sh(p):
    with p.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
for path,pin in [
    ('usr/sbin/mke2fs','14d64b707e37214aff4568470bb4d908232370684c7eff05465d78116c2c9c67'),
    ('usr/sbin/debugfs','deb37b9515718738f369dfe0546a50a74fdd7d5837046adac272ef6a3381ccee'),
    ('usr/sbin/e2fsck','be1f2c99e0dc73640cffb549da5f3f4b15da0f89e7334c6730feb69eff784571'),
    ('etc/mke2fs.conf','c998d64f9b58c2235186f8ee75ba602d1fdb2991d94695fd687ab0e8096b6727'),
    ('usr/lib/x86_64-linux-gnu/libe2p.so.2','e436d442d0453c844163c2a5e62b67891d1ceacf19560d4d38bb3444d8099c90'),
    ('usr/lib/x86_64-linux-gnu/libext2fs.so.2','fa8293e8dfd3a3a5f699e769c60d39a723c5e9ed192e91bd3840765efd162c95'),
    ('usr/lib/x86_64-linux-gnu/libss.so.2','dfb6a1cb7aff3e210a4bcccf7a16e9fc775b5070fd467cf81c7dbb8195cb5fc2')]:
    f=e2/path
    assert f.resolve(strict=True).is_relative_to(e2) and f.is_file() and sh(f)==pin
pe=src/'build/esp/EFI/BOOT/BOOTX64.EFI'
base=src/'build/installed-root/kernel.base'
tool=src/'build/meridian-tools/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts/bios_image.py'
assert sh(tool)=='99bf82f996c3394a1efa0fef3333a21cb28c0781a139a7201cf55e0c0180976b'
assert sh(pe)=='16ce873de64ece104d0c39ad35317af49d85285959f647f8362eae387872c6b4'
assert b'.mrdroot' not in subprocess.check_output(['objdump','-h',pe])
row,=[line.split() for line in subprocess.check_output(['objdump','-h',base]).splitlines() if b'.mrdroot' in line]
assert int(row[2],16)==256 and base.read_bytes()[int(row[5],16):int(row[5],16)+512]==bytes(512)
print('unsealed slot/zero padding only; separate static template, no disk:',sh(base),flush=True)
def run(*argv,cwd=None): subprocess.run(argv,cwd=cwd,stdin=subprocess.DEVNULL,check=True)
def attach(s,start,end):
    return s[s.index(start):s.index(end)]
def adapter(s):
    # The test-only copy redirects the formatter/config to privately unpacked
    # verified, user-owned tools. Production trust checks are not tested here.
    for a,b in [
      ('format!("/usr/sbin/{name}")','format!("{}/usr/sbin/{name}", env!("TEST_E2"))'),
      ('let config = "/etc/mke2fs.conf";','let config = concat!(env!("TEST_E2"),"/etc/mke2fs.conf");'),
      ('meta.uid() == 0 && meta.mode()', 'meta.uid() == fs::metadata(".")?.uid() && meta.mode()'),
      ('.env("MKE2FS_CONFIG", config);','.env("MKE2FS_CONFIG",config).env("LD_LIBRARY_PATH",concat!(env!("TEST_E2"),"/usr/lib/x86_64-linux-gnu"));')]:
        assert s.count(a)==1
        s=s.replace(a,b)
    return s
with tempfile.TemporaryDirectory() as work:
    t=Path(work)
    (t/'zero').mkdir()
    for file,place in [(pe,t),(base,t/'zero')]:
        run('python3','-B',tool,'layout',file,place/'bios-kernel.inc')
        for part in ['mbr','stage2']:
            asm=src/'src/boot/bios'
            run('nasm','-DBOOT_GPT=1','-f','bin','-Wall','-Werror','-I'+str(asm)+'/',asm/(part+'.asm'),'-o',part+'.bin',cwd=place)
    os.environ.update(MERIDIAN_GPT_BOOT=str(t),PUBLIC_EFI=str(pe),ZERO_BASE=str(base),TEST_E2=str(e2))
    res=src/'src/resources'
    p=t/'system_package'
    p.mkdir()
    def module(body,extra):
        return body+'\n#[cfg(test)] mod cases {\n'+(here/extra).read_text()+'\n}\n'
    (p/'legacy_image.rs').write_text(module((res/'legacy_image.rs').read_text(),'bounds.rs'))
    (p/'uefi_image.rs').write_text((res/'uefi_image.rs').read_text()+'\npub(super) fn boot_check(r:&[u8],pe:&[u8],ex:(usize,usize))->bool {legacy::matches(r,pe,ex)}\n')
    (p/'root_image.rs').write_text(module(adapter((res/'root_image.rs').read_text()),'publish.rs'))
    source=attach((res/'install_bundle.rs').read_text(),'fn hex<','fn artifact(')
    fixtures=attach((here/'fixture.rs').read_text(),'use uefi_image::','pub fn run()')
    fixtures='use uefi_image::Parameters;\n'+fixtures[fixtures.index('const D:'):]
    (t/'tests.rs').write_text('#![forbid(unsafe_code)]\n'+source+
        'mod system_package {mod uefi_image; #[allow(dead_code)] mod root_image; use uefi_image::boot_check;\n'+fixtures+'}\n')
    args=['rustc','--edition=2021','-Dwarnings','-Copt-level=2','-Coverflow-checks=yes']
    libs=[]
    for name,path,flag in [('meridian_installed_root','resources/installed_root.rs','mrd_system_manifest_v1'),
                           ('meridian_root_probe','kernel/ext4_probe.rs','mrd_offline_root'),
                           ('meridian_gpt_probe','kernel/partuuid.rs','mrd_offline_root')]:
        dst=t/('lib'+name+'.rlib')
        run(*args,'--crate-type=rlib','--crate-name',name,'--cfg',flag,src/'src'/path,'-o',dst)
        libs+=['--extern',name+'='+str(dst)]
    run(*args,*libs,'--cfg','mrd_offline_root','--cfg','mrd_offline_dual','--test',t/'tests.rs','-o',t/'test')
    for test in ['bounds','stale']:
        with tempfile.TemporaryDirectory(dir=t) as isolated:
            run(t/'test','--test-threads=1','--nocapture','::'+test,cwd=isolated)
    for pair,dual in [('A','0'),('B','0'),('A','1'),('B','1')]:
        os.environ.update(PAIR=pair,DUAL=dual)
        with tempfile.TemporaryDirectory(dir=t) as workdir:
            d=Path(workdir)
            run(t/'test','--test-threads=1','--nocapture','::publish',cwd=d)
            disk=d/('dual.raw' if dual=='1' else 'uefi.raw')
            recovered=subprocess.check_output(['mcopy','-i',str(disk)+'@@1048576','::/EFI/BOOT/BOOTX64.EFI','-'],stdin=subprocess.DEVNULL)
            assert recovered==pe.read_bytes()
            print(pair,disk.name,disk.stat().st_size,sh(disk),'mcopy identical',flush=True)
