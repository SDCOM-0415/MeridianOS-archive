import json, os, pathlib, shutil, subprocess, sys, time
out=pathlib.Path(sys.argv[1]).resolve()
iso=pathlib.Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
for kind in ('bios','uefi'):
    qw=out/kind
    qw.mkdir(exist_ok=True)
    tty=qw/'com1.log'
    cmd=['qemu-system-x86_64','-machine','q35,accel=tcg','-m','256','-smp','1','-nic','none',
        '-boot','order=d,strict=on','-cdrom',str(iso),'-display','none','-monitor','none',
        '-serial',f'file:{tty}','-serial',f'file:{qw}/com2.log','-qmp','stdio']
    if kind=='uefi':
        shutil.copyfile(os.environ['OVMF_VARS'],qw/'vars.fd')
        cmd+=['-drive',f'if=pflash,format=raw,unit=0,readonly=on,file={os.environ["OVMF_CODE"]}',
              '-drive',f'if=pflash,format=raw,unit=1,file={qw}/vars.fd']
    import shlex
    (qw/'command.log').write_text(shlex.join(cmd)+'\n')
    print(kind,shlex.join(cmd),flush=True)
    with (qw/'stderr.log').open('wb') as err, subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,bufsize=0) as proc:
        try:
            def wait(f, deadline=60):
                end=time.monotonic()+deadline
                while time.monotonic()<end and proc.poll() is None:
                    if f(): return
                    time.sleep(.1)
                raise RuntimeError(f'{kind} timeout or exited (code={proc.poll()})')
            def uart():
                return tty.read_text(errors='replace') if tty.exists() else ''
            with proc.stdout as reader:
                with proc.stdin as writer:
                    assert 'QMP' in json.loads(reader.readline())
                    def call(name,**args):
                        writer.write((json.dumps(dict(execute=name,arguments=args))+'\n').encode())
                        while True:
                            line=reader.readline()
                            if not line: raise RuntimeError("QMP EOF")
                            data=json.loads(line)
                            if 'error' in data: raise RuntimeError(data)
                            if 'return' in data: return data['return']
                    call('qmp_capabilities')
                    assert call('query-kvm')['enabled'] is False
                    block=call('query-block')
                    (qw/'block.json').write_text(json.dumps(block,indent=2)+'\n')
                    inserted=[d['inserted'] for d in block if 'inserted' in d]
                    # OVMF adds two firmware flash modules, not boot disks.
                    assert [d['file'] for d in inserted if d['file']==str(iso)]==[str(iso)]
                    wait(lambda:'TTY1 OS> ' in uart())
                    assert ('BIOS stage 2 (El Torito CD)' in uart()) if kind=='bios' else ('UEFI: ExitBootServices complete' in uart())
                    for key in ('h','e','l','p','ret'):
                        call('human-monitor-command',**{'command-line':'sendkey '+key})
                        time.sleep(.18)
                    wait(lambda:'help - commands' in uart() and uart().count('TTY1 OS> ')==2,12)
                    call('screendump',filename=str(qw/'tty1.ppm'))
                    call('quit')
                    proc.wait(timeout=10)
                    print('PASS',kind,'optical boot → TTY1 → help',flush=True)
        finally:
            if proc.poll() is None:
                proc.terminate()
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired: proc.kill()

