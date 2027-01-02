"""Private q35/TCG development-profile reader. Never start with a real disk."""
import fcntl,hashlib,re,json,os,shutil,stat,subprocess,sys,time,select
from pathlib import Path
fw,img,rcpt,out=sys.argv[1:5]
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
    def recv(keep=True):
        if not select.select([p.stdout],[],[],12)[0]: raise TimeoutError('QMP reply')
        raw=p.stdout.readline()
        if not raw: raise RuntimeError('QEMU exited before reply')
        if keep: transcript.write(raw.decode()); transcript.flush()
        return json.loads(raw)
    def issue(name,args=None,keep=True):
        req=dict(execute=name)
        if args is not None:req['arguments']=args
        p.stdin.write(json.dumps(req).encode()+b'\n'); p.stdin.flush()
        while True:
            r=recv(keep)
            if 'return' in r:return r['return']
            if 'error' in r:raise RuntimeError(r['error'])
    try:
        assert 'QMP' in recv()
        issue('qmp_capabilities')
        assert not issue('query-kvm')['enabled']
        for step in range(350):
            time.sleep(.1)
            log=(out/'serial.log').read_bytes()
            if any(s in log for s in (b'independent test receipt rejected',b'no launch',b'no services; stopped',
                                      b'root not bound; stopped',b'init departed;',b'INSTALLED DEV QA: first READ timing',b'EXCEPTION',b'PANIC')):
                break
            if step in (109,219,329):
                st=issue('query-status')
                counts=next(x['stats'] for x in issue('query-blockstats') if x.get('device')=='validation')
                # Log only RIP, bounded counters, and run status. No other
                # registers, guest memory, media content, or admission inputs.
                transcript.flush()
                raw=issue('human-monitor-command',{'command-line':'info registers','cpu-index':0}, keep=False)
                rip=re.search(r'\bRIP=([0-9a-fA-F]+)',raw)
                print('late-QMP',step+1,st['status'],counts['rd_operations'],
                      'rip='+rip[1] if rip else 'rip=unavailable',flush=True)
        blocks=[b for b in issue('query-block') if b.get('device')=='validation']
        assert len(blocks)==1 and blocks[0]['inserted']['ro']
        stats=[d for d in issue('query-blockstats') if d.get('device')=='validation']
        assert len(stats)==1
        st=stats[0]['stats']
        assert st['wr_operations']==0 and st['wr_bytes']==0
        print('disk reads',st['rd_operations'],'disk flushes',st['flush_operations'],flush=True)
        if b'no login implied' in log: time.sleep(.45)
        issue('screendump',{'filename':str(out/'screen.png'),'format':'png'})
        issue('quit')
    finally:
        if p.poll() is None:
            try:p.wait(timeout=3)
            except subprocess.TimeoutExpired:p.terminate();p.wait(timeout=3)
        assert digest(img)==initial
print(f'{fw}: read-only input unchanged; {initial}')
print((out/'serial.log').read_text(errors='replace'))
assert (out/'serial.log').stat().st_size > 0

