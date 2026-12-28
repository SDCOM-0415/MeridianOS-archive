from hashlib import sha256
from pathlib import Path as P
import re

def digest(p):
    return sha256(p.read_bytes()).hexdigest()
def files(p):
    return {str(f.relative_to(p)):digest(f) for f in p.rglob('*') if f.is_file()}
for name in ('BUILD.md','docs/native-process.md','sdk/BUILDING.md'):
    path=P(name)
    text=path.read_text()
    assert text.count(chr(96)*3)%2==0
    links=[s.split('#')[0] for s in re.findall(r'\]\(([^)]+)\)',text)
           if not s.startswith(('https:','http:','mailto:','#'))]
    assert all((path.parent/s).exists() for s in links),[s for s in links if not (path.parent/s).exists()]
    print(name,'relative paths',len(links))
assert '### 从原生启动记录顺序读取参数' in P('sdk/BUILDING.md').read_text()
assert '### 独立构建与部署' in P('docs/installed-system.md').read_text()
base=P('../baseline')
for dist in ('sdk-dist','sdk-sysroot/usr','sdk-lines'):
    path=P('build')/dist
    old=files(base/path)
    new=files(path)
    rust=('' if dist=='sdk-lines' else 'share/meridian/')+'rust/native_args_v1.rs'
    add={'include/meridian/native_args.h',rust}
    changed=set() if dist=='sdk-lines' else {'share/meridian/BUILDING.md'}
    assert set(new)-set(old)==add and not set(old)-set(new)
    assert {n for n in old if old[n]!=new[n]}==changed
    for f in add:
        assert new[f]==digest(P('sdk')/f.replace('share/meridian/',''))
    print(dist,len(old),'->',len(new),'added',sorted(add),'changed',sorted(changed))
for filename in ('native-init/init','native-mountd/mountd','native-deviced/deviced',
        'native-logind/logind','native-mrdsh/mrdsh','native-mrdsh-command/mrdsh',
        'native-mrdsh-ipc/mrdsh','sdk-dist/lib/libmeridian_bytes_v1.a'):
    path=P('build')/filename
    assert path.read_bytes()==(base/path).read_bytes()
    print('unchanged',digest(path),filename)
for filename in ('native-mrdargs/mrdargs','native-mrdargs-ipc/mrdargs'):
    path=P('build')/filename
    assert 0<path.stat().st_size<=8192 and path.stat().st_mode&0o777==0o444
    assert path.read_bytes()!=(base/path).read_bytes()
    print('changed',digest(path),path.stat().st_size,filename)
