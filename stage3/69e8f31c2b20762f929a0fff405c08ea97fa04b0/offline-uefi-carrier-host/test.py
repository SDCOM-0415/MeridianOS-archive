"""Private host-only exercise. No deployment CLI success, plans or programs."""
from pathlib import Path
import hashlib
import os
import shutil
import stat
import subprocess
import sys
import tempfile

if not __debug__ or os.geteuid()==0 or len(sys.argv)!=3:
    raise RuntimeError("ordinary user and Python assertions required")
SRC=Path(sys.argv[1]).resolve(strict=True)
E2=Path(sys.argv[2]).resolve(strict=True)
HERE=Path(__file__).resolve().parent
os.umask(0o077)
os.environ["LC_ALL"]="C"

def run(*cmd,cwd=SRC,env=None,capture=False):
    r=subprocess.run(cmd,cwd=cwd,env=env,check=True,stdin=subprocess.DEVNULL,
                     stdout=subprocess.PIPE if capture else None)
    return r.stdout

def prepare(out):
    # Only this test copy redirects the root-owned formatter installation
    # check to a verified, user-owned Debian unpacking and its private libs.
    # The candidate's CLI, PE, plan, tree and checksum paths do not run.
    d=SRC/"src/resources"
    s=(d/"root_image.rs").read_text()
    def subst(a,b):
        nonlocal s
        assert s.count(a)==1,a
        s=s.replace(a,b)
    subst('format!("/usr/sbin/{name}")','format!("{}/usr/sbin/{name}", env!("TEST_E2"))')
    subst('let config = "/etc/mke2fs.conf";','let config = concat!(env!("TEST_E2"),"/etc/mke2fs.conf");')
    subst("meta.uid() == 0 && meta.mode()", 'meta.uid() == fs::metadata(".")?.uid() && meta.mode()')
    subst('.env("MKE2FS_CONFIG", config);','.env("MKE2FS_CONFIG",config).env("LD_LIBRARY_PATH",concat!(env!("TEST_E2"),"/usr/lib/x86_64-linux-gnu"));')
    # Controlled failures: no other process, device or data affected.
    subst("carrier.readback(&mut verify, &checked, entries)?;",'''let mode=exercise::FAULT.load(std::sync::atomic::Ordering::Relaxed);
            if mode==2 {exercise::short(&mut verify)?;}
            carrier.readback(&mut verify, &checked, entries)?;''')
    subst("fs::hard_link(RAW, DISK)?;",'''if mode==1 {fs::write(DISK,b"preserve")?;}
            if mode==4 {fs::write(format!("{STAGE}/unrelated"),b"preserve")?;}
            fs::hard_link(RAW, DISK)?;''')
    subst('File::open(".")?.sync_all()?;', '''if exercise::FAULT.load(std::sync::atomic::Ordering::Relaxed)==3 {
                return Err(io::Error::other("test-only directory sync failure"));
            }
            File::open(".")?.sync_all()?;''')
    pkg=out/"system_package"
    (pkg/"root_image").mkdir(parents=True)
    shutil.copyfile(HERE/"exercise.rs",pkg/"root_image/exercise.rs")
    (pkg/"root_image.rs").write_text(s+"\nmod exercise;\n")
    shutil.copyfile(d/"uefi_image.rs",pkg/"uefi_image.rs")
    b=(d/"install_bundle.rs").read_text()
    q=(d/"system_package.rs").read_text()
    # Use only the unchanged argument and UUID parser fragments.
    (out/"test.rs").write_text('#![forbid(unsafe_code)]\n'+b[b.index("fn hex<"):b.index("fn artifact(")]+
      'mod system_package {\nuse std::io;\nmod uefi_image;\n#[allow(dead_code)] mod root_image;\n'+
      q[q.index("pub(super) struct ImageRequest"):q.index("#[cfg(mrd_offline_root)]\nfn produce")]+
      '}\n')

