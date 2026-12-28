"""Non-bootable host test only. All names are new files in a private directory."""
import binascii
import hashlib
import io
import os
from pathlib import Path
import stat
import struct
import subprocess
import sys
import tarfile
import tempfile
from uuid import UUID

if not __debug__ or os.geteuid() == 0 or len(sys.argv) != 3:
    raise RuntimeError("run as a regular user with assertions enabled")
E2 = Path(sys.argv[1]).resolve(strict=True)
INSPECT = Path(sys.argv[2]).resolve(strict=True)
B, COUNT, EOFF, ELEN, ROFF, RLEN = 512, 262144, 2048, 126976, 129024, 131072
DISK = UUID("391a2b3c-2745-4162-8536-6a7b9c0def10")
ESP = UUID("84b08f67-81fe-4e53-a829-39ae487c2de3")
ROOT = UUID("dee5084f-82f7-4e6c-89cb-e9448b14526f")
FS = UUID("619dcce2-330a-4110-9d98-7f342c00d731")
FAT = UUID("c12a7328-f81f-11d2-ba4b-00a0c93ec93b")
LINUX = UUID("0fc63daf-8483-4772-8e79-3d69d8477de4")
IDS = (DISK, ESP, ROOT, FS)
TEXT = b"Meridian inert ROOT text only.\n"
NOTE = b"Ordinary text. No EFI loader.\n" * 23
crc = binascii.crc32
def sha(data):
    return hashlib.sha256(data).hexdigest()

def check_file(name, size):
    m = os.lstat(name)
    assert stat.S_ISREG(m.st_mode) and m.st_uid == os.geteuid() and m.st_nlink == 1
    assert stat.S_IMODE(m.st_mode) == 0o400 and m.st_size == size
    with open(name, "rb") as f:
        assert os.path.samestat(m, os.fstat(f.fileno()))
        data = f.read(size+1)
    assert len(data) == size
    return data

def layout(sectors, start, ids):
    # Deliberately narrow profile: no native pointer truncation, no wrap.
    if not (type(sectors) is int and type(start) is int and sectors == COUNT
            and EOFF + ELEN <= start <= sectors - 33 - RLEN and start % 2048 == 0):
        raise ValueError("bad geometry")
    if len(ids) != 4 or len(set(ids)) != 4 or any(
            not isinstance(x,UUID) or x.int in (0,2**128-1) or x in (FAT,LINUX) for x in ids):
        raise ValueError("bad IDs")
    return ((EOFF, EOFF+ELEN-1), (start, start+RLEN-1))

def controls():
    assert [x for x in range(EOFF+ELEN, COUNT-32-RLEN) if not x % 2048] == [ROFF]
    rows = [(x,ROFF,IDS) for x in (0,COUNT-1,COUNT+1,2**32,2**64)]
    rows += [(COUNT,x,IDS) for x in (-1,0,129023,129025,131039,131040,131072,133120,2**32,2**64)]
    for i in range(4):
        for alt in (UUID(int=0),UUID(int=2**128-1),FAT,LINUX,*IDS[:i]):
            rows.append((COUNT,ROFF,IDS[:i]+(alt,)+IDS[i+1:]))
    for x in rows:
        try:
            layout(*x)
        except ValueError:
            continue
        raise AssertionError("accepted " + repr(x))
    print("inert profile: geometry/alias controls rejected",len(rows),flush=True)

def sparse(f, at, data):
    for pos in range(0,len(data),65536):
        chunk = data[pos:pos+65536]
        if chunk.count(0) != len(chunk):
            f.seek(at*B+pos)
            assert f.write(chunk) == len(chunk)

def finish(f):
    f.flush()
    os.fchmod(f.fileno(),0o400)
    os.fsync(f.fileno())

