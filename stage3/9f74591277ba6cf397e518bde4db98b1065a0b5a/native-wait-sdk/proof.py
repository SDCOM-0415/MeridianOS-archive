from pathlib import Path as P
from hashlib import sha256
import re
def h(f): return sha256(f.read_bytes()).hexdigest()
for d in [P('docs/native-process.md'),P('sdk/BUILDING.md')]:
    text=d.read_text()
    assert text.count('```')%2==0
    local=[s.split('#')[0] for s in re.findall(r'\]\(([^)]+)\)',text) if not s.startswith(('https:','#','http:','mailto:'))]
    assert all((d.parent / name).is_file() for name in local)
    assert all(s in text for s in ['meridian_native_wait_request_v1','meridian_native_deadline_after_ticks_v1'])
    print(d,len(local),'local links')
dist=P('build/sdk-dist')
baseline=P('../baseline')
allowed={'include/meridian/native.h', 'share/meridian/rust/native_v1.rs', 'share/meridian/BUILDING.md'}
def files(d): return {str(p.relative_to(d)):h(p) for p in d.rglob('*') if p.is_file()}
old=files(baseline/dist)
new=files(dist)
assert old.keys()==new.keys() and {f for f in new if old[f]!=new[f]}==allowed
print('SDK files',len(new),'changed',len(allowed))
for name in ['native-init/init','native-mrdsh-command/mrdsh','native-mrdsh-ipc/mrdsh','sdk-dist/lib/libmeridian_bytes_v1.a']:
    current=P('build') / name
    assert current.read_bytes()==(baseline/current).read_bytes()
    print('unchanged',h(current),name)
