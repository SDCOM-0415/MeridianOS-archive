from pathlib import Path
import re,sys
expect={0:7,7:1,8:1,9:1,10:7,17:3,18:1,19:7,26:1,27:3,28:1}
for arg in sys.argv[1:]:
    s=Path(arg).read_text()
    assert 'TOTAL=58 FAILED=0' in s
    hits=list(re.finditer(r'^VOLS=([12]) CASE=(\d+)$',s,re.M))
    assert len(hits)==58
    for i,m in enumerate(hits):
        body=s[m.end():hits[i+1].start() if i+1<len(hits) else len(s)]
        vals=re.findall(r'^INSTALLED QA: mount replies (\d+)$',body,re.M)
        e=expect.get(int(m[2]))
        assert vals==([str(e)] if e else []),(arg,m[1],m[2],vals)
        assert 'test result: ok. 1 passed;' in body
    print('PASS',arg,'58 replies paths')
