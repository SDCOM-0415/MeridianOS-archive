import collections, subprocess, sys, hashlib, itertools
def bucket(t):
    return 1+sum(t>=n for n in (1,10,25,50,75,100))
cases=[(0,0),(1,75),(75,1),(99,1),(1,99),(100,0),(0,100),(24,25),(49,50),(9,10),(74,1)]
counts=collections.Counter()
out=[]
for it,mt,(o,l) in itertools.product(range(12),range(6),cases):
    args=[str(v) for v in (it,mt,o,l)]
    line=subprocess.check_output([sys.argv[1]]+args,text=True,stderr=subprocess.STDOUT,timeout=3)
    out.append(line)
    fields=line.split()
    assert fields[:4]==args and len(fields)==12,line
    seq=fields[4]
    prior,selfturn,obs,ip,mp,elapsed,post=map(int,fields[5:])
    k=mt//2
    before=int(it//2==2+k)
    assert prior==selfturn==before,line
    assert mp==k and ip==min(it//2,3+k),line
    spent=mt+min(max(it-6,0),2*k)
    assert post==l+o*before and elapsed==spent+post,line
    assert seq.endswith('R') and seq.replace('-','').replace('I','')=='BSR',line
    if before: assert seq.endswith('IR'),line
    exp=(1+4*before)*10000+bucket(spent)*1000+bucket(post)*100+(0 if before else 10+bucket(l))
    assert obs==exp,(line,exp)
    counts['all']+=1
    counts['self' if before else 'direct']+=1
    counts['past_at_first' if elapsed>=100 else 'early_at_first']+=1
    if (it,mt) in ((0,0),(2,0),(4,0),(4,2),(6,2)) and (o,l) in ((1,75),(75,1),(99,1)):
        print(line,end='')
print('PASS',dict(counts),'rows_sha256='+hashlib.sha256(''.join(out).encode()).hexdigest())
