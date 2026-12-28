"""Source-only boundary checks; no registration, target execution, or device access."""
from pathlib import Path
import re, sys
if not __debug__: sys.exit("Use Python with assertions enabled")
base,src = map(Path,sys.argv[1:])
listed = ['docs/installed-system.md','src/kernel/installed_authority.rs',
          'src/kernel/installed_children.rs','src/kernel/installed_providers.rs']
def paths(root):
    return {f.relative_to(root).as_posix() for d in ['src','include','docs','sdk']
            for f in (root/d).rglob('*') if f.is_file()}
assert paths(base)==paths(src)
changed = sorted(p for p in paths(src) if (base/p).read_bytes()!=(src/p).read_bytes())
assert changed==listed
print('changed', *changed)
topic = (src/listed[0]).read_text().split('### 部署授权与监督')[1].split('### 一次提交')[0]
links = re.findall(r'\]\(([^()]+)\)',topic)
assert len(links)==4 and all((src/'docs'/s).is_file() for s in links)
assert '仅对 logind 在映射封存前' in topic
print('theme links',len(links),'ok')
sources='\n'.join(p.read_text() for p in (src/'src').rglob('*')
                  if p.suffix in {'.rs','.c','.cpp','.h'})
for name in ['os_process_boot_credentials_v1','os_process_login_source_v1','os_console_vault_v1']:
    hits=[l.strip() for l in sources.splitlines() if re.search(r'\b'+name+r'\s*\(',l)]
    assert len(hits)==2
    assert sum('fn '+name in l for l in hits)==1
    assert sum(l.startswith('bool '+name) and l.endswith(';') for l in hits)==1
    print(name,'declaration and definition only')
children=(src/listed[2]).read_text()
assert children.index('commit(owner);') < children.index('!authority::committed_login(&grant)') < children.index('if !os_user_space_installed_seal_v1(')
assert children.index('if !early { commit(owner); }') < children.index('*child = pid;') < children.index('os_scheduler_init_finish_v1(task,target,true);')
assert children.index('crate::os_user_space_destroy_v1(staging(token))') < children.index('crate::os_thread_wake_v1(parent.owner.task,queue(),false)')
assert 'Service::open_installed(None, entry.tick_hz)' in (src/'src/user/logind/native.rs').read_text()
print('source order: resident commit-check-seal; late commit before ledger; staging abort before wake; logind unassigned')
