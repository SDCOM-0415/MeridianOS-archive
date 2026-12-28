"""Regular files only, empty test volumes only. Linux user, Python 3.11+."""
import hashlib, io, os, re, resource, stat, subprocess, sys, tarfile, tempfile
from pathlib import Path

if not __debug__ or os.geteuid() == 0: raise SystemExit("need non-root and assertions")
os.umask(0o077)
resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
TOOLS, BUILD = (Path(s).resolve(strict=True) for s in sys.argv[1:3])
MODE = sys.argv[3]
if MODE not in ('normal', 'faults', 'before', 'after'): raise SystemExit('mode?')
ENV = dict(os.environ, MKE2FS_CONFIG=str(TOOLS/'etc/mke2fs.conf'),
           LD_LIBRARY_PATH=str(TOOLS/'usr/lib/x86_64-linux-gnu'), LC_ALL='C',
           E2FSPROGS_FAKE_TIME='1798050328')
LENGTH = 64 * 1024 * 1024

def check(path):
    m = path.lstat()
    assert stat.S_ISREG(m.st_mode) and stat.S_IMODE(m.st_mode) == 0o600
    assert m.st_nlink == 1 and m.st_uid == os.geteuid() and m.st_size == LENGTH
    return m.st_ino

def cmd(tool, wd, args, data=b''):
    image = wd/args[-1]
    ino = check(image)
    p = subprocess.run([TOOLS/'usr/sbin'/tool, *args], input=data, cwd=wd,
                       capture_output=True, env=ENV)
    assert check(image) == ino
    if p.returncode:
        print(tool, p.returncode, p.stdout.decode(errors='replace'), p.stderr.decode(errors='replace'))
        raise RuntimeError("e2fsprogs failed")
    if tool == "debugfs": assert p.stderr.startswith(b'debugfs ') and p.stderr.count(b'\n') == 1, p.stderr
    if tool == "e2fsck": assert b"Pass 5:" in p.stdout
    return p.stdout

def hashes(paths):
    def sha(path):
        check(path)
        with path.open('rb') as f: return hashlib.file_digest(f, 'sha256').hexdigest()
    return [sha(p) for p in paths]

def blank(wd, home, split):
    path = wd/('h.img' if home else 'r.img')
    with path.open('xb') as f: f.truncate(LENGTH)
    tag = '4' if home else '2'
    uuid = '-'.join(tag*k for k in (8,4,4,4,12))
    spec = ['-q','-t','ext4','-U',uuid,'-L','MRDTEST','-b','4096','-I','256','-N','4096',
            '-E','root_owner=0:0,root_perms=0755,lazy_itable_init=0,nodiscard',
            '-O','none,filetype,extent,64bit,extra_isize,metadata_csum,ext_attr,has_journal',
            '-J','size=4']
    buf = io.BytesIO()
    if not home:
        with tarfile.open(fileobj=buf,mode='w',format=tarfile.USTAR_FORMAT) as out:
            dirs = [('accounts',0o700),('home',0o755)]
            if split: dirs += [(f'pad{k}',0o755) for k in range(3)]
            for name,mode in dirs:
                m = tarfile.TarInfo(name+'/')
                m.type, m.mode, m.uid, m.gid, m.mtime = tarfile.DIRTYPE, mode, 0, 0, 1798050328
                out.addfile(m)
        spec += ['-d','-']
    cmd('mke2fs', wd, [*spec, path.name], buf.getvalue())
    cmd('e2fsck', wd, ['-fn', path.name])
    return path

def inspect(wd, paths, split):
    def view(i, query): return cmd('debugfs', wd, ['-R',query,paths[i].name])
    for p in paths:
        msg = cmd('e2fsck', wd, ['-fn',p.name])
        print(p.name, 'fsck=0', msg.splitlines()[-1].decode())
    entries = view(0,'ls -p /accounts').strip().splitlines()
    assert len(entries) == 3 and entries[-1] == (b'/17' if split else b'/14') + b'/100600/0/0/account/120/', entries
    b = len(paths) == 2
    record = view(0,'cat /accounts/account')
    assert len(record) == 120 and record[:5] == b'MFAC\1' and record[5] == 1+b
    assert record[6:8] == b'\1\0' and int.from_bytes(record[8:16],'little') == 510001
    assert int.from_bytes(record[16:20],'little') == int.from_bytes(record[20:24],'little') == 1000
    assert int.from_bytes(record[24:32],'little') == 0o700
    assert record[32:64] == bytes([0x11])*16 + bytes([0x22])*16
    assert record[64:96] == (bytes([0x33])*16 + bytes([0x44])*16 if b else bytes(32))
    assert record[96:] == b'sample7' + bytes(17)
    if b: assert len(view(0, 'ls -p /home').strip().splitlines()) == 2
    base = '/' if b else '/home/'
    children = view(-1, 'ls -p '+base).strip().splitlines()
    assert len(children) == (4 if b else 3)
    assert children[-1] == (b'/12' if b else b'/18' if split else b'/15') + b'/040700/1000/1000/sample7//'
    assert len(view(-1,'ls -p '+base+'sample7').strip().splitlines()) == 2
    xattrs = view(-1,'ea_list '+base+'sample7').decode().strip().splitlines()
    assert len(xattrs) == 2 and xattrs[1].strip() == 'trusted.meridian.home (8) = ' + record[8:16].hex(' ')
    print('debugfs: MFAC-v1 bytes=120 locked=1 record=0:0/0600 home=1000:1000/0700 empty=yes claim=match',
          'covered-root-home=empty' if b else 'embedded-home')

