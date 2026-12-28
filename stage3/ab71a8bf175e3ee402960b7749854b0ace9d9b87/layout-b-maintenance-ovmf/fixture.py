"""Host-only disposable B fixture. No deployment inputs. Use only in a private trusted workspace."""
from pathlib import Path
import hashlib
import os
import shutil
import uuid
import struct
import zlib
import stat
import subprocess
import sys
import tempfile

if not __debug__ or os.geteuid()==0 or len(sys.argv)!=4:
    raise RuntimeError("ordinary user and Python assertions required")
SRC=Path(sys.argv[1]).resolve(strict=True)
E2=Path(sys.argv[2]).resolve(strict=True)
HERE=Path(__file__).resolve().parent
EFI=Path(sys.argv[3])
assert EFI.is_absolute() and stat.S_ISREG(EFI.lstat().st_mode)
assert EFI.stat().st_size==476160 and EFI.stat().st_uid==os.geteuid()
PE=EFI.read_bytes()
sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha(PE)=="ae870d7945227e5274fd0744f135c4deab7c40057d23a2d8b08e30e0f36e3d98"
assert b".mrdroot" not in subprocess.check_output(["objdump","-h",EFI])
assert subprocess.check_output(["git","-C",SRC,"rev-parse","HEAD"]).strip()==b"ab71a8bf175e3ee402960b7749854b0ace9d9b87"
assert not subprocess.check_output(["git","-C",SRC,"status","--porcelain","--","src"])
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
    pkg=out/"system_package"
    (pkg/"root_image").mkdir(parents=True)
    shutil.copyfile(HERE/"fixture.rs",pkg/"root_image/exercise.rs")
    (pkg/"root_image.rs").write_text(s+"\nmod exercise;\n")
    shutil.copyfile(d/"uefi_image.rs",pkg/"uefi_image.rs")
    (pkg/"root_image/maintenance.efi").write_bytes(PE)
    b=(d/"install_bundle.rs").read_text()
    (out/"test.rs").write_text('#![forbid(unsafe_code)]\n'+b[b.index("fn hex<"):b.index("fn artifact(")]+
      'mod system_package {mod uefi_image; #[allow(dead_code)] mod root_image;}\n')

def gpt(raw, pair):
    def wire(text):
        return uuid.UUID(text).bytes_le
    sectors=393216 if pair else 262144
    assert len(raw)==sectors*512
    assert raw[440:444]==b"MRDN" and raw[510:512]==b'\x55\xaa'
    assert raw[450]==238 and struct.unpack_from("<II",raw,454)==(1,sectors-1)
    assert not any(raw[462:510])
    assert not any(raw[34*512:2048*512])
    assert not any(raw[(391168 if pair else 260096)*512:(sectors-33)*512])
    table=raw[2*512:34*512]
    assert table==raw[-33*512:-512]
    crc=zlib.crc32(table)
    sums=[]
    for lba,peer,tstart in [(1,sectors-1,2),(sectors-1,1,sectors-33)]:
        h=bytearray(raw[lba*512:(lba+1)*512])
        assert h[:8]==b"EFI PART" and not any(h[92:])
        version,size,checksum,reserved=struct.unpack_from("<IIII",h,8)
        assert (version,size,reserved)==(65536,92,0)
        assert struct.unpack_from("<QQQQ",h,24)==(lba,peer,2048,sectors-34)
        assert h[56:72]==wire("391a2b3c-2745-4162-8536-6a7b9c0def10")
        assert struct.unpack_from("<QIII",h,72)==(tstart,128,128,crc)
        h[16:20]=bytes(4)
        assert zlib.crc32(h[:92])==checksum
        sums.append(checksum)
    if not pair:
        assert sums==[0x311e1d69,0xbc9bff37] and crc==0x51b3b4db
    efi="c12a7328-f81f-11d2-ba4b-00a0c93ec93b"
    linux="0fc63daf-8483-4772-8e79-3d69d8477de4"
    rows=[(efi,"84b08f67-81fe-4e53-a829-39ae487c2de3",2048,129023,"Meridian OS"),
          (linux,"dee5084f-82f7-4e6c-89cb-e9448b14526f",129024,260095,"Meridian Root")]
    if pair:
        rows.append((linux,"93c5b324-9713-4940-a952-90a31e2b1122",260096,391167,"Meridian Home"))
    for i,(kind,ident,first,last,name) in enumerate(rows):
        slot=table[i*128:i*128+128]
        assert slot[:16]==wire(kind) and slot[16:32]==wire(ident)
        assert struct.unpack_from("<QQQ",slot,32)==(first,last,0)
        assert slot[56:]==name.encode("utf-16-le").ljust(72,b"\0")
        assert first%2048==0
    assert not any(table[len(rows)*128:])
    print(f"GPT rows={len(rows)} sectors={sectors} crc primary={sums[0]:08x} backup={sums[1]:08x} table={crc:08x}",flush=True)

