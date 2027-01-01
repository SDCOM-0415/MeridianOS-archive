import hashlib, json, os, pathlib as p, shutil, socket, subprocess, time, re, fcntl, sys, stat
root=p.Path(__file__).resolve().parents[1]
pkg=p.Path(os.environ['QEMU_PRODUCT'])
vm=pkg/'vm/usr'
lib=vm/'lib/x86_64-linux-gnu'
ev=dict(os.environ)
ev['LD_LIBRARY_PATH']=str(lib)+':'+ev.get('LD_LIBRARY_PATH','')
ev['QEMU_MODULE_DIR']=str(lib/'qemu')
def sha(path):
    with path.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
def main(fw,layout,rep):
    pic=root/'runs'/f'{fw}-{layout}-{rep}'
    pic.mkdir(parents=True)
    boot=root/'boot'/f'{fw}-{layout}.img'
    data=root/'data'/layout/'disk.img'
    before=[sha(x) for x in (boot,data)]
    assert all(stat.S_ISREG(pth.stat().st_mode) and not pth.is_symlink() for pth in (boot,data))
    assert all(not (pth.stat().st_mode & 0o222) for pth in (boot,data))
    cmd=[str(vm/'bin/qemu-system-x86_64'),'-L',str(pkg/'qemu-data'),'-machine','q35,accel=tcg',
         '-cpu','max','-smp','1','-m','256M','-nic','none','-display','none','-monitor','none',
         '-serial','file:'+str(pic/'serial.log'),'-qmp','stdio',
         '-no-reboot','-boot','strict=on',
         '-drive',f'if=none,id=bootusb,format=raw,readonly=on,file={boot}',
         '-device','qemu-xhci,id=xhci','-device','usb-storage,bus=xhci.0,drive=bootusb,removable=on,bootindex=1',
         '-drive',f'if=none,id=sample,format=raw,readonly=on,file={data}',
         '-device','virtio-blk-pci,drive=sample,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0']
    if fw=='uefi':
        ovmf=vm/'share/OVMF'
        var=pic/'vars.fd'
        shutil.copyfile(ovmf/'OVMF_VARS_4M.fd',var)
        cmd+=['-drive',f'if=pflash,format=raw,unit=0,readonly=on,file={ovmf/"OVMF_CODE_4M.fd"}',
              '-drive',f'if=pflash,format=raw,unit=1,file={var}']
    with open(pic/'stderr.log','wb') as err:
        proc=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,env=ev,text=True)
        try:
            end=time.monotonic()+65
            while time.monotonic()<end:
                if proc.poll() is not None: raise RuntimeError('qemu stopped before marker')
                s=pic/'serial.log'
                if s.exists() and b'ROOTQA: HALT no publication no services' in s.read_bytes(): break
                time.sleep(.1)
            else: raise TimeoutError('No diagnostic halt marker')
            sn=s.read_text(errors='replace')
            rows=[list(map(int,l.split()[3:])) for l in sn.splitlines() if l.startswith('ROOTQA: ROW '+layout+' ')]
            assert len(rows)==8 and len(re.findall(r'ROOTQA: PASS tsc_pair_floor=[0-9]+',sn))==1, sn
            expected=(55,40,737,776,11,3) if layout=='A' else (100,70,1340,1192,20,6)
            for r in rows:
                assert len(r)==29
                tick,total,*v=r
                other,gpt,ext=v[:9],v[9:18],v[18:]
                assert other==[0]*9 and total>=gpt[0]+ext[0],r
                assert (gpt[2],ext[2],gpt[4],ext[4],gpt[1],ext[1])==expected,r
                for span,_,sent,ok,_,fs,fm,qs,qm in (gpt,ext):
                    assert sent==ok and span>=fs>=qs>0 and fs>=fm>=qm>0 and qs>=qm,r
            with (pic/'qmp.log').open('w') as log:
                def response():
                    import signal
                    def timeout(*_): raise TimeoutError("QMP reply")
                    signal.signal(signal.SIGALRM,timeout)
                    signal.alarm(10)
                    try: return proc.stdout.readline()
                    finally: signal.alarm(0)
                log.write(response())
                def q(name,args=None):
                    query={'execute':name}
                    if args is not None: query['arguments']=args
                    proc.stdin.write(json.dumps(query)+'\n');proc.stdin.flush()
                    while True:
                        line=response()
                        assert line
                        log.write(line)
                        val=json.loads(line)
                        if 'return' in val: return val['return']
                        if 'error' in val: raise RuntimeError(val)
                q('qmp_capabilities')
                assert q('query-kvm')['enabled'] is False
                blocks=q('query-block')
                for dev in ('bootusb','sample'):
                    assert any(b.get('device')==dev and b.get('inserted',{}).get('ro') for b in blocks)
                stats=next(x['stats'] for x in q('query-blockstats') if x.get('device')=='sample')
                assert stats['wr_operations']==stats['flush_operations']==0
                if rep=='1':
                    q('screendump',{'filename':str(pic/'screen.png'),'format':'png'})
                    assert (pic/'screen.png').read_bytes()[:8]==b'\x89PNG\r\n\x1a\n'
                q('quit')
            proc.wait(8)
            assert proc.returncode==0
            assert [sha(x) for x in (boot,data)]==before
            print(fw,layout,rep,'OK',stats['rd_operations'],*before,flush=True)
        finally:
            if proc.poll() is None:
                proc.terminate()
                try: proc.wait(5)
                except subprocess.TimeoutExpired: proc.kill();proc.wait()
if __name__=='__main__':
    assert len(sys.argv)==4 and sys.argv[1] in ('bios','uefi') and sys.argv[2] in ('A','B') and sys.argv[3].isdigit()
    with open(os.environ['EXCLUSIVE_QEMU_LOCK'],'a') as lk:
        fcntl.flock(lk,fcntl.LOCK_EX|fcntl.LOCK_NB)
        main(*sys.argv[1:])
