#!/usr/bin/env python3
"""Run from the project root after building the matching profile.
E2TOOLS must be an explicit absolute path to a verified e2fsprogs fixture prefix.
No candidate plan, deployment or user records are supplied."""
from pathlib import Path
import argparse, ctypes, hashlib, os, shutil, subprocess, tempfile

p=argparse.ArgumentParser()
p.add_argument('--login',action='store_true')
p.add_argument('--no-image',action='store_true')
p.add_argument('--command',action='store_true')
p.add_argument('--dual',action='store_true')
p.add_argument('--cli-only',action='store_true')
a=p.parse_args()
build=Path('build').absolute()
dst=build/'installed-root'
source=Path('src/resources')
here=Path(__file__).resolve().parent
libc=ctypes.CDLL(None, use_errno=True)
assert os.getuid()!=0
assert not (a.dual and a.no_image)
image=not a.no_image
active=a.login and image
prefix=Path(os.environ.get('E2TOOLS','/'))
assert prefix.is_absolute()
with tempfile.TemporaryDirectory() as work:
    work=Path(work).resolve()
    wd=work/'empty'
    wd.mkdir(mode=0o700)
    fd=libc.inotify_init1(os.O_NONBLOCK|os.O_CLOEXEC)
    assert fd>=0 and libc.inotify_add_watch(fd,os.fsencode(wd),0x1c0)>=0
    receipt=['1','0'*64] # syntactically sized sentinel, not an actual digest
    probe='--preflight-login-volumes'
    cases=0
    for exe,strict in [('mrd-installed-root',False),('mrd-installed-programs',True)]:
        for cmd,tail,data,expected in [
            ('verify-system',[probe],b'',active),
            ('verify-system',[probe],b'not a plan\n',active),
            ('verify-system',[probe],b'x'*513,active),
            ('verify-system',[probe,'extra'],b'',False),
            ('verify-system',[probe,'--root-image'],b'',False),
            ('verify-system',['--root-image',probe],b'',False),
            ('verify-system',[probe,'--uefi-image'],b'',False),
            ('verify-system',['--target-layout',probe],b'',False),
            ('verify-system',[probe,'--dual-image'],b'',False),
            ('verify-system',['--root-image'],b'',image),
            ('verify-system',['--target-layout'],b'',True),
            ('verify',[probe],b'',False),
            ('seal',[probe],b'',False),
            ('check-system',[probe],b'',False),
            ('verify-system',['--uefi-image','x','y','0','0'],b'',image),
            ('verify-system',['--dual-image','x','y','0','0'],b'',a.dual),
        ]:
            r=subprocess.run([dst/exe,cmd,*receipt,*tail],input=data,cwd=wd,capture_output=True,timeout=5)
            assert r.returncode==1 and not r.stdout
            error=r.stderr.split(b': ',1)[-1]
            if strict and expected:
                assert error.startswith((b'invalid deployment plan syntax',b'plan exceeds',b'expected independent disk')),error
            else:
                assert error.startswith(b'usage:'),error
            assert not list(wd.iterdir())
            try: os.read(fd,4096)
            except BlockingIOError: pass
            else: raise AssertionError('unexpected path creation or rename')
            cases+=1
    os.close(fd)
    print(f'CLI: strict+generic image={image} preflight={active} dual={a.dual} command={a.command} refused={cases} creates=0',flush=True)
    if a.cli_only or not image: raise SystemExit()
    # Preserve the production files byte-for-byte. Only append a private test module
    # in a scratch copy, and compile it as a test binary, not as a receiver.
    resources=work/'resources'
    shutil.copytree(source,resources)
    shutil.copyfile(here/'volume_fixture.rs',resources/'volume_fixture.rs')
    with (resources/'root_image.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path = "volume_fixture.rs"] mod volume_fixture;\n')
    deps=['meridian_installed_root','meridian_elf','meridian_root_probe','meridian_gpt_probe']
    flags=['--cfg','mrd_pinned_programs','--cfg','mrd_offline_root']
    if active: flags+=['--cfg','mrd_offline_login']
    if a.command: flags+=['--cfg','os_installed_command']
    for dep in deps:
        extra='_login' if dep=='meridian_root_probe' and active else ''
        flags+=['--extern',f'{dep}={dst}/lib{dep}{extra}.rlib']
    env=dict(os.environ,E2TOOLS=str(prefix))
    files={'KERNEL':dst/'kernel.base','EARLY':build/'early.img','DEFAULTS':source/'defaults.conf',
           'LICENSE':Path('LICENSE'),'TTY':build/'live-resources/MERIDIAN.RSC'}
    for name in ['mrdsh','deviced','init','logind','mountd']+(['mrdargs'] if a.command else []):
        d='native-'+name+('-command' if a.command and name=='mrdsh' else '')
        files[name.upper()]=build/d/name
    for name,path in files.items():
        assert path.is_file() and not path.is_symlink() and path.stat().st_nlink==1
        env['MERIDIAN_DEPLOYED_'+name+'_SHA256']=hashlib.sha256(path.read_bytes()).hexdigest()
    env['MERIDIAN_DEPLOYED_VERSION']=(build/'generated/os_build_version.h').read_text().split('"')[1]
    exe=work/'fixture'
    subprocess.run(['rustc','--edition=2021','--test','-Dwarnings',*flags,resources/'install_bundle.rs','-o',exe],check=True,env=env)
    subprocess.run([exe,'--test-threads=1','--nocapture'],check=True,cwd=wd,env=env)
    assert not list(wd.iterdir())
