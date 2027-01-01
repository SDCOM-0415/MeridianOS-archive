"""Compare exact previous stdout after removing only the newly opted-in line."""
import itertools,subprocess,sys
from pathlib import Path
p=Path(sys.argv[1])
def bucket(n):
    return next(k for limit,k in ((0,1),(9,2),(24,3),(49,4),(74,5),(99,6),(2**64-1,7)) if n<=limit)
n=0; examples=set(); cases=0
caseset = itertools.product(((0,0,0,100),(0,0,100,100),(0,99,100,100),(0,100,100,100),(0,100,110,100),(0,110,120,100),(0,10,100,100),(10,9,100,100),(10,110,100,100),(100,100,100,100),(99,99,99,100),(99,99,100,100),(99,100,100,100),(1,75,100,100),(0,50,100,100),(0,25,100,100)),range(10),range(3))
for (a,s,b,e),mode,route in caseset:
    args=[str(x) for x in (a,s,b,e,mode,route)]
    def run(kind): return subprocess.check_output([str(p.resolve() / kind),*args],text=True).splitlines()
    prior,new=run("baseline"),run("candidate")
    prefix="INSTALLED QA: mount sample split "
    assert [x for x in new if not x.startswith(prefix)]==prior,(args,prior,new)
    exp=[]
    if mode in (0,5,8) and route in (0,1) and a<e<=b and a<=s<=b:
        exp=[prefix+f"{bucket(s-a)} {bucket(b-s)} {1 if s<e else 2}"]
        examples.add(exp[0]); n+=1
    assert [x for x in new if x.startswith(prefix)]==exp,(args,exp,new)
    cases+=1
for x in sorted(examples): print(x)
print(f"PASS exact_prior_stdout={cases} new_line_cases={n} suppressed={cases-n}")
