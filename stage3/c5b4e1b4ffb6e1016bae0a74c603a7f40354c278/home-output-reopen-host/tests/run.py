"""Host-only output checks. No device/image path is accepted."""
import hashlib
import io
import os
import re
import resource
import select
import stat
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

if not __debug__ or os.geteuid() == 0:
    raise SystemExit("Use non-root Python 3.11+ with assertions")
os.umask(0o077)
resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
TOOLS, BUILD = (Path(p).resolve(strict=True) for p in sys.argv[1:3])
MODE = sys.argv[3]
assert MODE in ('normal', 'faults', 'stale')
ENV = dict(os.environ, LC_ALL='C', E2FSPROGS_FAKE_TIME='1798050328',
           MKE2FS_CONFIG=str(TOOLS/'etc/mke2fs.conf'),
           LD_LIBRARY_PATH=str(TOOLS/'usr/lib/x86_64-linux-gnu'))
LENGTH = 64*1024*1024
FIRST, EXTRA, SHORT = b'hello\n', b'world\n', '子午\n'.encode()
PATTERN = bytes(range(256))*16
WHEN = 1798050438


def info(path):
    m = path.lstat()
    assert stat.S_ISREG(m.st_mode) and m.st_uid == os.geteuid()
    assert stat.S_IMODE(m.st_mode) in (0o400, 0o600)
    assert m.st_nlink == 1 and m.st_size == LENGTH
    return m.st_ino


def sha(path):
    info(path)
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def command(tool, path, *args, data=b''):
    inode = info(path)
    p = subprocess.run([TOOLS/'usr/sbin'/tool, *args, path.name], cwd=path.parent,
                       env=ENV, input=data, capture_output=True)
    assert info(path) == inode
    if p.returncode:
        print(tool, p.returncode, p.stdout.decode(errors='replace'), p.stderr.decode(errors='replace'))
        raise RuntimeError('unexpected e2fsprogs failure')
    if tool == 'debugfs':
        assert p.stderr.startswith(b'debugfs ') and p.stderr.count(b'\n') == 1, p.stderr
    if tool == 'e2fsck':
        assert b'Pass 5:' in p.stdout
    return p.stdout


def format_empty(wd, home):
    path = wd/('h.img' if home else 'r.img')
    with path.open('xb') as f:
        f.truncate(LENGTH)
    uuid = '-'.join(('4' if home else '2')*n for n in (8, 4, 4, 4, 12))
    args = ['-q', '-t', 'ext4', '-U', uuid, '-L', 'MRDTEST', '-b', '4096',
            '-I', '256', '-N', '4096', '-J', 'size=4',
            '-E', 'root_owner=0:0,root_perms=0755,lazy_itable_init=0,nodiscard',
            '-O', 'none,filetype,extent,64bit,extra_isize,metadata_csum,ext_attr,has_journal']
    seed = io.BytesIO()
    if not home:
        # Formatter's stdin only, no archive of the test output.
        with tarfile.open(fileobj=seed, mode='w', format=tarfile.USTAR_FORMAT) as out:
            for name, perm in [('accounts', 0o700), ('home', 0o755)]:
                m = tarfile.TarInfo(name+'/')
                m.type, m.mode, m.uid, m.gid, m.mtime = tarfile.DIRTYPE, perm, 0, 0, 1798050328
                out.addfile(m)
        args += ['-d', '-']
    command('mke2fs', path, *args, data=seed.getvalue())
    command('e2fsck', path, '-fn')
    return path


