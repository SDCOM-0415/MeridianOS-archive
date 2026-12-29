"""Non-bootable host fixtures. No firmware, deployment signature or installed files."""
import os,struct,subprocess,sys,uuid,zlib
from pathlib import Path
where=Path(sys.argv[1])
where.mkdir(mode=0o700,exist_ok=False)
os.chdir(where)
sectors=131072
for name,fs in [('root',0x21),('home',0x22)]:
    with open(name,'xb') as f: f.truncate(sectors*512)
    subprocess.run(['mke2fs','-q','-t','ext4','-b','4096','-I','256','-N','4096',
        '-E','root_owner=0:0,root_perms=0755,lazy_itable_init=0,nodiscard',
        '-O','none,filetype,extent,64bit,extra_isize,metadata_csum',
        '-U',str(uuid.UUID(bytes=bytes([fs])*16)),name],check=True)
    actions=['rmdir /lost+found']
    if name=='root': actions+=['mkdir /home','mkdir /root','set_inode_field /root mode 040700']
    for arg in actions: subprocess.run(['debugfs','-w','-R',arg,name],check=True)
    subprocess.run(['e2fsck','-fn',name],check=True)
    with open(name,'rb') as f:
        f.seek(8192); bits=f.read(4096)
        alloc=[i for i in range(sectors//8) if bits[i//8]>>(i%8)&1]
        print(name,'allocated',len(alloc),'tail',alloc[-8:])
# GPT only: MBR has a protective partition and no executable bootstrap.
for volumes in [1,2]:
    size=2048+volumes*sectors+2048
    last=size-1
    mbr=bytearray(512)
    mbr[447:454]=bytes.fromhex('000200eeffffff')
    struct.pack_into('<II',mbr,454,1,last)
    mbr[510:]=b'\x55\xaa'
    gpt=bytearray(16384)
    for i in range(volumes):
        lo=2048+i*sectors
        struct.pack_into('<16s16sQQ',gpt,i*128,uuid.UUID('0fc63daf-8483-4772-8e79-3d69d8477de4').bytes_le,
                         bytes([0x11+i])*16,lo,lo+sectors-1)
    def header(here,peer,table):
        h=bytearray(512)
        struct.pack_into('<8sIIIIQQQQ16sQIII',h,0,b'EFI PART',65536,92,0,0,here,peer,34,last-33,
                         b'\x31'*16,table,128,128,zlib.crc32(gpt))
        struct.pack_into('<I',h,16,zlib.crc32(h[:92]))
        return h
    with open(f'disk{volumes}','xb') as f:
        f.truncate(size*512); f.write(mbr); f.write(header(1,last,2)); f.write(gpt)
        for i,name in enumerate(['root','home'][:volumes]):
            f.seek((2048+i*sectors)*512)
            with open(name,'rb') as volume: f.write(volume.read(4096*512))
        f.seek((last-32)*512); f.write(gpt); f.write(header(last,1,last-32))
