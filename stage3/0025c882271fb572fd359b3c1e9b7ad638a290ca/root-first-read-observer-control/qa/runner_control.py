"""Derive paired runner from the reviewed diagnostic runner."""
from pathlib import Path
p=Path(__file__).resolve().with_name('run.py')
s=p.read_text()
def one(a,b):
    global s
    assert s.count(a)==1,a
    s=s.replace(a,b)
one('def main(fw,layout,rep):','def main(fw,layout,rep,mode):')
one("f'{fw}-{layout}-{rep}'","f'{fw}-{layout}-{mode}-{rep}'")
one("f'{fw}-{layout}.img'","f'{fw}-{layout}-{mode}.img'")
one("assert len(rows)==8 and len(re.findall(r'ROOTQA: PASS tsc_pair_floor=[0-9]+',sn))==1, sn","assert len(rows)==8\n            floors=re.findall(r'ROOTQA: PASS tsc_pair_floor=([0-9]+)',sn)\n            assert len(floors)==1 and (int(floors[0])>0)==(mode=='dense'),sn")
one('                    assert sent==ok and span>=fs>=qs>0 and fs>=fm>=qm>0 and qs>=qm,r',
    '                    assert sent==ok,r\n                    if mode=="dense":\n                        assert span>=fs>=qs>0 and fs>=fm>=qm>0 and qs>=qm,r\n                    else:\n                        assert (total,span,fs,fm,qs,qm)==(0,0,0,0,0,0),r')
one("print(fw,layout,rep,'OK',stats['rd_operations'],*before,flush=True)",
    "assert stats['rd_operations'] == (1385 if layout=='A' else 2270)\n            print(fw,layout,rep,mode,'OK',stats['rd_operations'],*[r[0] for r in rows],*before,flush=True)")
one("assert len(sys.argv)==4 and sys.argv[1] in ('bios','uefi') and sys.argv[2] in ('A','B') and sys.argv[3].isdigit()",
    "assert len(sys.argv)==5 and sys.argv[1] in ('bios','uefi') and sys.argv[2]=='B' and sys.argv[3].isdigit() and sys.argv[4] in ('low','dense')")
p.with_name('run_control.py').write_text(s)
