"""Fresh private synthetic ordinary files only. No devices, mounts, deployments, credentials or packages."""
import hashlib, io, os, re, struct, subprocess, sys, tarfile, tempfile
from pathlib import Path
if not __debug__: raise RuntimeError("Python assertions required")
if os.geteuid()==0: raise RuntimeError("this test must run as a regular user")
T=Path(sys.argv[1]).resolve(strict=True)
BUILD=Path(sys.argv[2]).resolve(strict=True)
ROOT_UUID='8d571e86-5817-4bfa-9600-1510b3a59b14'
HOME_UUID='c261420d-d4b4-479f-91a2-5b1aa0e65029'
ENV=dict(os.environ, MKE2FS_CONFIG=str(T/'etc/mke2fs.conf'), LD_LIBRARY_PATH=str(T/'usr/lib/x86_64-linux-gnu'), LC_ALL='C')
DIRS=('bin','etc','etc/meridian','sbin','usr','usr/share','usr/share/meridian','home','root')
TEXT=b'ordinary synthetic text only\n'
FILES=('sample.txt','usr/share/meridian/example.txt')
def digest(p):
    with open(p,'rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
def compose(dirs, files):
    # Feed only fixed metadata and two (or three) plain text entries via stdin.
    stream=io.BytesIO()
    with tarfile.open(mode='w',format=tarfile.USTAR_FORMAT,fileobj=stream) as out:
        for name in (*dirs,*files):
            isdir=name in dirs
            member=tarfile.TarInfo(name+'/' if isdir else name)
            member.type=tarfile.DIRTYPE if isdir else tarfile.REGTYPE
            member.mode=(0o700 if name=='root' else 0o755) if isdir else 0o644
            member.uid=member.gid=0
            member.mtime=1798050328
            if not isdir: member.size=len(TEXT)
            out.addfile(member,None if isdir else io.BytesIO(TEXT))
    return stream.getvalue()
def command(exe,args,wd,data=b''):
    p=subprocess.run([str(T/'usr/sbin'/exe),*args],env=ENV,cwd=wd,input=data,capture_output=True)
    text=(p.stdout+p.stderr).decode('utf-8',errors='replace').strip()
    if p.returncode or exe=='debugfs' and text!='debugfs 1.47.2 (1-Jan-2025)':
        print(exe,args,p.returncode,text,flush=True)
        raise RuntimeError('tool failure')
    return text
def exact_layout(image,home,lf):
    # Independent direct read of the known single-group file subset.
    def u(b): return struct.unpack_from('<I',b)[0]
    def s(b): return struct.unpack_from('<H',b)[0]
    reached=set()
    with image.open('rb') as f:
        def get(which,size):
            f.seek(which)
            data=f.read(size)
            assert len(data)==size
            return data
        sb=get(1024,1024)
        count=u(sb[4:])
        table_end=4+u(sb)//16
        used=count-u(sb[12:])
        gd=get(4096,64)
        assert struct.unpack_from('<III',gd)==(2,3,4)
        assert s(gd[12:])==count-used
        bitmap=get(8192,4096)
        ids={i for i in range(count) if bitmap[i//8] & (1<<(i%8))}
        assert len(ids)==used
        owners=set(range(table_end))
        def walk(n,name):
            assert n not in reached
            reached.add(n)
            raw=get(4*4096+(n-1)*256,256)
            assert not any(raw[k] for k in (2,3,24,25,120,121,122,123))
            assert s(raw[40:])==0xf30a and s(raw[42:])==1 and s(raw[46:])==0
            assert u(raw[52:])==0 and s(raw[58:])==0
            size=u(raw[4:]); addr=u(raw[60:])
            run=s(raw[56:])
            assert run==(size+4095)//4096
            for block in range(addr,addr+run):
                assert block not in owners
                owners.add(block)
            body=get(addr*4096,size)
            if name in FILES:
                assert s(raw)==0o100644 and body==TEXT and s(raw[26:])==1
                return
            if name=='lost+found':
                assert lf and s(raw)==0o40700 and size==16384
                return
            assert (name=='' or name in DIRS) and s(raw)==(0o40700 if name=='root' else 0o40755)
            assert size==4096
            p=0; seen=[]
            while p<4084:
                i,l,nl,k=struct.unpack_from('<IHBB',body,p)
                assert 12<=l<=4084-p and l%4==0 and 0<nl<=l-8
                entry=body[p+8:p+8+nl].decode('ascii')
                assert entry not in seen
                if len(seen)<2:
                    assert entry==('.','..')[len(seen)] and k==2
                    assert l==12 or entry=='..' and p+l==4084
                else:
                    assert k in (1,2)
                    walk(i,(name+'/' if name else '')+entry)
                seen.append(entry); p+=l
            assert p==4084
            expected=set() if home else {n.split('/')[-1] for n in (*DIRS,*FILES) if n.rpartition('/')[0]==name}
            if not name and lf: expected.add('lost+found')
            assert set(seen[2:])==expected
        walk(2,'')
        assert owners==ids
    return len(ids)
def run(kind, inode_count=4096):
    home=kind.startswith('home-')
    normalize=kind in ('normalized','count-511','count-512','count-513','count-8192')
    with tempfile.TemporaryDirectory(prefix='mrd-private-fs-') as tmp:
        wd=Path(tmp); assert wd.stat().st_mode&0o777==0o700
        target=wd/'sample.img'
        with target.open('xb') as f: f.truncate(64*1024*1024)
        assert target.is_file() and target.stat().st_uid==os.geteuid() and target.stat().st_nlink==1
        base=['-t','ext4','-q','-U',HOME_UUID if home else ROOT_UUID]
        if kind!='stock':
            base+=['-b','4096','-I','256','-N',str(inode_count),'-E','root_owner=0:0,root_perms=0755,lazy_itable_init=0,nodiscard']
        if kind not in ('stock','geometry'):
            base+=['-O','none,filetype,extent,64bit,extra_isize,metadata_csum']
        data=b''
        if not home:
            dirs=tuple(n for n in DIRS if not (n=='home' and normalize))
            files=FILES+(('home/ordinary.txt',) if kind=='populated' else ())
            if kind=='directory':
                source=wd/'source'
                source.mkdir(mode=0o755)
                source.chmod(0o755)
                for d in dirs:
                    (source/d).mkdir()
                    (source/d).chmod(0o700 if d=='root' else 0o755)
                for name in files:
                    p=source/name
                    p.write_bytes(TEXT); p.chmod(0o644)
                base+=['-d','source']
            else:
                data=compose(dirs, files)
                base+=['-d','-']
        command('mke2fs',[*base,'sample.img'],wd,data)
        if normalize or kind in ('removed','home-empty'):
            command('debugfs',['-w','-R','rmdir /lost+found','sample.img'],wd)
        if normalize:
            command('debugfs',['-w','-R','mkdir /home','sample.img'],wd)
        image_hash=digest(target)
        fsck=command('e2fsck',['-fn','sample.img'],wd)
        assert 'Pass 5: Checking group summary information' in fsck
        with open(target,'rb') as f:
            f.seek(1024); sb=f.read(1024)
            u=lambda n:struct.unpack_from('<I',sb,n)[0]
            bs=1024<<u(24)
            used=u(4)-u(12)
            f.seek(2*bs if bs==1024 else bs)
            gd=struct.unpack('<III',f.read(12))
            f.seek(gd[2]*bs+256+60)
            rb=struct.unpack('<I',f.read(4))[0]
            f.seek(rb*bs+16)
            parent_len=struct.unpack('<H',f.read(2))[0]
        print(f'{kind}: fsck=0 block={bs} inodes={u(0)} grouplen={u(32)} used={used} flags={u(92):x}/{u(96):x}/{u(100):x} gd={gd} parent={parent_len} sha256={image_hash}',flush=True)
        if normalize or kind in ('profile','home-raw','home-empty'):
            assert exact_layout(target,home,kind in ('profile','home-raw'))==used
        for compiler in ('gcc','clang'):
            p=subprocess.run([str(BUILD/compiler/'test'),'--test-threads','1','--nocapture'], env=dict(os.environ,MRD_SAMPLE=kind),cwd=wd,capture_output=True)
            if p.returncode:
                print('failed',compiler,p.stdout.decode(), p.stderr.decode(),flush=True)
                raise RuntimeError('test binary failed')
            line=re.search(r'sample=.+',p.stdout.decode()).group()
            assert '1 passed; 0 failed' in p.stdout.decode()
            row={k:int(v) for k,v in re.findall(r'([a-z_]+)=(\d+)',line)}
            expected={
                # public, begin, budget, pin, count, confirm, A, B, HOME probe, HOME anchor, file reads
                'stock':(2,2,2,2,0,99,99,99,99,99,99),
                'geometry':(2,2,2,2,0,99,99,99,99,99,99),
                'profile':(0,0,0,0,276,0,0,0,99,99,0),
                'directory':(0,0,0,0,276,0,8,8,99,99,0),
                'populated':(0,0,0,0,277,0,0,2,99,99,0),
                'removed':(4,0,0,0,272,0,4,4,99,99,4),
                'normalized':(0,0,0,0,272,0,0,0,99,99,0),
                'home-raw':(0,0,0,0,265,0,99,99,0,0,99),
                'home-empty':(4,0,0,0,261,0,99,99,0,0,99),
                'count-511':(0,0,0,0,511,0,0,0,99,99,0),
                'count-512':(0,0,0,0,512,0,0,0,99,99,0),
                'count-513':(0,0,10,10,0,99,99,99,99,99,99),
                'count-8192':(0,0,10,10,0,99,99,99,99,99,99)
            }[kind]
            keys="public unbounded budget pin allocated confirm root_a root_b independent home text".split()
            assert tuple(row[k] for k in keys)==expected, (kind,expected,row)
            assert row['nested']==row['text']
            assert row['pin_loans']==(used+4 if row['pin']==0 else 3 if row['pin']==10 else 1)
            if normalize:
                assert used==16+inode_count//16
            if kind=='removed': assert parent_len==32
            if kind=='home-empty': assert parent_len==4072
            if kind=='stock': assert bs==1024 and u(4)>u(32)
            if kind=='geometry': assert bs==4096 and u(4)<=u(32) and used>512
            print(compiler,line,flush=True)
        assert digest(target)==image_hash
if __name__=='__main__':
    for k in ('stock','geometry','profile','directory','populated','removed','normalized','home-raw','home-empty'):
        run(k)
    for tag,n in [('count-511',7920),('count-512',7936),('count-513',7952),('count-8192',8192)]:
        run(tag,n)
    print("PASS 13 private regular files; e2fsck -fn clean; 2 read-only verifiers per file; content unchanged")
