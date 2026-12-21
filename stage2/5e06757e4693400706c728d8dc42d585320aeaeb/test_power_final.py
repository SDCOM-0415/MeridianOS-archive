#!/usr/bin/env python3
"""Boot the project's dual ISO in an isolated VM; never issue QMP reset or powerdown."""
from pathlib import Path
import select,argparse,json,os,shlex,shutil,subprocess,sys,tempfile,time
from PIL import Image
p=argparse.ArgumentParser()
p.add_argument('--build',type=Path,required=True)
p.add_argument('--tools',type=Path,required=True)
p.add_argument('--out',type=Path,required=True)
p.add_argument('--firmware',choices=['bios','uefi'],required=True)
p.add_argument('--machine',choices=['q35','pc'],default='q35')
p.add_argument('--expect-unavailable',action='store_true')
p.add_argument('--no-acpi',action='store_true')
opt=p.parse_args()
out=opt.out.resolve()
out.mkdir(parents=True,exist_ok=False)
sys.path.insert(0,str(opt.tools.resolve()/'scripts'))
import qemu as q

def run(work):
    log=out/'com1.log'
    kernel=out/'com2.log'
    fifo=work/'keys'
    os.mkfifo(fifo,0o600)
    accel,reason=q.choose_accelerator()
    cmd=[os.environ.get('QEMU','qemu-system-x86_64'),'-machine',f'{opt.machine},accel={accel}'+(',acpi=off' if opt.no_acpi else ''),
          '-m','256M','-smp','1','-nic','none','-monitor','none','-boot','strict=on',
          '-qmp','stdio','-display','none',
          '-chardev',f'file,id=com,path={log},input-path={fifo}','-serial','chardev:com',
          '-serial',f'file:{kernel}']
    if opt.firmware=='uefi':
        code,variables=q.ovmf_files()
        nvram=shutil.copyfile(variables,work/'vars.fd')
        cmd+=['-drive',f'if=pflash,format=raw,unit=0,readonly=on,file={code}',
              '-drive',f'if=pflash,format=raw,unit=1,file={nvram}']
    media=opt.build.resolve()/'MeridianOS-x86_64.iso'
    bus='ide.5' if opt.machine=='q35' else 'ide.1'
    cmd+=['-drive',f'if=none,id=boot,format=raw,media=cdrom,readonly=on,file={media}',
          '-device',f'ide-cd,bus={bus},drive=boot,bootindex=1']
    print(reason,shlex.join(cmd),sep='\n',flush=True)
    with fifo.open('r+b',buffering=0) as uart,(out/'stderr.log').open('wb') as err:
        proc=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err)
        qmp=q.QMP(proc)
        cursor=0
        def screen(name):
            time.sleep(.1)
            ppm=work/'display.ppm'
            q.qmp_command(qmp,'screendump',{'filename':str(ppm)})
            q.check_screen(ppm)
            with Image.open(ppm) as img: img.save(out/(name+'.png'),optimize=True)
        def expect(pattern):
            nonlocal cursor
            cursor,_=q.expect(log,proc,pattern,after=cursor,timeout=180)
        def boot():
            expect(q.BOOT_PATHS[opt.firmware][0])
            expect(r'TTY1 OS> ')
            print('Shell active:',opt.firmware,opt.machine,flush=True)
        def send(text):
            for b in text.encode():
                uart.write(bytes([b]))
                time.sleep(.012)
        def event(name):
            for _ in range(16):
                e=qmp.read()
                print('QMP',json.dumps(e),flush=True)
                if e.get('event')==name:
                    assert e['data']['guest'] and e['data']['reason']==('guest-reset' if name=='RESET' else 'guest-shutdown')
                    return
            raise AssertionError(name)
        try:
            assert select.select([proc.stdout], [], [], 50)[0] and 'QMP' in qmp.read()
            q.qmp_command(qmp,'qmp_capabilities')
            assert q.qmp_command(qmp,'query-kvm')['enabled']==(accel=='kvm')
            boot()
            if opt.expect_unavailable:
                for k in ('shutdown','reboot'):
                    send(k+'\r')
                    expect(r'TTY1 OS> ')
                    assert 'unavailable' in log.read_text().lower() or '支持' in log.read_text()
                screen('unavailable')
                print('Baseline: system refuses reboot and shutdown as expected.')
                return
            if opt.no_acpi:
                send('shutdown\r')
                expect(r'TTY1 OS> ')
                assert 'unavailable' in log.read_text().lower() or '支持' in log.read_text()
                screen('no-acpi')
            send('reboot')
            screen('before-reboot')
            send('\r')
            event('RESET')
            boot()
            send('version\r')
            expect(r'TTY1 OS> ')
            screen('after-reboot')
            if opt.no_acpi: return
            send('shutdown')
            screen('before-shutdown')
            send('\r')
            event('SHUTDOWN')
            assert proc.wait(timeout=8)==0
            lines=kernel.read_text(errors='replace')
            print(lines,flush=True)
            assert 'PANIC' not in lines and 'EXCEPTION' not in lines
            if opt.firmware=='uefi':
                assert 'ResetSystem cold' in lines and 'ResetSystem shutdown' in lines and 'returned' not in lines
            else:
                assert '8042 reset' in lines and 'ACPI S5' in lines
            print('PASS: guest rebooted to fresh shell, then powered off (exit=0).',flush=True)
        except BaseException:
            print(*[p.read_text(errors='replace')[-2000:] for p in (log,kernel) if p.exists()],flush=True)
            if proc.poll() is None:
                try: screen('failure')
                except Exception: pass
            raise
        finally:
            if proc.poll() is None:
                proc.terminate()
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired: proc.kill();proc.wait()

with tempfile.TemporaryDirectory() as d: run(Path(d))
