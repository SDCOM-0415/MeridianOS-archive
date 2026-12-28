"""With the same inert ext4 bytes as host.py, compare old vs new UEFI vs dual."""
import os, subprocess as sp, sys, tempfile, hashlib
from pathlib import Path
if not __debug__ or os.geteuid()==0 or len(sys.argv)!=3: raise RuntimeError('run unprivileged on the previous synthetic sample only')
os.umask(0o077)
inert=Path(sys.argv[1]).absolute()
dual=Path(sys.argv[2]).absolute()
base='0961bfcf4b98d99277df2337fef717b9f9cd6dd7'
def digest(p):
    assert p.is_file() and not p.is_symlink()
    with p.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
assert digest(inert)=='172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082'
pe=Path.cwd()/'build/esp/EFI/BOOT/BOOTX64.EFI'
assert digest(pe)=='16ce873de64ece104d0c39ad35317af49d85285959f647f8362eae387872c6b4'
os.environ['PUBLIC_EFI']=str(pe)
s=Path('src/resources/install_bundle.rs').read_text()
s=s[s.index('fn hex<'):s.index('fn artifact(')]
fixture=Path(__file__).with_name('fixture.rs').read_text().replace('params(pair,true)','params(pair,false)').replace('assert!(carrier.dual());','').replace('p.dual=dual;','assert!(!dual);').replace('let mut p = Parameters','let p = Parameters').replace('PASS dual','PASS UEFI').replace('BIOS copies/CRC','no BIOS')
for old in (True,False):
    with tempfile.TemporaryDirectory() as work:
        t=Path(work)
        for path in ['kernel/partuuid.rs','resources/uefi_image.rs','resources/gpt_readback.rs']:
            rel='src/'+path
            (t/path).parent.mkdir(exist_ok=True)
            (t/path).write_bytes(sp.check_output(['git','show',base+':'+rel]) if old else Path(rel).read_bytes())
        test=t/'test.rs'
        test.write_text('#![forbid(unsafe_code)]\n'+s+'mod system_package { #[path="'+str(t/'resources/uefi_image.rs')+'"] mod uefi_image;\n'+fixture+'}\nfn main(){system_package::run()}\n')
        args=['rustc','--edition=2021','-Dwarnings','-Copt-level=2','-Coverflow-checks=yes','--cfg','mrd_offline_root']
        lib=t/'libmeridian_gpt_probe.rlib'
        sp.run([*args,'--crate-type=rlib','--crate-name','meridian_gpt_probe',t/'kernel/partuuid.rs','-o',lib],check=True)
        args+=['--extern','meridian_gpt_probe='+str(lib)]
        for name in ['meridian_root_probe','meridian_installed_root']:
            args+=['--extern',name+'=build/installed-root/lib'+name+'.rlib']
        sp.run([*args,test,'-o',t/'test'],check=True)
        sp.run([t/'test',inert],cwd=t,check=True)
        for name,sha in [('A.raw','08516897906fcf0696917aca9f01629387c6b73233ea596054b65048f21b5cad'),
                         ('B.raw','3ed5bd831885e1a04f282dcefa56fc91279c7b0b6c4225697fe3573784a4527d')]:
            assert digest(dual/name)==sha
            with (t/name).open('rb') as u,(dual/name).open('rb') as b:
                assert u.read(440)==bytes(440)
                b.seek(440)
                assert u.read(64*512-440)==b.read(64*512-440)
                assert u.read(32*512)==bytes(32*512)
                b.seek(96*512)
                while part:=u.read(1<<20): assert part==b.read(len(part))
                assert b.read(1)==b''
            print('base' if old else 'current',name,digest(t/name),'UEFI equal outside 0:440, LBA64..95',flush=True)
