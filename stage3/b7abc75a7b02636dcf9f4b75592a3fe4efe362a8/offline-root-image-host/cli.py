"""Host negative controls. Never provide a plan, hash or seal to the CLI."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run, DEVNULL, PIPE
import sys
base=Path(sys.argv[1]).resolve()
samples=[
    (),('verify-system',),('verify-system','--root-image'),
    ('verify-system','bytes','digest','--root-image'),
    ('verify','bytes','digest','--root-image'),
    ('verify-system','bytes','digest','--root-image','--target-layout'),
    ('verify-system','bytes','digest','--target-layout','--root-image'),
    ('verify-system','bytes','digest','--target-layout'),
    ('verify-system','bytes','digest','--root-image','trailing','input'),
    ('check','--root-image'),('pack','--root-image'),('manifest','--root-image'),
]
total=0
with TemporaryDirectory(dir=base) as d:
    for a in (0,1):
        for b in (0,1):
            for name in ('mrd-installed-root','mrd-installed-programs'):
                tool=base/f'src-{a}-{b}'/name
                has_opt=b'--root-image' in tool.read_bytes()
                assert has_opt == (name=='mrd-installed-programs' and b==1)
                for args in samples:
                    proc=run([tool,*args],cwd=d,stdin=DEVNULL,stdout=PIPE,stderr=PIPE,timeout=10)
                    assert proc.returncode==1 and not proc.stdout
                    assert proc.stderr.startswith(f'{name}: usage: {name} manifest '.encode())
                    assert b'approved.plan' in proc.stderr
                    assert not list(Path(d).iterdir())
                    total+=1
                print(f'{name} command={a} image={b} reject={len(samples)} stdout=0 created=0')
print(f'PASS {total} malformed CLI probes; no deployment inputs')
