import os,re,subprocess,tempfile,time
from pathlib import Path
import qemu

build = Path(os.environ['MRD_BUILD']).resolve()
dest = Path(__file__).resolve().parent
prompt = 'TTY1 OS:/> '
for fw in ('bios', 'uefi'):
    with tempfile.TemporaryDirectory(prefix='mrd-ramfs-') as temporary:
        work = Path(temporary)
        args = qemu.arguments(build, work, 'tcg', fw)
        serial = dest / f'{fw}.serial.log'
        kernel = dest / f'{fw}.kernel.log'
        args += ['-S','-display','none','-serial',f'file:{serial}','-serial',f'file:{kernel}','-qmp','stdio']
        with (dest/f'{fw}.qmp.log').open('w') as trace, (dest/f'{fw}.stderr.log').open('wb') as err, subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err) as proc:
            try:
                stream = qemu.QMP(proc, trace)
                assert 'QMP' in stream.read()
                qemu.qmp_command(stream, 'qmp_capabilities')
                assert qemu.qmp_command(stream,'query-kvm')['enabled'] is False
                qemu.qmp_command(stream,'cont')
                state=[qemu.expect_boot(serial, proc, fw)[0]]

                def screen(label):
                    ppm=work/f'{label}.ppm'
                    qemu.qmp_command(stream,'screendump',{'filename':str(ppm)})
                    qemu.check_screen(ppm)
                    subprocess.run(['convert',str(ppm), str(dest/f'{fw}-{label}.png')],check=True)
                    ppm.unlink()

                def shell(line, expected, snapshot=None):
                    for ch in line:
                        if ch == '>':
                            qemu.press(stream,'shift','dot')
                        else:
                            qemu.press(stream,{' ':'spc','.':'dot','/':'slash','-':'minus'}.get(ch,ch))
                    qemu.qmp_command(stream,'send-key',{'keys':[{'type':'qcode','data':'ret'}],'hold-time':30})
                    if snapshot:
                        time.sleep(0.2)
                        screen(snapshot)
                    off,_=qemu.expect(serial,proc,re.escape(prompt),after=state[0],timeout=10)
                    got=serial.read_text(errors='replace')[state[0]:off-len(prompt)].strip('\r\n').splitlines()
                    if got != [line,*expected]:
                        raise RuntimeError(f'{fw} {line}: wanted {expected!r}, observed {got!r}')
                    state[0]=off
                    print(f'{fw}: {line} => {expected!r}',flush=True)

                shell('touch a.txt', ['File created in RAM.'],'touch')
                shell('touch a.txt', [])
                shell('cp a.txt b.txt', ['File created in RAM.'],'copy')
                shell('cp a.txt b.txt', ['Destination exists.'])
                shell('echo hello > c.txt', ['Saved to RAMFS.'])
                shell('cat c.txt', ['hello'])
                shell('echo world >> c.txt', ['Saved to RAMFS.'])
                shell('cat c.txt', ['hello','world'])
                shell('echo on', ['ECHO on'])
                shell('echo -- on', ['on'])
                shell('echo visible', ['visible'])
                print(f'{fw} TCG PASS',flush=True)
            finally:
                proc.terminate()
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired: proc.kill(); proc.wait(timeout=5)
        qemu.checked_test_image(work/qemu.TEST_DISK)