def esp():
    # Mirror the stage-2 geometry and two FAT copies. Unlike a boot disk
    # this file has only README.TXT and no BOOTX64.EFI.
    vol = bytearray(ELEN*B)
    b = bytearray(B)
    b[:11] = b"\xeb\x58\x90MERIDIAN"
    struct.pack_into("<HBHB",b,11,512,1,32,2)
    b[21], b[24], b[26] = 248,63,255
    struct.pack_into("<IIIIIHH",b,28,EOFF,ELEN,1024,0,2,1,6)
    b[64], b[66] = 128,41
    b[67:92] = b"MRDNNO NAME    FAT32   \xcd\x18"
    b[510:] = b"\x55\xaa"
    n = (len(NOTE)+B-1)//B
    info = bytearray(B)
    struct.pack_into("<I",info,0,0x41615252)
    struct.pack_into("<III",info,484,0x61417272,ELEN-2080-3-n,5+n)
    struct.pack_into("<I",info,508,0xaa550000)
    fat = bytearray(1024*B)
    for i in range(5+n):
        v = 0x0ffffff8 if i == 0 else (i+1 if 5 <= i < 4+n else 0x0fffffff)
        struct.pack_into("<I",fat,4*i,v)
    for off,data in ((0,b),(1,info),(6,b),(7,info),(32,fat),(1056,fat),(2083,NOTE)):
        vol[off*B:off*B+len(data)] = data
    def entry(cluster, slot, name, target, length=0):
        pos = (2078+cluster)*B+32*slot
        struct.pack_into("<11sB",vol,pos,name,32 if length else 16)
        struct.pack_into("<HH",vol,pos+16,33,33)
        struct.pack_into("<HHI",vol,pos+24,33,target,length)
    entry(2,0,b"EFI        ",3)
    for cluster in (3,4):
        entry(cluster,0,b".          ",cluster)
        entry(cluster,1,b"..         ",0 if cluster == 3 else 3)
    entry(3,2,b"BOOT       ",4)
    entry(4,2,b"README  TXT",5,len(NOTE))
    assert len(vol) == ELEN*B
    with open("sample.fat","xb") as f:
        f.truncate(ELEN*B)
        sparse(f,0,vol)
        finish(f)
    assert check_file("sample.fat",ELEN*B) == vol

def command(*args,data=b"",e2=False):
    env = dict(PATH=os.environ["PATH"], LD_LIBRARY_PATH=os.getenv("LD_LIBRARY_PATH",""),
               HOME=os.getcwd(), LC_ALL="C", TZ="UTC")
    if e2:
        env.update(MKE2FS_CONFIG=str(E2/"etc/mke2fs.conf"),
                   LD_LIBRARY_PATH=str(E2/"usr/lib/x86_64-linux-gnu"))
        args = (E2/"usr/sbin"/args[0],)+args[1:]
    p = subprocess.run(args,env=env,input=data,capture_output=True)
    if p.returncode != 0:
        print(p.stdout.decode(),p.stderr.decode(),flush=True)
        raise RuntimeError("host check failed: "+Path(args[0]).name)
    return p.stdout

def root():
    with open("sample.ext4","xb") as f:
        f.truncate(RLEN*B)
    src = io.BytesIO()
    with tarfile.open(fileobj=src,mode="w",format=tarfile.USTAR_FORMAT) as t:
        d = tarfile.TarInfo("root/")
        d.mode,d.type = 0o700,tarfile.DIRTYPE
        t.addfile(d)
        n = tarfile.TarInfo("sample.txt")
        n.mode,n.size = 0o644,len(TEXT)
        t.addfile(n,io.BytesIO(TEXT))
    command("mke2fs","-q","-t","ext4","-b","4096","-I","256","-N","4096","-E",
            "root_owner=0:0,root_perms=0755,lazy_itable_init=0,nodiscard",
            "-O","none,filetype,extent,64bit,extra_isize,metadata_csum",
            "-U",str(FS),"-d","-","sample.ext4",data=src.getvalue(),e2=True)
    for op in ("rmdir /lost+found","mkdir /home"):
        command("debugfs","-w","-R",op,"sample.ext4",e2=True)
    with open("sample.ext4","rb") as f:
        finish(f)
    print(command("e2fsck","-fn","sample.ext4",e2=True).decode().strip().splitlines()[-1])
    assert command("debugfs","-R","cat /sample.txt","sample.ext4",e2=True) == TEXT

