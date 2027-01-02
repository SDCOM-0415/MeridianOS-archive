import re,subprocess,sys
base,candidate=sys.argv[1:]
expected=[0,0,0,0,1,3,5,7,1,7]
for i,n in enumerate(expected):
    def run(p):
        return subprocess.check_output([p,str(i)],text=True)
    before=run(base)
    after=run(candidate)
    vals=re.findall(r'^INSTALLED QA: mount replies ([0-9]+)\n',after,re.M)
    assert vals==([str(n)] if n else []),(i,vals)
    assert before==re.sub(r'^INSTALLED QA: mount replies [0-9]+\n','',after,flags=re.M),(i,before,after)
    print('reply',i,n,'old-lines-unchanged')
print('PASS',len(expected))
