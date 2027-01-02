"""Negative split boot in private QEMU. Both paths must be disposable fixture files."""
import fcntl,hashlib,json,os,shutil,stat,subprocess,sys,time,select
from pathlib import Path
fw,img,home,out=sys.argv[1:5]
assert fw in ('bios','uefi')
img=Path(img).resolve(strict=True)
assert stat.S_ISREG(img.stat().st_mode) and img.stat().st_size==128<<20
home=Path(home).resolve(strict=True)
assert stat.S_ISREG(home.stat().st_mode) and home.stat().st_size==66<<20
assert (img.stat().st_dev,img.stat().st_ino)!=(home.stat().st_dev,home.stat().st_ino)
out=Path(out).resolve(); out.mkdir(mode=0o700)
product=Path(os.environ['QEMU_PRODUCT']).resolve(strict=True)
q=product/'vm/usr/bin/qemu-system-x86_64'
fv=product/'vm/usr/share/OVMF'
env=os.environ.copy()
env['LD_LIBRARY_PATH'] = ':'.join(str(product/x) for x in ('vm/usr/lib/x86_64-linux-gnu','vm/usr/lib'))+':'+env.get('LD_LIBRARY_PATH','')
digest=lambda f:hashlib.file_digest(f.open('rb'),'sha256').hexdigest()
initial=digest(img)
assert initial == os.environ['EXPECTED_SYSTEM_SHA256']
data_initial=digest(home)
assert data_initial == os.environ['EXPECTED_HOME_SHA256']
cmd=[str(q),'-L',str(product/'qemu-data'),'-machine','q35,accel=tcg','-cpu','max',
     '-smp','1','-m','256','-nodefaults','-vga','std','-nic','none','-display','none',
     '-serial',f'file:{out}/serial.log','-monitor','none','-qmp','stdio','-no-reboot',
     '-drive',f'file={img},if=none,format=raw,readonly=on,id=validation',
     '-drive',f'file={home},if=none,format=raw,readonly=off,id=data',
     '-device','virtio-blk-pci,drive=data,addr=0x7,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0']
if fw=='uefi':
    cmd+=['-device','virtio-blk-pci,drive=validation,addr=0x6,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0,bootindex=1',
          '-boot','strict=on']
    var=out/'vars.fd'; shutil.copyfile(fv/'OVMF_VARS_4M.fd',var)
    cmd+=['-drive',f'file={fv}/OVMF_CODE_4M.fd,if=pflash,format=raw,readonly=on',
          '-drive',f'file={var},if=pflash,format=raw']
else:
    cmd+=['-device','virtio-blk-pci,drive=validation,addr=0x6,disable-modern=off,disable-legacy=off,queue-size=128',
          '-boot','order=c,strict=off']
with (out/'stderr.log').open('wb') as err, (out/'qmp.log').open('w') as transcript, open(os.environ['EXCLUSIVE_QEMU_LOCK'],'rb') as lock:
    fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
    p=subprocess.Popen(cmd,
                       stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,env=env,bufsize=0)
    def recv():
        if not select.select([p.stdout],[],[],12)[0]: raise TimeoutError('QMP reply')
        raw=p.stdout.readline()
        if not raw: raise RuntimeError('QEMU exited before reply')
        transcript.write(raw.decode()); transcript.flush(); return json.loads(raw)
    def issue(name,args=None):
        req=dict(execute=name)
        if args is not None:req['arguments']=args
        p.stdin.write(json.dumps(req).encode()+b'\n'); p.stdin.flush()
        while True:
            r=recv()
            if 'return' in r:return r['return']
            if 'error' in r:raise RuntimeError(r['error'])
    try:
        assert 'QMP' in recv()
        issue('qmp_capabilities')
        assert not issue('query-kvm')['enabled']
        for _ in range(140):
            time.sleep(.25)
            log=(out/'serial.log').read_bytes()
            if any(s in log for s in (b'independent test receipt rejected',b'no launch',b'no services; stopped',
                                      b'root not bound; stopped',b'init departed;',b'no login implied',b'EXCEPTION',b'PANIC')):
                break
        for want in (b'INSTALLED: record read; HOME B', b'INSTALLED: pair custody unavailable', b'INSTALLED: root not bound; stopped'):
            assert want in log, log.decode(errors='replace')
        for banned in (b'VFS unique',b'signalled ready',b'no login implied',b'PANIC',b'EXCEPTION'):
            assert banned not in log
        devices={'validation':True,'data':False}
        blocks={b.get('device'):b for b in issue('query-block')}
        stats={s.get('device'):s['stats'] for s in issue('query-blockstats')}
        for dev,ro in devices.items():
            assert blocks[dev]['inserted']['ro']==ro
            st=stats[dev]
            assert st['wr_operations']==0 and st['wr_bytes']==0
            print(dev,'firmware+boot reads',st['rd_operations'],'flushes',st['flush_operations'],flush=True)
        issue('screendump',{'filename':str(out/'screen.png'),'format':'png'})
        issue('quit')
    finally:
        if p.poll() is None:
            try:p.wait(timeout=3)
            except subprocess.TimeoutExpired:p.terminate();p.wait(timeout=3)
        assert digest(img)==initial and digest(home)==data_initial
print(f'{fw}: negative boot verified; system and HOME unchanged')
print((out/'serial.log').read_text(errors='replace'))