def assemble(v,r):
    rows = layout(COUNT,ROFF,IDS)
    assert len(v) == ELEN*B and len(r) == RLEN*B and r[1128:1144] == FS.bytes
    m = bytearray(B)
    m[440:444] = b"MRDN"
    struct.pack_into("<8BII",m,446,0,0,2,0,0xee,0xfe,255,255,1,COUNT-1)
    m[510:] = b"\x55\xaa"
    table = bytearray(128*128)
    for i,(kind,ident,name) in enumerate(((FAT,ESP,"Meridian OS"), (LINUX,ROOT,"Meridian Root"))):
        struct.pack_into("<16s16sQQQ72s",table,i*128,kind.bytes_le,ident.bytes_le,
                         *rows[i],0,name.encode("utf-16le"))
    with open("sample.raw","xb") as f:
        f.truncate(COUNT*B)
        sparse(f,0,m)
        for pos,other,off in ((1,COUNT-1,2),(COUNT-1,1,COUNT-33)):
            h = bytearray(B)
            struct.pack_into("<8sIIIIQQQQ16sQIII",h,0,b"EFI PART",65536,92,0,0,
                             pos,other,EOFF,COUNT-34,DISK.bytes_le,off,128,128,crc(table))
            struct.pack_into("<I",h,16,crc(h[:92]))
            sparse(f,pos,h)
            sparse(f,off,table)
        sparse(f,EOFF,v)
        sparse(f,ROFF,r)
        finish(f)

def check(v,r):
    data = check_file("sample.raw",COUNT*B)
    def section(lba,n=1):
        return memoryview(data)[lba*B:(lba+n)*B]
    m = section(0)
    assert m[:446] == bytes(440)+b"MRDN\0\0" and m[446:454] == bytes.fromhex("00000200eefeffff")
    assert struct.unpack_from("<II",m,454) == (1,262143) and m[462:] == bytes(48)+b"\x55\xaa"
    assert not any(section(34,2014)) and not any(section(260096,2015))
    for pos,peer,offset in ((1,262143,2),(262143,1,262111)):
        h = section(pos)
        assert h[:16] == b"EFI PART\0\0\1\0\x5c\0\0\0" and not any(h[20:24]) and not any(h[92:])
        assert crc(bytes(h[:16])+bytes(4)+bytes(h[20:92])) == int.from_bytes(h[16:20],"little")
        assert struct.unpack_from("<4Q",h,24) == (pos,peer,2048,262110)
        assert UUID(bytes_le=bytes(h[56:72])) == DISK
        assert struct.unpack_from("<QII",h,72) == (offset,128,128)
        t = section(offset,32)
        assert t == section(2,32) and crc(t) == int.from_bytes(h[88:92],"little") and not any(t[256:])
        for at,name in ((0,"Meridian OS"),(128,"Meridian Root")):
            assert t[at+56:at+128] == name.encode("utf-16le").ljust(72,b"\0")
            assert not any(t[at+48:at+56])
        print(f"GPT header={pos} CRC={bytes(h[16:20])[::-1].hex()} table={offset} CRC={crc(t):08x}")
    for off,n,src in ((EOFF,ELEN,v),(ROFF,RLEN,r)):
        assert section(off,n) == src
        print("exact region",off,off+n-1,"sha256",sha(section(off,n)))
    image = "sample.raw@@1048576"
    names = command("mdir","-i",image,"-b","-s","::/").decode().splitlines()
    assert sorted(x.rstrip("/") for x in names)==["::/EFI","::/EFI/BOOT","::/EFI/BOOT/README.TXT"]
    assert command("mcopy","-i",image,"::/EFI/BOOT/README.TXT","-") == NOTE
    assert section(2048) == section(2054) and section(2049) == section(2055)
    assert section(2080,1024) == section(3104,1024)
    print(command(INSPECT).decode().strip())
    assert sha(data) == sha(check_file("sample.raw",COUNT*B))
    print("0400 single-link regular file; 134217728 bytes; sha256",sha(data),flush=True)

os.umask(0o077)
controls()
before = Path.cwd()
with tempfile.TemporaryDirectory() as td:
    os.chdir(td)
    try:
        esp()
        print(command("fsck.fat","-n","sample.fat").decode().strip())
        root()
        v = check_file("sample.fat",ELEN*B)
        r = check_file("sample.ext4",RLEN*B)
        assemble(v,r)
        try:
            assemble(v,r)
        except FileExistsError:
            pass
        else:
            raise AssertionError("replaced output")
        check(v,r)
    finally:
        os.chdir(before)
print("PASS inert test only: no loader, record, plans, devices, mount or boot.")
