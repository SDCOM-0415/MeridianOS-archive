"""Private host-only exercise. No deployment CLI success, plans or programs."""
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

if not __debug__ or os.geteuid()==0 or len(sys.argv)!=3:
    raise RuntimeError("ordinary user and Python assertions required")
SRC=Path(sys.argv[1]).resolve(strict=True)
E2=Path(sys.argv[2]).resolve(strict=True)
HERE=Path(__file__).resolve().parent
BASE=SRC.parent/"base-src"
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
    subst("carrier.readback(&mut verify, &checked, home.as_deref(), entries)?;",'''let mode=exercise::FAULT.load(std::sync::atomic::Ordering::Relaxed);
            if mode==2 {exercise::short(&mut verify)?;}
            carrier.readback(&mut verify, &checked, home.as_deref(), entries)?;''')
    subst("fs::hard_link(RAW, DISK)?;",'''if mode==1 {exercise::marker(DISK)?;}
            if mode==4 {exercise::marker(&format!("{STAGE}/unrelated"))?;}
            fs::hard_link(RAW, DISK)?;''')
    subst('File::open(".")?.sync_all()?;', '''if exercise::FAULT.load(std::sync::atomic::Ordering::Relaxed)==3 {
                return Err(io::Error::other("test-only directory sync failure"));
            }
            File::open(".")?.sync_all()?;''')
    subst('    file.set_permissions(Permissions::from_mode(0o400))?;','''    let fault=exercise::FAULT.load(std::sync::atomic::Ordering::Relaxed);
    match (fault,source) {
        (5,Contents::Root(_))=>run(source,original,"debugfs",&["-w","-R","mkdir /home/unexpected"],None)?,
        (6,Contents::EmptyHome)=>run(source,original,"debugfs",&["-w","-R","mkdir /unexpected"],None)?,
        _=>(),
    }
    file.set_permissions(Permissions::from_mode(0o400))?;''')
    subst('    let mut file = File::open(path)?;','''    let uuid = if matches!(source,Contents::EmptyHome) &&
        exercise::FAULT.load(std::sync::atomic::Ordering::Relaxed)==7 { [23;16] } else {uuid};
    let mut file = File::open(path)?;''')
    pkg=out/"system_package"
    (pkg/"root_image").mkdir(parents=True)
    shutil.copyfile(HERE/"exercise.rs",pkg/"root_image/exercise.rs")
    (pkg/"root_image.rs").write_text(s+"\nmod exercise;\n")
    shutil.copyfile(d/"uefi_image.rs",pkg/"uefi_image.rs")
    # Compare the same held A inputs against the original A encoder. The
    # old host rlib is compiled separately, not imported into production.
    old=(BASE/"src/resources/uefi_image.rs").read_text()
    (pkg/"baseline.rs").write_text(old.replace("meridian_gpt_probe::","previous_gpt::"))
    b=(d/"install_bundle.rs").read_text()
    q=(d/"system_package.rs").read_text()
    # Use only the unchanged argument and UUID parser fragments.
    (out/"test.rs").write_text('#![forbid(unsafe_code)]\n'+b[b.index("fn hex<"):b.index("fn artifact(")]+
      'mod system_package {\nuse std::io;\nmod uefi_image;\nmod baseline;\n#[allow(dead_code)] mod root_image;\n'+
      q[q.index("pub(super) struct ImageRequest"):q.index("#[cfg(mrd_offline_root)]\nfn produce")]+
      '}\n')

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
    assert recovered==b"Ordinary text. No EFI loader.\n"*23
    def extract(first,after,name):
        content=raw[first*512:after*512]
        dest=wd/(path+"-"+name)
        with dest.open("xb") as f:
            f.write(content)
        dest.chmod(0o400)
        print(path,name,len(content),hashlib.sha256(content).hexdigest(),flush=True)
        return dest
    esp=extract(2048,129024,"esp.fat")
    assert hashlib.sha256(esp.read_bytes()).hexdigest()=="f8425cf069f51c7d47394d6860da164c849ac9d50150d1d7dda3cd3d4ff05205"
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
    assert raw==disk.read_bytes()
    print(path,"raw",len(raw),hashlib.sha256(raw).hexdigest(),flush=True)

