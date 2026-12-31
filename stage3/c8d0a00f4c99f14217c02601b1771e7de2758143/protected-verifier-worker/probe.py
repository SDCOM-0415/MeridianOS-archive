"""Instrument disposable source copies only. No secret bytes are exported."""
from pathlib import Path
import sys,shutil
out=Path(sys.argv[1])
source=Path('src/user/login_password')
to=out/'user/login_password'
to.mkdir(parents=True)
for src in source.glob('*.rs'):
    shutil.copyfile(src,to/src.name)
for f in ('kernel/init_values.rs','vendor/libcperciva/COPYRIGHT'):
    (out/f).parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile('src/'+f,out/f)

p=to/'installed_read.rs'
x=p.read_text()
x+="""
impl Loan {
    pub fn probe_erased(&self) -> bool {
        let p = ptr::from_ref(&self.files).cast::<u8>();
        self.attempted && !self.complete && self.ticket == 0 &&
            (0..size_of::<Files>()).all(|i| unsafe { ptr::read_volatile(p.add(i)) == 0 })
    }
}
"""
p.write_text(x)
p=to/'verifier_v1.rs'
x=p.read_text()
needle='        if received.is_none() || !exact(id) || !reserved(id) {'
assert x.count(needle)==1
x=x.replace(needle,"""        extern "C" {
            fn probe_trip(transfer: u8) -> bool;
            fn probe_scrubbed();
        }
        let probe = received.is_some() && unsafe { probe_trip(access(|s| Some(s.transfers)).unwrap()) };
"""+needle)
needle='            reply.clear();\n            abort(id);'
assert x.count(needle)==1
x=x.replace(needle,"""            reply.clear();
            if probe {
                assert!(match &reply {
                    Reply::Record(loan) => loan.probe_erased(),
                    Reply::Draw(out) => out.iter().all(|b| unsafe { ptr::read_volatile(b) == 0 }),
                });
                unsafe { probe_scrubbed(); }
            }
            abort(id);""")
p.write_text(x)
