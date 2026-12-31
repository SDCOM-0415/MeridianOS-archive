#!/usr/bin/env python3
"""Verify the link-only probe's preflight call targets; no process launch or deployment."""
import re, subprocess, sys
from pathlib import Path
p = Path(sys.argv[1])
previous = len(sys.argv) == 3 and sys.argv[2] == "before"
mapping = (p/'probe.map').read_text()
pairs = re.findall(r'^\s+[0-9a-f]+:[0-9a-f]+\s+(\S+)\s+([0-9a-f]+)\s+', mapping, re.M)
symbols = {name:int(addr,16) for name, addr in pairs}
pre, = [addr for name,addr in symbols.items() if 'installed_v19preflight' in name]
stop = min(addr for addr in symbols.values() if addr > pre)
dump = subprocess.check_output(['llvm-objdump','-d',f'--start-address={hex(pre)}',
                                f'--stop-address={hex(stop)}',str(p/'probe.bin')], text=True)
targets = [int(x,16) for x in re.findall(r'\bcallq?\s+0x([0-9a-f]+)\b',dump)]
std, guard = (targets.count(symbols[name]) for name in ('memcmp','mrd_login_compare_v1'))
print(f"preflight: ordinary memcmp={std}, fixed comparator={guard}")
assert (std,guard) == ((2,0) if previous else (0,2))
assert 'liblogin_password:bytes.obj' in next(x for x in mapping.splitlines() if ' memcmp ' in x)
assert 'liblogin_password:crypto_verify_bytes.obj' in next(x for x in mapping.splitlines() if ' mrd_login_compare_v1 ' in x)