def image(wd, home):
    if MODE == 'faults':
        return format_empty(wd, home)
    # Sparse copy of a freshly formatted EMPTY volume only. Regular files
    # live on the working-directory filesystem for the normal series.
    with tempfile.TemporaryDirectory(prefix='format-home-') as d:
        orig = format_empty(Path(d), home)
        dst = wd/orig.name
        with orig.open('rb') as inp, dst.open('xb') as out:
            out.truncate(LENGTH)
            for i in range(LENGTH//4096):
                page = inp.read(4096)
                assert len(page) == 4096
                if any(page):
                    out.seek(i*4096)
                    out.write(page)
            out.flush()
            os.fsync(out.fileno())
        assert sha(dst) == sha(orig)
        return dst


def view(path, request):
    return command('debugfs', path, '-R', request)


def check_file(path, stem, want, inode, gen, version, at):
    name = stem + '/report.txt'
    assert view(path, 'cat '+name) == want
    listing = view(path, 'ls -p '+stem).strip().splitlines()
    assert len(listing) == 3 and listing[-1] == f'/{inode}/100600/1000/1000/report.txt/{len(want)}/'.encode()
    report = view(path, 'stat '+name).decode()
    assert f'Generation: {gen}' in report, report
    match = re.search(r'Version:\s+0x(\w+):([0-9a-f]+)', report)
    assert match and int(''.join(match.groups()), 16) == version, report
    assert re.search(r'Links:\s+1\s+Blockcount:\s+8\b', report), report
    for t in ('ctime', 'mtime'):
        assert f'{t}: 0x{at:08x}:00000000' in report, report
    blocks = view(path, 'blocks '+name).split()
    assert len(blocks) == 1 and 4 <= int(blocks[0]) < LENGTH//4096
    block = int(blocks[0])
    with path.open('rb') as f:
        assert os.pread(f.fileno(), 4096, block*4096) == want.ljust(4096, b'\0')
    return block


class Trial:
    def __init__(self, wd, profile, layout):
        self.wd, self.layout, self.profile = wd, layout, profile
        self.b = layout == 'B'
        self.pids = set()
        self.stem = '/sample7' if self.b else '/home/sample7'
        self.paths = [image(wd, False)]
        if self.b:
            self.paths.append(image(wd, True))
        self.ids = [str(info(p)) for p in self.paths]
        self.invoke(1, seed=True)
        self.invoke(2, seed=True)
        self.root, self.data = self.paths[0], self.paths[-1]
        if self.b:
            self.root.chmod(0o400)
            assert len(view(self.root, 'ls -p /home').strip().splitlines()) == 2
        self.root_sum = sha(self.root)
        self.catalogue = view(self.root, 'cat /accounts/account')
        assert len(self.catalogue) == 120 and self.catalogue[:5] == b'MFAC\1'
        assert self.catalogue[5:8] == bytes([1+self.b, 1, 0])
        assert self.catalogue[96:] == b'sample7'+bytes(17)
        assert len(view(self.data, 'ls -p '+self.stem).strip().splitlines()) == 2
        self.before = sha(self.data)
        self.block, self.expected = None, None

    def invoke(self, case, seed=False):
        exe = BUILD/'seed'/self.profile/'test' if seed else BUILD/self.profile/'output'
        assert [str(info(p)) for p in self.paths] == self.ids
        p = subprocess.run([exe, self.layout, str(case), *self.ids], cwd=self.wd,
                           input=b'', close_fds=True, capture_output=True)
        assert [str(info(path)) for path in self.paths] == self.ids
        line = p.stdout.decode().strip()
        print('seed' if seed else 'tx', line, flush=True)
        if p.returncode:
            print(p.stderr.decode(errors='replace'), flush=True)
            raise RuntimeError(f'case {case}: exit {p.returncode}')
        pid = re.search(r'pid=(\d+)', line).group(1)
        assert pid not in self.pids
        self.pids.add(pid)
        if seed:
            assert 'Locked(sample7)' in line
        else:
            assert (self.wd/'isolated').exists() == (case > 30)
            if self.b:
                assert stat.S_IMODE(self.root.stat().st_mode) == 0o400
                assert sha(self.root) == self.root_sum
        return line

    def confirmed(self, case, expected=None):
        self.verify(case, self.invoke(case), expected)

    def interleave(self, case, winner, expected):
        # No overlap of media I/O. Process one retains a private Writer but
        # has released both files. Process two alone commits the new bytes.
        assert [str(info(p)) for p in self.paths] == self.ids
        with subprocess.Popen([BUILD/self.profile/'output', self.layout, str(case), *self.ids],
                              cwd=self.wd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, close_fds=True) as p:
            try:
                assert select.select([p.stdout], [], [], 30)[0]
                assert p.stdout.readline() == b'staged no-lock\n'
                assert sha(self.data) == self.before
                self.confirmed(winner, expected)
                out, err = p.communicate(b'resume\n', timeout=30)
            finally:
                if p.poll() is None:
                    p.kill()
                    p.wait()
        print('stale', out.decode().strip(), flush=True)
        assert p.returncode == 0, err
        assert [str(info(p)) for p in self.paths] == self.ids
        assert not (self.wd/'isolated').exists() and str(p.pid) not in self.pids
        assert f'pid={p.pid} '.encode() in out and b'Err(Rejected(9))' in out
        self.pids.add(str(p.pid))
        self.verify(case, out.decode(), None)

    def verify(self, case, line, expected):
        after = sha(self.data)
        if expected is None:
            assert 'Err(Rejected(' in line or ('Ok(None)' in line and case in (10, 11))
            assert after == self.before
        else:
            assert 'Ok(Some(Receipt' in line and after != self.before
            self.expected = expected
            self.before = after
        # No handles, page buffers, read grants or receipts passed to this
        # new metadata-only process, or to the external filesystem readers.
        self.invoke(0)
        assert view(self.root, 'cat /accounts/account') == self.catalogue
        if self.b:
            assert len(view(self.root, 'ls -p /home').strip().splitlines()) == 2
        want, gen, version, at = self.expected
        block = check_file(self.data, self.stem, want, 13 if self.b else 16, gen, version, at)
        assert self.block in (None, block)
        self.block = block
        for path in self.paths:
            command('e2fsck', path, '-fn')
        assert after == sha(self.data)
        if self.b:
            assert sha(self.root) == self.root_sum
        print(f'{self.layout} closed case={case} fsck={len(self.paths)}x0 stable=yes '
              f'bytes={len(want)} block={block} version={version} payload={hashlib.sha256(want).hexdigest()} '
              f'volume={after} B-root={self.root_sum if self.b else "-"}', flush=True)

    def fault(self, case):
        result = self.invoke(case)
        assert 'Err(Unconfirmed(' in result and 'isolated=true' in result and 'Receipt' not in result
        # A one-off read-only postmortem, never a live Meridian reader,
        # retry, release, replay, or repair of an unconfirmed image.
        if case % 10 in (8, 0):
            before = sha(self.data)
            want = FIRST if case <= 40 else FIRST + EXTRA if case <= 50 else SHORT
            assert view(self.data, 'cat '+self.stem+'/report.txt') == want
            assert before == sha(self.data)
            print(f'{self.layout} forensic-only case={case} isolated=yes bytes={len(want)} '
                  'visible=new confirmed=no', flush=True)


def run(profile, layout, cases):
    local = None if MODE == 'faults' else '.'
    with tempfile.TemporaryDirectory(prefix='locked-sample-home-', dir=local) as d:
        t = Trial(Path(d), profile, layout)
        if MODE == 'stale':
            t.interleave(25, 1, (FIRST, 52001, 1, WHEN))
            t.interleave(26, 2, (FIRST+EXTRA, 52001, 2, WHEN+1))
            t.interleave(27, 3, (PATTERN, 52001, 3, WHEN+2))
            assert len(t.pids) == 14
            print(f'{profile} {layout} stale=3 winners=3 independent-pids={len(t.pids)}')
            return 6
        for case in cases:
            if case > 30:
                t.fault(case)
            else:
                t.confirmed(case, {
                    1: (FIRST, 52001, 1, WHEN),
                    2: (FIRST+EXTRA, 52001, 2, WHEN+1),
                    3: (PATTERN, 52001, 3, WHEN+2),
                    5: (SHORT, 52001, 4, WHEN+3),
                    6: (SHORT+PATTERN[len(SHORT):], 52001, 5, WHEN+4),
                    7: (FIRST, 52007, 1, WHEN)
                }.get(case))
        print(f'{profile} {layout} transactions={len(cases)} independent-pids={len(t.pids)}')
        return len(cases)


total = 0
for flavor in ('checked', 'small'):
    for kind in ('A', 'B'):
        print(MODE, flavor, kind, flush=True)
        if MODE == 'normal':
            total += run(flavor, kind, [1, *range(10, 25), 2, 3, 4, 5, 6])
            total += run(flavor, kind, [7])
        elif MODE == 'stale':
            total += run(flavor, kind, [])
        else:
            for n in range(31, 61):
                total += run(flavor, kind, [n] if n <= 40 else [1, n])
print(MODE, 'transactions', total, 'PASS')
