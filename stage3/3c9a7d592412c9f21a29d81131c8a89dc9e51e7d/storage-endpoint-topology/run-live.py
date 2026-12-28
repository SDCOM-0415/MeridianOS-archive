#!/usr/bin/env python3
"""Run only on the isolated fixture host during an announced root QEMU window."""
import argparse, hashlib, json, os, re, selectors, shutil, stat, subprocess, sys, time
from pathlib import Path
cmd=argparse.ArgumentParser()
cmd.add_argument('fixture', type=Path)
cmd.add_argument('runtime', type=Path)
cmd.add_argument('sha256')
cmd.add_argument('commit')
args=cmd.parse_args()
base=Path(__file__).resolve().parent
src=args.fixture.resolve(strict=True)
envroot=args.runtime.resolve(strict=True)
iso=src/'build/MeridianOS-x86_64.iso'
expected=args.sha256
fixture=base/'blank-ro.raw'
assert fixture.is_file() and not fixture.is_symlink() and stat.S_IMODE(fixture.stat().st_mode)==0o444
assert fixture.stat().st_size==64*1024*1024
assert re.fullmatch('[0-9a-f]{64}',expected) and re.fullmatch('[0-9a-f]{40}',args.commit)
def sha(f):
    with f.open('rb') as b: return hashlib.file_digest(b,'sha256').hexdigest()
assert not iso.is_symlink() and iso.is_file() and stat.S_IMODE(iso.stat().st_mode) in (0o444, 0o644)
assert sha(iso)==expected
assert subprocess.check_output(['git','-C',str(src),'write-tree'],text=True).strip()==args.commit
subprocess.check_call(['git','-C',str(src),'diff','--quiet'])
exe=envroot/'vm/usr/bin/qemu-system-x86_64'
legacy=envroot/'vm/usr/share/seabios/bios-256k.bin'
code=envroot/'vm/usr/share/OVMF/OVMF_CODE_4M.fd'
vars0=envroot/'vm/usr/share/OVMF/OVMF_VARS_4M.fd'
os.environ['LD_LIBRARY_PATH']=str(envroot/'vm/usr/lib/x86_64-linux-gnu')+(':'+os.environ['LD_LIBRARY_PATH'] if os.environ.get('LD_LIBRARY_PATH') else '')
PROMPT=b'TTY1 OS:/> '
CASES=[('disk info 1','disk-endpoint.png')]
KEY={' ':['spc'],'.':['dot'],'-':['minus'],'>':['shift','dot']}
def run(fw):
    d=base/fw; d.mkdir(mode=0o700)
    com1=d/'com1.log'; com2=d/'com2.log'
    argv=[str(exe),'-no-user-config','-L',str(envroot/'qemu-data'),'-machine','q35,accel=tcg','-m','256M','-smp','1','-nic','none','-display','none','-vga','std','-monitor','none','-qmp','stdio','-S','-no-reboot','-boot','strict=on',
        '-serial','file:'+str(com1),'-serial','file:'+str(com2),
        '-drive',f'if=none,id=live,media=cdrom,readonly=on,format=raw,file={iso}',
        '-device','ide-cd,bus=ide.0,drive=live,bootindex=1']
    argv += ['-device','pcie-root-port,id=rp,slot=3,chassis=3,bus=pcie.0',
             '-device','pcie-pci-bridge,id=bridge,bus=rp',
             '-drive',f'if=none,id=sample,readonly=on,format=raw,file={fixture}',
             '-device','virtio-blk-pci,drive=sample,bus=bridge,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0']
    manifest={str(p):sha(p) for p in (exe,legacy,code,vars0,iso,fixture)}
    if fw=='legacy':
        argv+=['-bios',str(legacy)]
        allowed={str(iso):True,str(fixture):True}
    else:
        pflash=d/'OVMF_VARS.fd'
        shutil.copyfile(vars0,pflash)
        pflash.chmod(0o600)
        assert pflash.parent==d and sha(pflash)==manifest[str(vars0)]
        argv+=['-drive',f'if=pflash,format=raw,unit=0,readonly=on,file={code}',
               '-drive',f'if=pflash,format=raw,unit=1,file={pflash}']
        allowed={str(iso):True,str(fixture):True,str(code):True,str(pflash):False}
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
            def serial(path):
                if not path.exists(): return b''
                assert path.stat().st_size<2**20
                return path.read_bytes().replace(b'\r\n',b'\n')
            def until(prompt,off,ttl):
                limit=time.monotonic()+ttl
                while time.monotonic()<limit:
                    raw=serial(com1)
                    i=raw.find(prompt, off)
                    if i>=0: return raw, i
                    if p.poll() is not None: break
                    time.sleep(.025)
                raise TimeoutError('expected COM1 text '+str(prompt))
            raw,i=until(PROMPT,0,55)
            off=i+len(PROMPT)
            assert b'Files: RAMFS (lost on reboot).' in raw
            assert b'PS/2 keyboard ready' in raw+serial(com2)
            if fw=='legacy':
                assert b'BIOS: long mode handoff complete' in raw and b'VBE' in raw
            else:
                assert b'UEFI: ExitBootServices complete' in raw and b'GOP' in raw
            def key(codes):
                q('send-key',{'keys':[{'type':'qcode','data':k} for k in codes], 'hold-time':30})
            def enter(command):
                assert all(c in KEY or c.isascii() and c.isalnum() for c in command)
                for c in command:
                    key(KEY.get(c,[c]))
                    time.sleep(.06)
                key(['ret'])
                return time.monotonic()
            for command,png in CASES:
                sent=enter(command)
                if png:
                    time.sleep(max(0,sent+.200-time.monotonic()))
                    delay=time.monotonic()-sent
                    capname=d/png
                    q('screendump',{'filename':str(capname),'format':'png'},ttl=9)
                    assert capname.read_bytes()[:8]==b'\x89PNG\r\n\x1a\n'
                    print(f'{fw}: frame {png} at request +{delay:.3f}s (after Enter request returned)',flush=True)
                seq,end=until(PROMPT,off,5)
                verdict=seq[off:end].decode('ascii').strip('\n').splitlines()
                assert verdict and verdict[0]==command,repr(verdict)
                if not any(line.startswith('Disk 1 [boot cache; not rechecked] Virtio legacy PCI ') and
                        ' parent=' in line and line.rsplit(' parent=',1)[-1] not in ('root','unknown')
                        for line in verdict):
                    raise AssertionError('no verified direct parent in guest output: '+repr(verdict))
                assert any('legacy Virtio configuration' in line for line in verdict),repr(verdict)
                assert any('capacity bytes=67108864' in line for line in verdict),repr(verdict)
                print(f'{fw}: PASS {command!r} {verdict!r}',flush=True)
                off=end+len(PROMPT)
            enter('shutdown')
            raw=until(b'Shutting down...',off,5)[0]
            assert raw[off:].startswith(b'shutdown\n')
            try: p.wait(timeout=5)
            except subprocess.TimeoutExpired: print(f'{fw}: shutdown text seen; stopped via QMP after 5s',flush=True)
            else:
                assert p.returncode==0
                print(f'{fw}: guest shutdown and QEMU exited',flush=True)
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
fixture_before=sha(fixture)
bad=0
for fw in ('legacy','uefi'):
    try: run(fw)
    except Exception as e:
        bad+=1; print(f'{fw}: FAIL {type(e).__name__}: {e}',file=sys.stderr,flush=True)
assert sha(iso)==expected
assert sha(fixture)==fixture_before
sys.exit(bool(bad))