def verify(wd):
    disk=wd/"disk/uefi.raw"
    assert stat.S_ISREG(disk.lstat().st_mode) and disk.stat().st_size==134217728
    raw=disk.read_bytes()
    assert not any(raw[34*512:2048*512]) and not any(raw[260096*512:262111*512])
    assert raw[2*512:34*512]==raw[262111*512:262143*512]
    assert raw[512+16:512+20].hex()=="691d1e31" and raw[-496:-492].hex()=="37ff9bbc"
    assert raw[512+88:512+92].hex()=="dbb4b351"
    image="uefi.raw@@1048576"
    names=run("mdir","-i",image,"-s","-b","::/",cwd=disk.parent,capture=True)
    assert sorted(row.rstrip("/") for row in names.decode().splitlines())==["::/EFI","::/EFI/BOOT","::/EFI/BOOT/BOOTX64.EFI"]
    recovered=run("mcopy","-i",image,"::/EFI/BOOT/BOOTX64.EFI","-",cwd=disk.parent,capture=True)
    assert recovered==b"Ordinary text. No EFI loader.\n"*23
    esp=wd/"sample.fat"
    with esp.open("xb") as f: f.write(raw[2048*512:129024*512])
    esp.chmod(0o400)
    run("fsck.fat","-n","sample.fat",cwd=wd)
    env=dict(os.environ,LD_LIBRARY_PATH=str(E2/"usr/lib/x86_64-linux-gnu"),MKE2FS_CONFIG=str(E2/"etc/mke2fs.conf"))
    root=wd/"sample.ext4"
    with root.open("xb") as f: f.write(raw[129024*512:260096*512])
    root.chmod(0o400)
    for path in ("sample.ext4","root/root.ext4"):
        run(E2/"usr/sbin/e2fsck","-fn",path,cwd=wd,env=env)
        assert run(E2/"usr/sbin/debugfs","-R","cat /sample.txt",path,cwd=wd,env=env,capture=True)==b"Meridian inert ROOT text only.\n"
    assert raw==disk.read_bytes()
    for name,buf in (("esp",esp.read_bytes()),("root",root.read_bytes()),("raw",raw)):
        print(name,len(buf),hashlib.sha256(buf).hexdigest(),flush=True)

def largest(wd):
    disk=wd/"largest/uefi.raw"
    assert stat.S_ISREG(disk.lstat().st_mode) and disk.stat().st_size==134217728
    data=run("mcopy","-i","uefi.raw@@1048576","::/EFI/BOOT/BOOTX64.EFI","-",cwd=disk.parent,capture=True)
    assert len(data)==33554432 and data.count(b't')==33554432
    with disk.open("rb") as f:
        f.seek((2048+32)*512)
        fat=f.read(1024*512)
        assert len(fat)==1024*512 and fat==f.read(1024*512)
        value=lambda n:int.from_bytes(fat[n*4:n*4+4],"little")
        assert all(value(i)==i+1 for i in range(5,65540))
        assert value(65540)==0x0fffffff and value(65541)==0
        f.seek(2049*512+488)
        assert int.from_bytes(f.read(4),"little")==124896-65536-3
        assert int.from_bytes(f.read(4),"little")==65541
    print("mtools maximum text and FAT[5..65540] confirmed",hashlib.sha256(data).hexdigest(),flush=True)

os.environ["TEST_E2"]=str(E2)
run("rustc","-V")
with tempfile.TemporaryDirectory() as temp:
    out=Path(temp)
    prepare(out)
    for opt in ("2","z"):
        print("optimization",opt,flush=True)
        rc=["rustc","--edition=2021","-D","warnings","-C","overflow-checks=yes","-C","opt-level="+opt]
        libs=[]
        for name,src,flag in [("meridian_installed_root","resources/installed_root.rs","mrd_system_manifest_v1"),
                             ("meridian_root_probe","kernel/ext4_probe.rs","mrd_offline_root"),
                             ("meridian_gpt_probe","kernel/partuuid.rs","mrd_offline_root")]:
            dest=out/("lib"+name+".rlib")
            run(*rc,"--crate-type=rlib","--crate-name",name,"--cfg",flag,"src/"+src,"-o",dest)
            libs+=["--extern",name+"="+str(dest)]
        run(*rc,"--test","--cfg","mrd_offline_root",*libs,out/"test.rs","-o",out/"test")
        wd=out/opt
        wd.mkdir(mode=0o700)
        run(out/"test","--test-threads=1","--nocapture",cwd=wd)
        verify(wd)
        largest(wd)
print("PASS host files only; actual deployment inputs never used.")
