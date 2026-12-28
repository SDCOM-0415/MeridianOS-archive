#!/usr/bin/env python3
"""Unprivileged same-input regression. Both source trees must have the same
full Linux image+dual+login build. Inputs are inert text or rejected syntax;
no plan, sealed PE, valid manifest, or bootable media is created."""
import ctypes, os, subprocess, sys, tempfile
from pathlib import Path
base=Path(sys.argv[1]).resolve()
current=Path.cwd()
assert os.getuid()!=0
def load(root, name):
    return (root/'src/resources'/name).read_text()
def segment(text,start,end):
    return text[text.index(start):text.index(end,text.index(start))]
def func(text,name):
    return segment(text,'fn '+name,'\n}')+'\n}\n'

old,new=[load(p,'root_image.rs') for p in (base,current)]
for path in ['uefi_image.rs','legacy_image.rs','gpt_readback.rs']:
    assert load(base,path)==load(current,path)
for name in ['private_workspace','absent','same_file','check_file','create']:
    assert func(old,name)==func(new,name)
for start,end in [('const FINAL:', '// The second filesystem'),
                  ('fn trusted(', '// Minimal in-memory ustar'),
                  ('fn materialize(', '    let result = (|| {')]:
    assert segment(old,start,end)==segment(new,start,end)
same=lambda s:s[s.index('    let mut data = files.iter().map'):].split('    entries.push(Member { path: "/home"')[0]
assert same(old)==same(new)
assert '"/home", mode: 0o755, body: None' in old and '"/home", mode: 0o755, body: None' in new
print('unchanged: root.ext4/uefi.raw/dual.raw targets, preexisting-file checks, tool guard, assignment of original roles, GPT/FAT/Legacy sources')
# Compare the original and candidate in-memory ustar emitters directly.
# Bodies deliberately do not parse as executable files or as a manifest.
lib=current/'build/installed-root'
rs="""use std::io;
use meridian_root_probe::root_readback::Member;
use meridian_installed_root::system_manifest::{LAYOUT,MANIFEST_MODE,MANIFEST_PATH,SIZE};
"""+func(new,'require')+func(new,'layout')
for tag,s,extra in [('before',old,''),('after',new,', "/home"')]:
    rs+='mod '+tag+' { use super::*;\n'+func(s,'archive')
    rs+='pub fn inert(rows:&[Member]) -> Vec<u8> {archive(rows'+extra+').unwrap()} }\n'
rs+="""
fn main() {
    let files=(0..8+usize::from(cfg!(os_installed_command))).map(|n|format!("note {n}").into_bytes()).collect::<Vec<_>>();
    let members=layout(&files,&[b'!';SIZE]).unwrap();
    let before=before::inert(&members);
    let after=after::inert(&members);
    assert!(before==after && members.len()==19+usize::from(cfg!(os_installed_command)));
    print!("{} {}",members.len(),before.len());
}
"""
libc=ctypes.CDLL(None,use_errno=True)
with tempfile.TemporaryDirectory() as d:
    wd=Path(d).resolve()
    for opt in [[],['--cfg','os_installed_command']]:
        exe=wd/'inert'
        subprocess.run(['rustc','--edition=2021','-Dwarnings',*opt,
            '--extern','meridian_root_probe='+str(lib/'libmeridian_root_probe_login.rlib'),
            '--extern','meridian_installed_root='+str(lib/'libmeridian_installed_root.rlib'),
            '-','-o',exe],input=rs.encode(),check=True)
        print('ordinary layout: entries, bytes =',subprocess.check_output([exe]).decode(),'before=after')
        exe.unlink()
    fd=libc.inotify_init1(os.O_NONBLOCK|os.O_CLOEXEC)
    assert fd>=0 and libc.inotify_add_watch(fd,os.fsencode(wd),0x1c0)>=0
    count=0
    labels=['11111111-1111-1111-1111-111111111111','22222222-2222-2222-2222-222222222222']
    for tail in [
        ['--root-image'],['--root-image','extra'],['--target-layout'],
        *([flag,*labels,*geometry] for flag in ['--uefi-image','--dual-image'] for geometry in [
            ['262144','129024'],['393216','129024','260096'],['393216','129024'],['0','0']])
    ]:
        for data in [b'',b'not a plan\n',b'x'*513]:
            out=[]
            for src in [base,current]:
                exe=src/'build/installed-root/mrd-installed-programs'
                r=subprocess.run([exe,'verify-system','1','0'*64,*tail],input=data,cwd=wd,capture_output=True)
                assert r.returncode==1 and not r.stdout and r.stderr and not list(wd.iterdir())
                if len(tail)==1 or tail[-1] in ['129024','260096'] and not (len(tail)==5 and tail[-2]=='393216'):
                    assert b'invalid deployment plan syntax' in r.stderr or b'plan exceeds' in r.stderr
                out.append((r.returncode,r.stdout,r.stderr))
            assert out[0]==out[1]
            count+=1
    try: os.read(fd,4096)
    except BlockingIOError: pass
    else: raise AssertionError('unexpected path creation or rename')
    os.close(fd)
    print(f'original vs candidate: {count} matched CLI pairs; identical stdout/stderr/status; creates=0')
