"""Local reproduction check, from the private build root after out/base8/copy8.
No QEMU, no production deployment. Run as python3 -I qa/recheck.py."""
from pathlib import Path as P
from subprocess import run, PIPE, STDOUT, check_output
from tempfile import TemporaryDirectory
import re, shutil, sys, hashlib
if not __debug__: raise SystemExit('needs assertions')
root=P.cwd()
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def runpy(d,name,*args,negative=''):
    p=run([sys.executable,'-I',str(d/'qa'/name),*args],cwd=d,stdout=PIPE,stderr=STDOUT,text=True)
    if negative:
        assert p.returncode!=0 and 'AssertionError' in p.stdout and negative in p.stdout
    else:
        assert p.returncode==0,p.stdout
with TemporaryDirectory() as tmp:
    d=P(tmp)
    q=d/'qa'
    q.mkdir()
    for f in ('observe.c','observe.rs','prepare.py','batch.py','copy.patch'):
        shutil.copy(P(__file__).resolve().with_name(f),q/f)
    sha_c=sha(q/'observe.c')
    assert sha(q/'prepare.py')=='3e920fd58603c73ba7d5c1e1b36f392e62fa5634d58273c13a6a30da9892c2fa'
    shutil.copytree(root/'repo/src',d/'repo/src')
    for l in ('A','B'):
        t=P('data')/l/'host_fixture.c'
        (d/t).parent.mkdir(parents=True)
        shutil.copy(root/t,d/t)
    runpy(d,'prepare.py')
    assert sha(q/'observe.c')==sha_c
    for folder in ('out','base8','copy8'):
        if folder!='out':
            runpy(d,'batch.py',folder)
            (d/'work').rename(d/folder)
        actual=d/folder
        for path in actual.rglob('*'):
            if path.is_file():
                assert path.read_bytes()==(root/path.relative_to(d)).read_bytes(),path
        for l in ('A','B'):
            image=root/folder/l
            symbols=(image/'kernel.map').read_text()
            assert set(re.findall(r'\s(os_installed_\w+)\s',symbols))=={
                'os_installed_lookup_v1','os_installed_stop_v1','os_installed_sha256_v1'}
            assert all(' '+s+' ' in symbols for s in ['qa_record','qa_count','qa_observe','os_kernel_main'])
            assert b'.mrdroot' not in check_output(['objdump','-h',image/'BOOTX64.EFI'])
        print(folder,'reproduced source/records; A/B no .mrdroot, only lookup/stop/sha256 installed symbols')
    (q/'copy.patch').write_bytes((q/'copy.patch').read_bytes()+b'\n')
    runpy(d,'batch.py','copy8',negative='assert dig(patchfile)')
    assert (d/'work/stub/src/arch/x86_64/virtio_blk.c').read_bytes()==(d/'repo/src/arch/x86_64/virtio_blk.c').read_bytes()
    print('rejected candidate patch trailing-byte change before applying patch')
    for l in ('A','B'):
        (d/'out').rename(d/('old'+l))
        path=d/'data'/l/'host_fixture.c'
        orig=path.read_text()
        path.write_text(orig.replace('={77,82,','={76,82,',1))
        runpy(d,'prepare.py',negative='assert digest(bytes(')
        assert not (d/'out'/l/'record.c').exists()
        path.write_text(orig)
        print('rejected one-bit synthetic fixture record change before emitting',l,'record')
for f in ['modules.obj','A/record.obj','B/record.obj','reader.obj','partuuid.obj']:
    a=(root/'base8'/f).read_bytes()
    b=(root/'copy8'/f).read_bytes()
    assert a[:4]+a[8:]==b[:4]+b[8:]
def asm(f,symbol):
    s=check_output(['objdump','-dr',root/f],text=True)
    return s.split('<'+symbol+'>:\n',1)[1].split('\n\n',1)[0]
before=asm('base8/storage.obj','request')
after=asm('copy8/storage.obj','request')
assert before.count('\tmemcpy')==2 and not after.count('\tmemcpy')
assert all(x not in after for x in ('%xmm','%ymm','%zmm','%mm'))
assert re.findall(r'\b(os_dma_(?:un)?map_v1|memcpy)\b',before)==['memcpy','os_dma_map_v1','os_dma_unmap_v1','memcpy']
assert re.findall(r'\b(os_dma_(?:un)?map_v1)\b',after)==['os_dma_map_v1','os_dma_unmap_v1']
assert re.findall(r'\bqa_count\b|\bos_ticks\b|check_storage|\bos_log\b',asm('base8/reader.obj','qa_observe'))==[
    'qa_count','os_ticks','check_storage','os_ticks','qa_count','check_storage','os_ticks','qa_count']
print('non-driver QA objects agree except COFF timestamp; request memcpy calls 2 -> 0; no vector registers; PIT call order agrees')
