import io,os,tarfile,subprocess
from pathlib import Path
kit=Path(os.environ['MERIDIAN_E2FS_TOOLS']).resolve(strict=True)
env=os.environ|{'MKE2FS_CONFIG':str(kit/'etc/mke2fs.conf'),'LD_LIBRARY_PATH':str(kit/'usr/lib/x86_64-linux-gnu'),'E2FSPROGS_FAKE_TIME':'1700000200'}
stage=Path(os.environ['MERIDIAN_CHECKED_STAGE']).resolve(strict=True)
src=stage/'root'
data=io.BytesIO()
with tarfile.open(fileobj=data,mode='w',format=tarfile.USTAR_FORMAT) as t:
 for p in sorted(src.rglob('*')):
  m=t.gettarinfo(str(p),str(p.relative_to(src))); m.uid=m.gid=0;m.mtime=1700000200
  if p.is_dir(): t.addfile(m)
  else:
   with p.open('rb') as f:t.addfile(m,f)
def run(cmd,*args,body=None):
 subprocess.run([kit/'usr/sbin'/cmd,*args],input=body,env=env,check=True)
for name,uid in [('root.ext4','daa2f219-8786-54e0-80ca-6310d16f0934'),('home.ext4','93148d2a-7369-47f7-a3de-19198121c450'),('home-short.ext4','93148d2a-7369-47f7-a3de-19198121c450')]:
 p=Path(name);p.open('xb').truncate(32<<20 if name=='home-short.ext4' else 64<<20)
 root=name.startswith('root')
 opts='none,filetype,extent,64bit,extra_isize,metadata_csum'
 if not root: opts+=',has_journal,ext_attr'
 args=['-q','-t','ext4','-b','4096','-I','256','-N','4096','-E','root_owner=0:0,root_perms=0755,lazy_itable_init=0,nodiscard','-O',opts,'-U',uid]
 if root: args+=['-d','-']
 run('mke2fs',*args,p,body=data.getvalue() if root else None)
 if root:
  for cmd in ['rmdir /lost+found','mkdir /root','set_inode_field /root mode 040700','mkdir /home']:
   run('debugfs','-w','-R',cmd,p)
 run('e2fsck','-fn',p)
Path('development-record.v1').write_bytes((stage/'installed-root.v1').read_bytes())
