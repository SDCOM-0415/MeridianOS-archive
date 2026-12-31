"""Elide the COFF timestamp only after stripping debug records. No PE edits."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess,sys
base,off=map(Path,sys.argv[1:])
a=(base/'kernel.base').read_bytes()
b=(off/'kernel.base').read_bytes()
where=[i for i in range(len(a)) if a[i]!=b[i]]
if where: print('PE delta range',hex(min(where)),hex(max(where)),len(where))
with TemporaryDirectory() as temp:
    for file in ('scheduler.obj','main.obj','process.obj'):
        stripped=[]
        for j,path in enumerate([base,off]):
            out=Path(temp)/f'{j}.obj'
            subprocess.run(['llvm-objcopy','--strip-debug',path/'boot'/file,out],check=True)
            stripped.append(out.read_bytes())
        a,b=stripped
        delta=[i for i,(x,y) in enumerate(zip(a,b)) if x!=y]
        print(file,'stripped size',len(a),len(b),'changed_offsets',delta[:8], 'count',len(delta))
        assert len(a)==len(b) and all(4<=i<8 for i in delta)
