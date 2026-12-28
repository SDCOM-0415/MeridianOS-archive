#!/usr/bin/env python3
"""Run only on the isolated fixture host during an announced root QEMU window."""
import argparse, hashlib, json, os, re, selectors, shutil, stat, subprocess, sys, time
from pathlib import Path
cmd=argparse.ArgumentParser()
cmd.add_argument('fixture', type=Path)
cmd.add_argument('runtime', type=Path)
args=cmd.parse_args()
base=Path(__file__).resolve().parent
src=args.fixture.resolve(strict=True)
envroot=args.runtime.resolve(strict=True)
iso=src/'build/MeridianOS-x86_64.iso'
expected='7d26f4a37a776e0643b4f4fea4f58d956b7c02735f393d3ba703a57f1910f4b2'
def sha(f):
    with f.open('rb') as b: return hashlib.file_digest(b,'sha256').hexdigest()
assert not iso.is_symlink() and iso.is_file() and stat.S_IMODE(iso.stat().st_mode)==0o444
assert (iso.stat().st_size,sha(iso))==(20281344,expected)
assert subprocess.check_output(['git','-C',str(src),'rev-parse','HEAD'],text=True).strip()=='c1521a36d76dee93f4173ce584f1b2758e44d31b'
exe=envroot/'vm/usr/bin/qemu-system-x86_64'
legacy=envroot/'vm/usr/share/seabios/bios-256k.bin'
code=envroot/'vm/usr/share/OVMF/OVMF_CODE_4M.fd'
vars0=envroot/'vm/usr/share/OVMF/OVMF_VARS_4M.fd'
os.environ['LD_LIBRARY_PATH']=str(envroot/'vm/usr/lib/x86_64-linux-gnu')+(':'+os.environ['LD_LIBRARY_PATH'] if os.environ.get('LD_LIBRARY_PATH') else '')
pattern=re.compile(rb'^NATIVE: wait parent=(\d+) reason=257 exit=(\d+) child=(\d+) calls=9 child-calls=(\d+) wakes=(\d+) result=1 code=(\d+) repeated=1 sent=16 received=16 closes=2 recv-wakes=(\d+) child-timer=(\d+) child-resumed=(\d+) child-preempted=(\d+)\s*$',re.M)
def run(fw):
    d=base/fw; d.mkdir(mode=0o700)
    com1=d/'com1.log'; com2=d/'com2.log'
    argv=[str(exe),'-no-user-config','-nodefaults','-L',str(envroot/'qemu-data'),'-machine','q35,accel=tcg','-m','256M','-smp','1','-nic','none','-display','none','-vga','std','-monitor','none','-qmp','stdio','-S','-no-reboot','-boot','strict=on',
        '-serial','file:'+str(com1),'-serial','file:'+str(com2),
        '-drive',f'if=none,id=live,media=cdrom,readonly=on,format=raw,file={iso}',
        '-device','ide-cd,bus=ide.0,drive=live,bootindex=1']
    manifest={str(p):sha(p) for p in (exe,legacy,code,vars0,iso)}
    if fw=='legacy':
        argv+=['-bios',str(legacy)]
        allowed={str(iso):True}
    else:
        pflash=d/'OVMF_VARS.fd'
        shutil.copyfile(vars0,pflash)
        pflash.chmod(0o600)
        assert pflash.parent==d and sha(pflash)==manifest[str(vars0)]
        argv+=['-drive',f'if=pflash,format=raw,unit=0,readonly=on,file={code}',
               '-drive',f'if=pflash,format=raw,unit=1,file={pflash}']
        allowed={str(iso):True,str(code):True,str(pflash):False}
    (d/'input.json').write_text(json.dumps({'argv':argv,'sha256':manifest},indent=2)+'\n')
    buf=b''
    p=None; ready=False
    with (d/'qmp.log').open('wb') as transcript,(d/'qemu.stderr').open('wb') as err:
        try:
            p=subprocess.Popen(argv,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,cwd=d,bufsize=0)
            sel=selectors.DefaultSelector(); sel.register(p.stdout,selectors.EVENT_READ)
            request=0
            def recv(deadline):
                nonlocal buf
                while b'\n' not in buf:
                    remain=deadline-time.monotonic()
                    if remain<=0 or not sel.select(remain): raise TimeoutError('QMP response')
                    b=os.read(p.stdout.fileno(),65536)
                    if not b: raise EOFError('QMP stopped')
                    buf+=b
                    if len(buf)>2**20: raise ValueError('QMP output limit')
                ln,buf=buf.split(b'\n',1); transcript.write(ln+b'\n'); transcript.flush()
                return json.loads(ln)
            def q(method,arguments=None,ttl=5):
                nonlocal request
                request+=1
                call={'execute':method,'id':request}
                if arguments is not None: call['arguments']=arguments
                line=json.dumps(call).encode()+b'\n'
                transcript.write(b'> '+line); transcript.flush()
                p.stdin.write(line); p.stdin.flush()
                limit=time.monotonic()+ttl
                while True:
                    ans=recv(limit)
                    if ans.get('id')==request:
                        if 'return' not in ans: raise RuntimeError(str(ans))
                        return ans['return']
            assert 'QMP' in recv(time.monotonic()+8)
            q('qmp_capabilities')
            kvm=q('query-kvm')
            assert not kvm['enabled']
            blocks=q('query-block')
            found={}
            for entry in blocks:
                v=entry.get('inserted')
                if v:
                    assert v['drv']=='raw'
                    f=str(Path(v['file']).resolve(strict=True))
                    assert f not in found
                    found[f]=v['ro']
            assert found==allowed,(found,allowed)
            net=q('human-monitor-command',{'command-line':'info network'})
            assert not net.strip(),repr(net)
            assert not q('query-status')['running']
            q('cont'); ready=True
            deadline=time.monotonic()+75
            raw=b''
            while time.monotonic()<deadline and p.poll() is None:
                time.sleep(.2)
                if com1.exists(): raw=com1.read_bytes()
                if b'TTY1 OS:/>' in raw:
                    time.sleep(.65); raw=com1.read_bytes()
                    break
            lines=pattern.findall(raw.replace(b'\r',b''))
            image=d/'screen.png'
            q('screendump',{'filename':str(image),'format':'png'},ttl=9)
            assert image.read_bytes()[:8]==b'\x89PNG\r\n\x1a\n'
            print(f'{fw}: screenshot {image.stat().st_size} bytes {sha(image)}',flush=True)
            assert b'TTY1 OS:/>' in raw, 'maintenance prompt missing'
            if fw=='legacy':
                assert b'BIOS: long mode handoff complete' in raw and b'VBE' in raw,'Legacy handoff absent'
            else:
                assert b'UEFI: ExitBootServices complete' in raw and b'GOP' in raw,'UEFI handoff absent'
            assert len(lines)==1 and raw.count(b'NATIVE: wait parent=')==1, 'unexpected diagnostics'
            p1,e,c,x,w,c2,r,t,u,v=map(int,lines[0])
            assert p1!=c and p1>0 and c>0 and e==((c & 0xffffffff)|0x80000000) and c2==e
            assert x>=9 and w>=1 and r>=1 and t>0 and u==t and 0<v<=t
            assert not re.search(rb'(?im)^(?:NATIVE: wait (?!parent=)|panic\b|exception\b)',raw)
            print(f'{fw}: PASS parent={p1} child={c} exit={e} wait-wakes={w} ipc-wakes={r} timer={t} resumed={u} preempted={v}',flush=True)
        finally:
            if p and p.poll() is None:
                if ready:
                    try: q('quit',ttl=3)
                    except (OSError,TimeoutError,EOFError,RuntimeError): pass
                try: p.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    p.terminate()
                    try: p.wait(timeout=3)
                    except subprocess.TimeoutExpired: p.kill();p.wait()
    print(f'{fw}: QEMU exited, COM1 {sha(com1)}, COM2 {sha(com2)}',flush=True)
bad=0
for fw in ('legacy','uefi'):
    try: run(fw)
    except Exception as e:
        bad+=1; print(f'{fw}: FAIL {type(e).__name__}: {e}',file=sys.stderr,flush=True)
assert sha(iso)==expected
sys.exit(bool(bad))
