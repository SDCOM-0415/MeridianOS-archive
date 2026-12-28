"""Select real, side-effect-free queue/check sections for a standalone value harness."""
from pathlib import Path
import subprocess, sys
qa=Path('.qa')
variant=sys.argv[1]
assert variant in ('before','after')
mode=sys.argv[2]
assert mode in ('s','2')
candidate=variant=='after'
module=Path('src/kernel/installed_mount_trace.rs') if candidate else qa/'old.rs'
child=Path('src/kernel/installed_child_io.rs') if candidate else qa/'old-io.rs'
io=child.read_text()
def part(start,stop):
    begin=io.index(start)
    return io[begin:io.index(stop,begin)]
parts={
'TRACE':module.read_text(),
'EXCHANGE':part('#[derive(Clone, Copy)]\nstruct Exchange','    fn complete('),
'SELECTED':part('    fn selected(&self)','unsafe extern "C" fn pending()'),
'PENDING':part('unsafe extern "C" fn pending()', 'unsafe extern "C" fn finish('),
'POLL':'mod inner {\nuse super::*;\n'+part('pub(super) fn poll()','fn complete_poll(')+'}\n',
'PLACE':part('        let x = Exchange { caller,n,address:plan.address','        let rc = unsafe { crate::os_thread_park_v1(')
}
h=(qa/'split.rs.in').read_text()
for k,v in parts.items():
    assert h.count('__'+k+'__')==1
    h=h.replace('__'+k+'__',v)
name=qa/('split-'+variant+'-'+mode)
src=name.with_suffix('.rs')
src.write_text(h)
args=['rustc','--edition=2021','-Dwarnings','-Copt-level='+mode,'-Ccodegen-units=1','--cfg','os_installed_mount_trace']
if candidate: args+=['--cfg','candidate']
subprocess.run(args+[str(src),'-o',str(name)],check=True)
subprocess.run([str(name)],check=True)