def fixed(wd,cmd):
    source=wd/"fixed/uefi.raw"
    assert source.stat().st_size==201326592
    data=source.read_bytes()
    gpt(data,True)
    env=dict(os.environ,LD_LIBRARY_PATH=str(E2/"usr/lib/x86_64-linux-gnu"),MKE2FS_CONFIG=str(E2/"etc/mke2fs.conf"))
    for title,offset in (("root",129024),("home",260096)):
        part=wd/("fixed-"+title+".ext4")
        with part.open("xb") as f:
            f.write(data[offset*512:(offset+131072)*512])
        part.chmod(0o400)
        run(E2/"usr/sbin/e2fsck","-fn",part,cwd=wd,env=env)
        def debug(command):
            return run(E2/"usr/sbin/debugfs","-R",command,part,cwd=wd,env=env,capture=True)
        def names(path):
            return sorted(v[5] for line in debug("ls -p "+path).splitlines() if line.strip()
                          for v in [line.decode().split("/")] if v[5] not in [".",".."])
        if title=="root":
            paths=["/bin/mrdsh","/etc/meridian/defaults.conf","/sbin/deviced","/sbin/init","/sbin/logind",
                   "/sbin/mountd","/usr/share/meridian/LICENSE","/usr/share/meridian/MERIDIAN.RSC"]
            if cmd: paths.append("/bin/mrdargs")
            for i,path in enumerate(paths):
                assert debug("cat "+path)==f"inert text {i}\n".encode()
            assert debug("cat /usr/share/meridian/system.manifest")==b"~"*1680
            assert names("/bin")==(["mrdargs","mrdsh"] if cmd else ["mrdsh"])
            assert not names("/home") and not names("/root")
        else:
            assert not names("/")
        part.unlink()
    assert data==source.read_bytes()
    print("fixed text cmd",cmd,"raw",hashlib.sha256(data).hexdigest(),flush=True)

def largest(wd):
    disk=wd/"largest/uefi.raw"
    assert stat.S_ISREG(disk.lstat().st_mode) and disk.stat().st_size==201326592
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
    run("bash",HERE/"build-readers.sh",SRC,out)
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
        old=out/"libprevious_gpt.rlib"
        run(*rc,"--crate-type=rlib","--crate-name","previous_gpt","--cfg","mrd_offline_root",
            "src/kernel/partuuid.rs","-o",old,cwd=BASE)
        # Both versions export the same C name. Only rename it in the private baseline rlib.
        run("objcopy","--redefine-sym","os_partuuid_scan_v1=baseline_os_partuuid_scan_v1",old)
        libs+=["--extern","previous_gpt="+str(old)]
        run(*rc,"--test","--cfg","mrd_offline_root",*(["--cfg","os_installed_command"] if opt=="z" else []),
            *libs,out/"test.rs","-o",out/"test")
        run(*rc,"--extern","meridian_gpt="+str(out/"libmeridian_gpt_probe.rlib"),
            "--extern","meridian_root_probe="+str(out/"libmeridian_root_probe.rlib"),
            HERE/"scan.rs","-o",out/"scan")
        wd=out/opt
        wd.mkdir(mode=0o700)
        run(out/"test","--test-threads=1","--nocapture",cwd=wd)
        largest(wd)
        (wd/"largest/uefi.raw").unlink()
        run(out/"scan",cwd=wd)
        run(out/("gcc" if opt=="2" else "clang")/"test","--test-threads=1","--nocapture",cwd=wd)
        verify(wd,False)
        verify(wd,True)
        fixed(wd,opt=="z")
        shutil.rmtree(wd)
print("PASS host files only; actual deployment inputs never used.")
