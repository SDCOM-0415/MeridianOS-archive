import os
import re
import subprocess
import tempfile
from pathlib import Path
import qemu

BUILD = Path(os.environ['MRD_FAMILY_BUILD']).resolve()
OUT = BUILD / 'scoped'
OUT.mkdir(exist_ok=True)
LINE = r'NATIVE: wait parent=[^\r\n]+'
EXPECTED = dict(reason=257, calls=9, repeated=1, sent=16, received=16,
                closes=2, result=1)
for firmware in ('uefi', 'bios'):
    with tempfile.TemporaryDirectory(prefix='mrd-family-') as tmp:
        work = Path(tmp)
        cmd = qemu.arguments(BUILD, work, 'tcg', firmware)
        serial = OUT / (firmware + '-serial.log')
        kernel = OUT / (firmware + '-kernel.log')
        screen = OUT / (firmware + '-screen.ppm')
        serial.write_bytes(b'')
        kernel.write_bytes(b'')
        cmd += ['-S', '-display', 'none', '-serial', f'file:{serial}',
                '-serial', f'file:{kernel}', '-qmp', 'stdio']
        with (OUT / (firmware + '-qmp.log')).open('w') as trace, \
             (OUT / (firmware + '-stderr.log')).open('wb') as err, \
             subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err) as p:
            try:
                stream = qemu.QMP(p, trace)
                assert 'QMP' in stream.read()
                qemu.qmp_command(stream, 'qmp_capabilities')
                assert qemu.qmp_command(stream, 'query-kvm')['enabled'] is False
                qemu.qmp_command(stream, 'cont')
                timing = []
                offset = 0
                for phase in ('cold', 'reset'):
                    if phase == 'reset':
                        offset = len(serial.read_text(errors='replace'))
                        qemu.qmp_command(stream, 'system_reset')
                    _, caps = qemu.expect(serial, p, '(' + LINE + ')', after=offset, timeout=45)
                    line = caps[0]
                    vals = {k:int(v) for k,v in re.findall(r'([a-z-]+)=(\d+)', line)}
                    assert all(vals[k] == v for k,v in EXPECTED.items()), line
                    assert vals['child'] != vals['parent'] and min(vals['child'], vals['parent']) > 0, line
                    assert vals['child-calls'] >= 9 and min(vals['wakes'], vals['recv-wakes']) >= 1, line
                    assert vals['exit'] == vals['code'] == ((vals['child'] & 0xffffffff) | 0x80000000), line
                    assert vals['child-resumed'] == vals['child-timer'] >= vals['child-preempted'] > 0, line
                    qemu.expect_boot(serial, p, firmware, after=offset)
                    if phase == 'cold':
                        qemu.qmp_command(stream, 'screendump', {'filename': str(screen)})
                    print(f'{firmware.upper()} {phase} PASS: {line}', flush=True)
                serial_text = serial.read_text(errors='replace')
                assert len(re.findall(LINE, serial_text)) == 2
                assert not re.search(r'NATIVE: wait (?:late|orphan|create|timeout)|NATIVE: wait parent=.* error=', serial_text)
            finally:
                p.terminate()
                try:
                    p.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait(timeout=5)
        qemu.checked_test_image(work / qemu.TEST_DISK)
