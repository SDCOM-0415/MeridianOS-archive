"""Private q35/TCG development-profile reader. Never start with a real disk."""
import fcntl,hashlib,json,os,shutil,stat,subprocess,sys,time,select
from pathlib import Path
fw,img,rcpt,out,phase=sys.argv[1:6]
assert phase in ("control","before","after")
assert fw in ('bios','uefi')
img=Path(img).resolve(strict=True)
assert stat.S_ISREG(img.stat().st_mode) and img.stat().st_size==128<<20
out=Path(out).resolve(); out.mkdir(mode=0o700)
product=Path(os.environ['QEMU_PRODUCT']).resolve(strict=True)
q=product/'vm/usr/bin/qemu-system-x86_64'
fv=product/'vm/usr/share/OVMF'
env=os.environ.copy()
env['LD_LIBRARY_PATH'] = ':'.join(str(product/x) for x in ('vm/usr/lib/x86_64-linux-gnu','vm/usr/lib'))+':'+env.get('LD_LIBRARY_PATH','')
digest=lambda f:hashlib.file_digest(f.open('rb'),'sha256').hexdigest()
initial=digest(img)
assert initial == os.environ['EXPECTED_DEV_DISK_SHA256']
cmd=[str(q),'-L',str(product/'qemu-data'),'-machine','q35,accel=tcg','-cpu','max,+rdseed',
     '-smp','1','-m','256','-nodefaults','-vga','std','-nic','none','-display','none',
     '-serial',f'file:{out}/serial.log','-monitor','none','-qmp','stdio','-no-reboot',
     '-drive',f'file={img},if=none,format=raw,readonly=on,id=validation']
if fw=='uefi':
    cmd+=['-device','virtio-blk-pci,drive=validation,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0,bootindex=1',
          '-boot','strict=on']
    var=out/'vars.fd'; shutil.copyfile(fv/'OVMF_VARS_4M.fd',var)
    cmd+=['-drive',f'file={fv}/OVMF_CODE_4M.fd,if=pflash,format=raw,readonly=on',
          '-drive',f'file={var},if=pflash,format=raw']
else:
    cmd+=['-device','virtio-blk-pci,drive=validation,disable-modern=off,disable-legacy=off,queue-size=128',
          '-boot','order=c,strict=off']
if rcpt!='-':
    p=Path(rcpt).resolve(strict=True)
    assert stat.S_ISREG(p.stat().st_mode)
    cmd+=['-fw_cfg',f'name=opt/org.meridianos/dev-receipt-v1,file={p}']
with (out/'stderr.log').open('wb') as err, (out/'qmp.log').open('w') as transcript, open(os.environ['EXCLUSIVE_QEMU_LOCK'],'rb') as lock:
    fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
    if rcpt!='-':
        os.close(os.open(str(Path(rcpt).resolve())+'.spent',
                         os.O_CREAT|os.O_EXCL|os.O_WRONLY|os.O_NOFOLLOW,0o400))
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
            time.sleep(.15)
            log=(out/'serial.log').read_bytes()
            if b'EXCEPTION' in log or b'PANIC' in log:
                break
            if b'first READ timing' in log:
                break
            if phase != 'control' and b'init departed;' in log:
                break
        assert b'EXCEPTION' not in log and b'PANIC' not in log
        assert b'independent test receipt rejected' not in log and b'protected test review rejected' not in log
        if phase == 'control':
            assert b'init and three services signalled ready; no login implied' in log
            assert b'first READ timing unavailable' not in log
            assert b'INSTALLED DEV QA: first READ timing ' in log
            assert b'INSTALLED QA: first mount ' not in log
        else:
            import re
            row = re.search(rb'INSTALLED QA: first mount (\d+) (\d+) (\d+) (\d+) (\d+)', log)
            split = re.search(rb'INSTALLED QA: mount sample split (\d+) (\d+) (\d+)', log)
            assert row is not None and row.groups()[:3] == (b'2',b'1',b'7'), log.decode(errors='replace')
            assert row.groups()[4] == b'4', log.decode(errors='replace')
            assert split is not None and split.groups()[2] == (b'2' if phase == 'before' else b'1'), log.decode(errors='replace')
            assert b'init and three services signalled ready' not in log
            assert b'init departed;' in log
        blocks=[b for b in issue('query-block') if b.get('device')=='validation']
        assert len(blocks)==1 and blocks[0]['inserted']['ro']
        stats=[d for d in issue('query-blockstats') if d.get('device')=='validation']
        assert len(stats)==1
        st=stats[0]['stats']
        assert st['wr_operations']==0 and st['wr_bytes']==0
        print('disk reads',st['rd_operations'],'disk flushes',st['flush_operations'],flush=True)
        if b'no login implied' in log: time.sleep(1)
        issue('screendump',{'filename':str(out/'screen.png'),'format':'png'})
        issue('quit')
    finally:
        if p.poll() is None:
            try:p.wait(timeout=3)
            except subprocess.TimeoutExpired:p.terminate();p.wait(timeout=3)
        assert digest(img)==initial
print(f'{fw}: read-only input unchanged; {initial}')
print((out/'serial.log').read_text(errors='replace'))