def verify(wd,pair):
    path="paired" if pair else "disk"
    disk=wd/path/"uefi.raw"
    m=disk.lstat()
    assert stat.S_ISREG(m.st_mode) and stat.S_IMODE(m.st_mode)==0o400 and m.st_nlink==1
    raw=disk.read_bytes()
    gpt(raw,pair)
    image="uefi.raw@@1048576"
    names=run("mdir","-i",image,"-s","-b","::/",cwd=disk.parent,capture=True)
    assert sorted(row.rstrip("/") for row in names.decode().splitlines())==["::/EFI","::/EFI/BOOT","::/EFI/BOOT/BOOTX64.EFI"]
    recovered=run("mcopy","-i",image,"::/EFI/BOOT/BOOTX64.EFI","-",cwd=disk.parent,capture=True)
    assert recovered==PE
    print("ESP BOOTX64.EFI",len(PE),sha(PE),flush=True)
    def extract(first,after,name):
        content=raw[first*512:after*512]
        dest=wd/(path+"-"+name)
        with dest.open("xb") as f:
            f.write(content)
        dest.chmod(0o400)
        print(path,name,len(content),hashlib.sha256(content).hexdigest(),flush=True)
        return dest
    esp=extract(2048,129024,"esp.fat")
    run("fsck.fat","-n",esp.name,cwd=wd)
    esp.unlink()
    env=dict(os.environ,LD_LIBRARY_PATH=str(E2/"usr/lib/x86_64-linux-gnu"),MKE2FS_CONFIG=str(E2/"etc/mke2fs.conf"))
    def inspect(item,home):
        run(E2/"usr/sbin/e2fsck","-fn",item,cwd=wd,env=env)
        with item.open("rb") as f:
            f.seek(1024)
            sb=f.read(1024)
        fsid="c261420d-d4b4-479f-91a2-5b1aa0e65029" if home else "619dcce2-330a-4110-9d98-7f342c00d731"
        assert sb[104:120]==uuid.UUID(fsid).bytes
        assert struct.unpack_from("<II",sb)==(4096,16384)
        assert 16384-struct.unpack_from("<I",sb,12)[0]==(261 if home else 264)
        def debug(cmd):
            return run(E2/"usr/sbin/debugfs","-R",cmd,item,cwd=wd,env=env,capture=True)
        def ls(p):
            text=debug("ls -p "+p)
            return sorted((v[5],v[2],v[3],v[4]) for row in text.splitlines() if row.strip()
                          for v in [row.decode().split("/")])
        dots=[(".","040755","0","0"),("..","040755","0","0")]
        if home:
            assert ls("/")==dots
        else:
            assert debug("cat /sample.txt")==b"Meridian inert ROOT text only.\n"
            assert ls("/home")==dots
            assert [v[0] for v in ls("/root")]==[".",".."]
            assert ls("/")==dots+[("home","040755","0","0"),("root","040700","0","0"),("sample.txt","100644","0","0")]
        print(path,item.name,"HOME" if home else "ROOT","uuid, mode, owners, exact directory verified",flush=True)
    root=extract(129024,260096,"root.ext4")
    inspect(root,False)
    root.unlink()
    if pair:
        home=extract(260096,391168,"home.ext4")
        inspect(home,True)
        home.unlink()
    else:
        inspect(wd/"root/root.ext4",False)
    with disk.open("rb") as f:
        assert hashlib.file_digest(f,"sha256").hexdigest()==sha(raw)
    print(path,"raw",len(raw),hashlib.sha256(raw).hexdigest(),flush=True)

os.environ["TEST_E2"]=str(E2)
run("rustc","-V")
with tempfile.TemporaryDirectory(dir="/tmp") as temp:
    out=Path(temp)
    prepare(out)
    for opt in ("2",):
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
        wd=Path(tempfile.mkdtemp(dir="/tmp",prefix="disposable-UEFI-B-maint-only-"))
        work=wd/"paired"
        work.mkdir(mode=0o700)
        run(out/"test","--test-threads=1","--nocapture","--exact",
            "system_package::root_image::exercise::maintenance_check",cwd=work)
        verify(wd,True)
        print("PASS: disposable unsealed maintenance fixture only.",work/"uefi.raw",flush=True)
