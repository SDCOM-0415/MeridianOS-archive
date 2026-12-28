"""Compare the old and new standalone CLIs in an empty 0700 directory.
All inputs are invalid: never provide a deployment, password or ELF."""
import argparse, ctypes, os, subprocess, tempfile
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('reference')
p.add_argument('--combined',action='store_true')
p.add_argument('--no-image',action='store_true')
a=p.parse_args()
assert os.getuid()!=0 and not (a.combined and a.no_image)
base=Path(a.reference).resolve()
current=Path.cwd()
def source(root,file):
    return (root/'src/resources'/file).read_bytes()
for name in ['install_bundle.rs','installed_root.rs','system_manifest.rs','uefi_image.rs',
             'gpt_readback.rs','installed_pins.rs','legacy_image.rs','install_pe.rs']:
    assert source(base,name)==source(current,name),name
first,second=(source(r,'system_package.rs') for r in (base,current))
for start,end in [(b'// Explicit D-029',b'// Describe the new target'),(b'// Preserve the generic',None)]:
    span=lambda d:d[d.index(start):d.index(end) if end else None]
    assert span(first)==span(second)
first,second=(source(r,'root_image.rs') for r in (base,current))
assert first[:first.index(b'    let entries = layout(files, canonical)?;')]==second[:second.index(b'    let entries = layout(files, canonical)?;')]
assert first[first.index(b"fn layout<'a>"):]==second[second.index(b"fn layout<'a>"):]
print("unchanged staged verifier, input checks, CLI grammar, MRDSYS, GPT, PE, preflight")
with tempfile.TemporaryDirectory() as d:
    wd=Path(d).resolve()
    libc=ctypes.CDLL(None,use_errno=True)
    fd=libc.inotify_init1(os.O_NONBLOCK|os.O_CLOEXEC)
    assert fd>=0 and libc.inotify_add_watch(fd,os.fsencode(wd),0x1c0)>=0
    n=0
    inp=['1','0'*64]
    tests=[
        (['manifest'],b''), (['pack'],b''), (['check'],b''), (['check-system'],b''),
        (['seal'],b''), (['verify',*inp],b''), (['verify-system',*inp],b''),
        (['verify-system',*inp,'--target-layout'],b''),
        (['verify-system',*inp,'--root-image'],b'x'*513),
        (['verify-system',*inp,'--uefi-image','x','y','0','0'],b''),
        (['verify-system',*inp,'--dual-image','x','y','0','0'],b''),
        (['verify-system',*inp,'--preflight-login-volumes'],b'')]
    for tail in [['--root-dirs'],['--target-layout','2'],['--target-layout','--root-image'],
                 ['--root-image','--target-layout'],['--root-image','--with-dirs'],
                 ['--root-image','--root-dirs'],['--preflight-login-volumes','--root-image'],
                 ['--root-image','--preflight-login-volumes'],['INSTALLED_ROOT_DIRS=1'],
                 ['--dir','/usr/bin'],['--uefi-image','x','y','0','0','0','--dirs']]:
        tests.append((['verify-system',*inp,*tail],b''))
    for name in ['mrd-installed-root','mrd-installed-programs']:
        for args,payload in tests:
            pair=[]
            for folder in [base,current]:
                tool=folder/'build/installed-root'/name
                env=dict(os.environ,INSTALLED_ROOT_DIRS='1',LC_ALL='C')
                q=subprocess.run([tool,*args],input=payload,cwd=wd,capture_output=True,timeout=12,env=env)
                assert q.returncode==1 and not q.stdout and q.stderr
                assert not list(wd.iterdir())
                try: os.read(fd,16384)
                except BlockingIOError: pass
                else: raise AssertionError('unexpected staging in invalid CLI')
                pair.append((q.returncode,q.stdout,q.stderr))
            assert pair[0]==pair[1],(name,args)
            n+=1
    os.close(fd)
    print(f'CLI pairs={n} byte-identical, invalid returned 1, no path created; combined={a.combined} image={not a.no_image}')