def on_disk(wd, home, split):
    # Preserve bytes but keep holes, including the clean tail of the journal.
    # Only the tiny, known empty templates generated in this invocation.
    with tempfile.TemporaryDirectory(prefix='locked-template-') as tmp:
        image = blank(Path(tmp), home, split)
        dest = wd/image.name
        zero = bytes(4096)
        pages = 0
        with dest.open('xb') as out, image.open('rb') as inp:
            out.truncate(LENGTH)
            for i in range(LENGTH//4096):
                page = inp.read(4096)
                assert len(page) == 4096
                if page != zero:
                    pages += 1
                    assert pages <= 96
                    out.seek(4096*i)
                    out.write(page)
            out.flush()
            os.fsync(out.fileno())
        assert hashes([image]) == hashes([dest])
        return dest

def sample(exe, layout, cases):
    local = MODE == 'normal' and sys.argv[4:] == ['--sparse-local']
    make = on_disk if local else blank
    with tempfile.TemporaryDirectory(prefix='locked-sample-',dir='.' if local else None) as tmp:
        wd = Path(tmp)
        assert stat.S_IMODE(wd.stat().st_mode) == 0o700
        split, b = layout.endswith('s'), layout.startswith('B')
        paths = [make(wd, False, split)]
        if b: paths.append(make(wd, True, False))
        ids = [str(check(p)) for p in paths]
        if MODE == 'normal': original = hashes(paths)
        pids = set()
        for case in cases:
            assert [str(check(p)) for p in paths] == ids
            p = subprocess.run([exe,layout,str(case),*ids], cwd=wd, capture_output=True,
                               close_fds=True, stdin=subprocess.DEVNULL)
            text = p.stdout.decode().strip()
            print(text,flush=True)
            assert [str(check(p)) for p in paths] == ids
            if MODE == 'before':
                # The uncorrected build should fail the new rejection assertion.
                assert p.returncode != 0 and 'Locked(sample7)' in text and 'fault=true' in text, text
                assert b'assertion' in p.stderr and b'left == right' in p.stderr, p.stderr
                print('original: FAIL (unexpected Locked), isolated fixture discarded')
                continue
            if p.returncode:
                print(p.stderr.decode(errors='replace'),flush=True)
                raise RuntimeError(f"unexpected case {case} return {p.returncode}")
            pid = re.search(r'pid=(\d+)',text).group(1)
            assert pid not in pids
            pids.add(pid)
            assert (wd/'isolated').exists() == ('quarantine=true' in text)
            if MODE == 'normal':
                if case == 0: assert original == hashes(paths)
                if case == 1: changed = hashes(paths); assert all(x != y for x,y in zip(changed,original))
                if case > 1: assert changed == hashes(paths)
        if MODE == 'normal':
            inspect(wd, paths, split)
            assert changed == hashes(paths)
            print(f'{layout} processes={len(pids)} unchanged-after-reopen=yes sha256={changed}')
        return len(cases)

print('test', MODE, flush=True)
count = 0
for profile in ('checked','small'):
    print('profile', profile, flush=True)
    exe = BUILD/profile/'test'
    for layout in ('A','B','As','Bs'):
        if MODE == 'normal':
            count += sample(exe,layout,range(7 if layout.startswith('B') else 6))
        else:
            for case in (range(101,134) if MODE == 'faults' else [201,202,203,211,212]):
                if case == 130 and layout.startswith('A'): continue
                count += sample(exe,layout,[case])
print(f'{MODE}: {count} subprocess cases', 'previous failure reproduced' if MODE == 'before' else 'PASS')
