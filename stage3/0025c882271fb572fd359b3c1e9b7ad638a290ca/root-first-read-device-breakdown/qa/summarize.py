from pathlib import Path
import statistics as S
import re
seq=Path(__file__).resolve().parents[1]
def med(x): return round(S.median(x), 1)
def summary_group(fw,l):
    rows=[]; floors=[]
    for rep in (1,2):
        d=seq/'runs'/f'{fw}-{l}-{rep}'
        s=(d/'serial.log').read_text(errors='replace')
        r=[list(map(int,line.split()[3:])) for line in s.splitlines() if line.startswith('ROOTQA: ROW '+l+' ')]
        assert len(r)==8 and all(len(x)==29 for x in r)
        rows+=r
        floors.append(int(re.search(r'tsc_pair_floor=(\d+)',s)[1]))
    def series(fn): return med([fn(r) for r in rows])
    metrics=[min(r[0] for r in rows),max(r[0] for r in rows),
      series(lambda r:100*r[11]/r[1]),series(lambda r:100*r[20]/r[1]),
      series(lambda r:100*(r[16]+r[25])/r[1]),series(lambda r:100*(r[18]+r[27])/r[1]),
      max(100*max(r[17],r[26])/r[1] for r in rows),max(100*max(r[19],r[28])/r[1] for r in rows),
      max(100*max(r[17],r[26])/(r[16]+r[25]) for r in rows),max(100*max(r[19],r[28])/(r[18]+r[27]) for r in rows),
      min(r[1] for r in rows),max(r[1] for r in rows),*floors]
    return ' '.join(f'{m:.2f}' if isinstance(m,float) else str(m) for m in metrics)
for fw in ('bios','uefi'):
    for l in ('A','B'): print(fw,l,summary_group(fw,l))
