"""Analyze pairs with the boot as the independent unit."""
from pathlib import Path
from statistics import median
import re
from collections import Counter
q=Path(__file__).resolve().parents[1]
def take(fw,mode,i):
    d=q/'runs'/f'{fw}-B-{mode}-{i}'
    s=(d/'serial.log').read_text(errors='replace')
    r=[int(x) for x in re.findall(r'^ROOTQA: ROW B (\d+)',s,re.M)]
    assert len(r)==8 and s.count('ROOTQA: HALT no publication no services')==1
    return r
for fw in ('uefi','bios'):
    full={m:[take(fw,m,i) for i in range(1,7)] for m in ('low','dense')}
    for mode,pairs in full.items():
        first=[sum(r[:2]) for r in pairs]
        mx=[max(r) for r in pairs]
        counts=Counter(t for r in pairs for t in r)
        print(fw,mode,'FIRST_TWO',first,'MAX_BY_BOOT',mx,'TICK_COUNTS',sorted(counts.items()))
    def delta(fn):
        return [fn(y)-fn(x) for x,y in zip(full['low'],full['dense'])]
    a,b=delta(lambda r:sum(r[:2])),delta(max)
    print(fw,'DENSE_MINUS_LOW','FIRST_TWO',a,'MEDIAN',median(a),'MAX_BY_BOOT',b,'MEDIAN',median(b))
