"""Non-bootable local test data only. No deployment PE, real accounts or signing."""
import hashlib,uuid,zlib,os,io,struct,tarfile,subprocess,sys
from pathlib import Path as P
D=P(__file__).resolve().parents[1]
T=D/'tools/local'
os.environ.update(E2FSPROGS_FAKE_TIME='1798050328',MKE2FS_CONFIG=str(T/'etc/mke2fs.conf'),
                  LD_LIBRARY_PATH=str(T/'usr/lib/x86_64-linux-gnu'),TZ='UTC',LC_ALL='C')
os.umask(0o077)
pack=struct.pack
sha=lambda b: hashlib.sha256(b).digest()
guid=uuid.UUID
item=lambda b: pack('<Q32s',len(b),sha(b))
ns=guid('5b226560-6656-4009-81d3-b3eac807831f')
uid=lambda s: uuid.uuid5(ns,'Meridian host-only test:'+s)
kind=guid('0fc63daf-8483-4772-8e79-3d69d8477de4').bytes_le
names=['mrdsh','deviced','init','logind','mountd']
programs={n:P('build/native-'+n+'/'+n).read_bytes() for n in names}
pins=[sha(programs[n]) for n in names]
assert len(set(pins))==5 and all(v.startswith(b'\x7fELF') for v in programs.values())
files={'bin/mrdsh':(0o555,programs['mrdsh']),'etc/meridian/defaults.conf':(0o644,P('src/resources/defaults.conf').read_bytes())}
files.update({'sbin/'+n:(0o555,programs[n]) for n in names[1:]})
files['usr/share/meridian/LICENSE']=(0o444,P('LICENSE').read_bytes())
files['usr/share/meridian/MERIDIAN.RSC']=(0o444,b'Host test only. This is NOT a live image.\n'*926)
entries={k:(0o755,None) for k in ['','bin','etc','etc/meridian','sbin','usr','usr/share','usr/share/meridian']}
entries.update(files)
fake=item(b'NOT-A-PE-TEST-ONLY')+item(b'NOT-EARLY-TEST-ONLY')
manifest=pack('<8sHHHBB48s',b'MRDSYS',1,96,16,3,0,b'dev')+fake
for name,(mode,data) in sorted(entries.items()):
    ix=list(files).index(name)+1 if data is not None else 0
    manifest+=pack('<BBHIII40s40s',2 if ix else 1,ix,mode,0,0,0,item(data) if ix else b'',('/'+name).encode())
assert len(manifest)==1680
entries['usr/share/meridian/system.manifest']=(0o444,manifest)
entries.update({'root':(0o700,None),'home':(0o755,None)})
def fs(path,label,tree):
    stream=io.BytesIO()
    with tarfile.open(fileobj=stream,mode='w',format=tarfile.USTAR_FORMAT) as f:
        for name,(mode,data) in sorted(tree.items()):
            if not name: continue
            e=tarfile.TarInfo(name)
            e.mode=mode;e.uid=e.gid=0;e.uname=e.gname='root';e.mtime=1798050328
            if data is None: e.type=tarfile.DIRTYPE;f.addfile(e)
            else: e.size=len(data);f.addfile(e,io.BytesIO(data))
    with path.open('xb') as f: f.truncate(8<<20)
    c=[T/'usr/sbin/mke2fs','-q','-t','ext4','-b','4096','-I','256','-N','256',
       '-O','none,filetype,extent,64bit,extra_isize,metadata_csum',
       '-E','lazy_itable_init=0,root_owner=0:0,hash_seed='+str(uid(label+'hostseed')),
       '-U',str(uid(label+'fs')),'-d','-',path]
    subprocess.run(c,check=True,input=stream.getvalue())
    path.chmod(0o400)
    subprocess.run([T/'usr/sbin/e2fsck','-fn',path],check=True)
    return path.read_bytes()
def cbytes(b):return '{'+','.join(map(str,b))+'}'
for l in ('A','B'):
    d=D/sys.argv[1]/l
    d.mkdir(mode=0o700,parents=True,exist_ok=False)
    vols=[(2048,'root',entries)]
    if l=='B':vols.append((20480,'home',{'hello':(0o444,b'Test only.\n')}))
    rec=pack('<8sHHHBBB7x48s',b'MRDROOT',1,256,0x8664,1,len(vols),3,b'dev')+fake+item(manifest)
    rec+=b''.join(uid(label+'part').bytes+uid(label+'fs').bytes for _,label,_ in vols)
    rec=rec.ljust(256,b'\0')
    assert len(rec)==256
    (d/'host_fixture.c').write_text('#include <stdint.h>\nconst uint8_t os_installed_root_slot_v1[256]='+cbytes(rec)+';\nconst uint8_t os_installed_policy_pins_v1[5][32]={'+','.join(map(cbytes,pins))+'};\n')
    n=131072
    part=bytearray(16384)
    with (d/'disk.img').open('xb') as f:
        f.truncate(n*512)
        f.seek(446);f.write(pack('<8BII',0,0,2,0,238,255,255,255,1,n-1))
        f.seek(510);f.write(b'\x55\xaa')
        for i,(start,label,tree) in enumerate(vols):
            raw=fs(d/(label+'.fs'),label,tree)
            struct.pack_into('<16s16sQQQ',part,i*128,kind,uid(label+'part').bytes_le,start,start+16384-1,0)
            f.seek(start*512);f.write(raw)
        for here,other,p in [(1,n-1,2),(n-1,1,n-33)]:
            h=bytearray(pack('<8sIIIIQQQQ16sQIII',b'EFI PART',65536,92,0,0,here,other,2048,n-34,uid('disk').bytes_le,p,128,128,zlib.crc32(part)))
            struct.pack_into('<I',h,16,zlib.crc32(h))
            f.seek(here*512);f.write(h);f.seek(p*512);f.write(part)
    (d/'disk.img').chmod(0o400)
    print('fixture',l,'image',sha((d/'disk.img').read_bytes()).hex(),'manifest',sha(manifest).hex(),'test_header',sha(rec).hex(),flush=True)
