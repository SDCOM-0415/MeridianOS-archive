import hashlib, os, pathlib as P, re, subprocess as S, sys, time
d=P.Path(sys.argv[1]).resolve()
src=d/'src'
qtool=next((src/'build/meridian-tools').glob('*/scripts/qemu.py'))
sys.path.insert(0,str(qtool.parent))
import qemu as qm
firmware=P.Path(os.environ['FIRMWARE_DIR'])
iso=src/'build/MeridianOS-x86_64.iso'
iso_before=hashlib.file_digest(iso.open('rb'),'sha256').hexdigest()
working=d/'guest'
working.mkdir(exist_ok=True)
def sha(p):
    with p.open('rb') as f:
        return hashlib.file_digest(f,'sha256').hexdigest()
def disk(p, guard):
    with p.open('xb') as f:
        f.truncate(128*1024*1024)
        if guard:
            f.seek(-1,2)
            f.write(b'Z')
def check(fw, profile, cold, target, guard):
    case=working/f'{fw}-{profile}-{"cold" if cold else "live"}'
    case.mkdir()
    serial=case/'serial.log'
    args=[str(d/'qemu-local'),'-machine','q35,accel=tcg','-smp','1','-m','256M',
          '-nodefaults','-device','VGA','-nic','none','-display','none','-monitor','none',
          '-qmp','stdio','-serial',f'file:{serial}','-serial',f'file:{case/"kernel.log"}',
          '-drive',f'if=none,id=optical,format=raw,readonly=on,file={iso}',
          '-device','ide-cd,bus=ide.0,drive=optical,bootindex=1']
    count=2 if profile=='standard' else 0
    for i in range(count):
        args += ['-device',f'pcie-root-port,bus=pcie.0,addr={0x1c+i:x}.0,id=rp{i},port={i+1},chassis={i+1}']
    if fw=='uefi':
        (case/'vars.fd').write_bytes((firmware/'OVMF_VARS_4M.fd').read_bytes())
        args += ['-drive',f'if=pflash,format=raw,readonly=on,file={firmware/"OVMF_CODE_4M.fd"}',
            '-drive',f'if=pflash,format=raw,file={case/"vars.fd"}']
    for i,p in enumerate((target,guard)):
        args += ['-drive',f'if=none,id=disk{i},format=raw,file={p}',
                 '-device',f'ide-hd,bus=ide.{i+1},drive=disk{i},model=QA_SATA_{i}']
    with (case/'qemu.log').open('wb') as err:
        p=S.Popen(args,stdin=S.PIPE,stdout=S.PIPE,stderr=err)
        try:
            q=qm.QMP(p)
            q.read()
            call=lambda n,a=None: qm.qmp_command(q,n,a)
            call('qmp_capabilities')
            assert call('query-kvm')['enabled'] is False
            found=call('query-block')
            seen=set()
            devices={}
            for b in found:
                ins=b.get('inserted')
                if not ins:
                    continue
                name=P.Path(ins['file']).resolve()
                seen.add(name)
                devices[b.get('device')]=name
                if name in (iso,firmware/'OVMF_CODE_4M.fd'):
                    assert ins['ro'],b
            expected={iso,target,guard}
            if fw=='uefi':expected |= {firmware/'OVMF_CODE_4M.fd',case/'vars.fd'}
            assert seen==expected,seen
            pci=call('query-pci')
            roots=[x for bus in pci for x in bus['devices'] if x.get('qdev_id','').startswith('rp')]
            assert len(roots)==count,(roots,count)
            if profile=='standard':
                assert [x['slot'] for x in roots]==[0x1c,0x1d],roots
            off=0
            def see(pat,timeout=40):
                nonlocal off
                off,_=qm.expect(serial,p,pat,after=off,timeout=timeout)
            def key(k):
                qm.press(q,k)
            def cmd(s):
                for c in s: key('spc' if c==' ' else c)
                key('ret')
            def wr(dev):
                return next(b['stats']['wr_bytes'] for b in call('query-blockstats') if b.get('device')==dev)
            see('TTY1 OS:/> ')
            raw=serial.read_text(errors='replace')
            assert re.search(r'AHCI: SATA',raw+'\n'+(case/'kernel.log').read_text(errors='replace')),raw[-2000:]
            cmd('pci ext')
            start=off
            see('TTY1 OS:/> ')
            pci_text=serial.read_text(errors='replace')[start:off]
            found_ports=re.findall(r'^00:(1[c-d])\.0 .*$',pci_text,re.M)
            assert found_ports==(['1c','1d'] if count else []),pci_text
            for line in pci_text.splitlines():
                if re.match(r'^00:1[c-d]\.0 ',line):
                    assert not re.search(r'unsupported|unavailable|malformed|invalid',line),line
            cmd('disk')
            see(r'> 1\) sd0[^\n]*SATA \(AHCI\)')
            key('ret')
            if cold:
                see(r'Partitions: MBR');see(r'sd0p1[^\n]*62 MiB')
            else:
                see(r'Partitions: None')
                key('ret');see('This will write a new partition table')
                key('down');key('ret')
                see('Partition created',80)
                see(r'sd0p1[^\n]*62 MiB')
                key('esc');see('Select a disk')
                key('down');see(r'> 2\) sd1[^\n]*SATA \(AHCI\)')
                key('ret');see('Partitions: None')
                key('ret');see('This will write a new partition table')
                key('down');key('ret')
                see('Operation failed',80)
                assert wr('disk1') == 0
                if (case/'capture.ppm').exists():
                    raise RuntimeError('expected fresh PPM temporary path')
                call('screendump',{'filename':str(case/'capture.ppm')})
                S.run(['convert',str(case/'capture.ppm'),str(case/'capture.png')],check=True)
                (case/'capture.ppm').unlink()
            key('esc');see('Select a disk')
            key('esc');see('TTY1 OS:/> ')
            cmd('shutdown')
            p.wait(timeout=20)
            assert p.returncode==0,p.returncode
            print(f'{fw} {profile} {"cold" if cold else "live"} PASS roots={count} AHCI=2 guard_writes=0',flush=True)
        finally:
            if p.poll() is None:
                p.terminate()
                try:p.wait(timeout=10)
                except S.TimeoutExpired:p.kill();p.wait()
for fw in ('bios','uefi'):
    for profile in ('standard','minimal'):
        if len(sys.argv)>2 and f'{fw}-{profile}' not in sys.argv[2:]:
            continue
        target=working/f'{fw}-{profile}-target.raw'
        guard=working/f'{fw}-{profile}-guard.raw'
        disk(target,False);disk(guard,True)
        old=sha(guard)
        check(fw,profile,False,target,guard)
        with target.open('rb') as f:first=f.read(512)
        assert first[510:]==b'\x55\xaa'
        assert sha(guard)==old
        current=sha(target)
        check(fw,profile,True,target,guard)
        assert sha(target)==current and sha(guard)==old
        print(f'{fw} {profile} cold stable target={current} guard={old}',flush=True)
assert sha(iso)==iso_before
