#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
log=$1
out=$2
mkdir -p "$out"
lib=build/installed-login-password
rustc --edition=2021 --target x86_64-unknown-uefi -Dwarnings --crate-name owner_caller \
    -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp \
    -Ccodegen-units=1 --crate-type=lib --emit=obj -L dependency="$lib" \
    --extern login_password=$lib/liblogin_password.rlib \
    --extern first_account=$lib/libfirst_account.rlib --extern logind=$lib/liblogind.rlib \
    "$here/coff.rs" -o "$out/probe.obj"
python3 - "$log" "$out" "$lib" <<'PY'
from pathlib import Path
import subprocess, sys, shlex
log, out, lib = map(Path, sys.argv[1:])
cmd, = [shlex.split(x) for x in log.read_text().splitlines()
        if x.startswith('lld-link ') and ' /out:build/installed-root/kernel.base ' in x]
assert all(x.startswith('/') or x.startswith('build/') for x in cmd[1:])
cmd = [x for x in cmd if not x.startswith(('/map:', '/out:', '/pdb:', '/debug', '/pdbaltpath:'))]
cmd.extend(['/map:'+str(out/'probe.map'), '/out:'+str(out/'probe.bin'), '/opt:ref',
            '/include:mrd_owner_coff_probe', str(out/'probe.obj')])
cmd.extend(str(lib/f'lib{name}.rlib') for name in ('login_password', 'first_account', 'logind'))
subprocess.run(cmd, check=True)
program = (out/'probe.bin').read_bytes()
notice = Path('src/vendor/libcperciva/COPYRIGHT').read_bytes()
assert notice == (lib/'COPYRIGHT').read_bytes() and program.count(notice) == 1
print('COFF retained exact libcperciva COPYRIGHT: 1')
mapping = (out/'probe.map').read_text()
for sym in ('mrd_owner_coff_probe','os_installed_login_records_v1', 'os_installed_load_login_v1',
            'libcperciva_SHA256_Buf','mrd_login_pbkdf2_sha256_v1','mrd_login_compare_v1',
            'br_sha256_init','br_sha256_out'):
    matches = [x for x in mapping.splitlines() if (' '+sym+' ') in x]
    assert len(matches)==1, (sym, matches)
    print(sym, matches[0].split()[0], matches[0].split()[-1])
print('COFF linked against installed-root-base inputs, not executed; no owner registered')
PY
