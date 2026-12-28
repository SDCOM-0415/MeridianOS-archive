#!/usr/bin/env bash
# Static cross-link check only, never launch a target or issue a deployment.
# Arguments: old and candidate shell manifests from build.sh.
set -euo pipefail
args=(-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1)
for front in '' -command -output -ipc; do
  opts=()
  if [[ -n $front ]]; then opts+=(INSTALLED_COMMAND=1); fi
  if [[ $front == -output ]]; then opts+=(INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1); fi
  if [[ $front == -ipc ]]; then opts+=(INSTALLED_COMMAND_IPC=1); fi
  for query in '' -hostname -uptime -hostname-uptime; do
    flags=()
    if [[ $query == *-hostname* ]]; then flags+=(INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1); fi
    if [[ $query == *-uptime ]]; then flags+=(INSTALLED_MONOTONIC=1); fi
    make "${args[@]}" "${opts[@]}" "${flags[@]}" installed-root-programs
    python3 - "$1" "$2" "native-mrdsh$front$query/mrdsh" <<'PY'
import sys, struct, hashlib
from pathlib import Path
old, new, shell=sys.argv[1:]
def load(filename):
    x={p:bytes.fromhex(d) for d,p in map(str.split,Path(filename).read_text().splitlines()) if p.endswith('/mrdsh')}
    assert len(x)==len(set(x.values()))==16
    return x
base=load(old)
next_=load(new)
assert base.keys()==next_.keys() and not set(base.values())&set(next_.values())
root=Path('build')
elf=(root/shell).read_bytes()
assert next_[shell]==hashlib.sha256(elf).digest()
assert (b'mrdsh: hostname unavailable\n' in elf)==('-hostname' in shell)
assert (b'mrdsh: uptime unavailable\n' in elf)==('-uptime' in shell)
template=(root/'installed-root/kernel.base').read_bytes()
offline=(root/'installed-root/mrd-installed-programs').read_bytes()
for data in (template,offline):
    assert not any(d in data for d in base.values())
    assert [name for name,d in next_.items() if d in data]==[shell]
hdr=struct.unpack_from('<I',template,60)[0]
assert template[hdr:hdr+4]==b'PE\0\0'
sections=struct.unpack_from('<H',template,hdr+6)[0]
start=hdr+24+struct.unpack_from('<H',template,hdr+20)[0]
slots=[struct.unpack_from('<8sIIII',template,start+40*i) for i in range(sections)]
(_,logical,_,raw,off),=[s for s in slots if s[0]==b'.mrdroot']
assert logical==256 and raw==512 and template[off:off+raw]==bytes(raw)
print('paired',shell,'ELF',len(elf),'template',len(template),'zero-root=256/512 shell=1/16 prior=0/16')
PY
  done
done
