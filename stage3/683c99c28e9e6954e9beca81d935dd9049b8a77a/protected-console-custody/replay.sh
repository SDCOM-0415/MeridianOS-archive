#!/bin/bash
# Supplemental tests run against the same product and an extended host
# fixture only. Pass the directory containing host.sh and its siblings.
set -eu
umask 077
t=$(mktemp -d)
trap 'rm -rf -- "$t"' EXIT
for file in host.sh host.rs host.c fixture.py probe.py; do cp "$1/$file" "$t/"; done
python3 - "$t/host.rs" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]);s=p.read_text()
s=s.replace('assert_eq!(WITHDRAW.fetch_add(1,SeqCst),0);',
    'assert_eq!(WITHDRAW.fetch_add(1,SeqCst)+1,r.sequence.get() as usize);')
needle='    // A malformed challenge'
assert s.count(needle)==1
s=s.replace(needle,'''    if (189..=195).contains(&m) {
        context(17);cancel(1);cancel(1);
        assert_eq!(withdraws(),1);stage(0);
        window(Some(Window::Collect(binding)));
        assert!(begin());
        input(m,secret);
        let second=AttemptId{request:Request{service:binding.service,sequence:n(2)},..id};
        let challenge=Challenge{request:second.request,..c};
        reserve(second);
        assert_eq!(capture(2,3100),8);stage(1);
        assert!(submit(2));stage(2);
        match m {
            189=>{callback(0,1,3100);cancel(1);},
            190=>{callback(1,1,3100);},
            191=>{assert!(!submit(1));},
            192=>{*JOB.lock().unwrap()=Some(id);context(18);assert!(!checked(&c));},
            193=>{*JOB.lock().unwrap()=Some(id);context(18);assert!(!checked(&challenge));},
            194=>{clock_at(3099);callback(0,1,3100);},
            195=>{*JOB.lock().unwrap()=Some(AttemptId{worker:n(23),..id});
                  context(23);assert!(!checked(&c));},
            _=>unreachable!()
        }
        assert_eq!(withdraws(),1);stage(2);
        *JOB.lock().unwrap()=Some(second);
        context(18);assert!(checked(&challenge));stage(5);assert_eq!(count(),1);
        context(17);cancel(1);stage(5);assert_eq!(withdraws(),1);
        cancel(2);stage(0);assert_eq!(withdraws(),2);
        context(18);assert!(!checked(&challenge));assert_eq!(count(),1);
        return finish_test(&b,&w);
    }
'''+needle)
p.write_text(s)
PY
bash "$t/host.sh" 189 190 191 192 193 194 195
