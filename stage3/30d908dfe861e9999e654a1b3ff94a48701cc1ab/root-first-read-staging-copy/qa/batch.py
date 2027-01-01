from pathlib import Path as P
import hashlib, shutil, subprocess, sys
D=P(__file__).resolve().parents[1]
assert sys.argv[1] in ('base8', 'copy8')
out=D/'work'
src=D/'repo/src'
stub=out/'stub/src'
shutil.copytree(src,stub)
for i in ['A','B']:
    (out/i).mkdir()
    shutil.copy(D/'out'/i/'record.c', out/i/'record.c')
def one(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)
rs=(D/'qa/observe.rs').read_text()
rs=one(rs,'*mut [u64; 6]', '*mut [[u64; 6]; 8]')
rs=one(rs,'        let n0=unsafe', '        for j in 0..8 {\n        let n0=unsafe')
rs=one(rs,'unsafe { times.write([t0,t1,t2,n0,n1,n2]); }', 'unsafe { (*times)[j]=[t0,t1,t2,n0,n1,n2]; }\n        }')
with (stub/'kernel/installed_view.rs').open('a') as f: f.write('\n'+rs)
cc=(D/'qa/observe.c').read_text().replace('uint64_t[6]', 'uint64_t[48]').replace('uint64_t times[6]', 'uint64_t times[48]')
cc=one(cc,'    else {\n        os_log(qa_record','    else for (unsigned j=0;j<8;j++) {\n        if (j) os_log("\\n");\n        os_log(qa_record')
for k in range(6): cc=cc.replace('times[%d]'%k, 'times[6*j+%d]'%k)
(out/'observe.c').write_text(cc)
driver=stub/'arch/x86_64/virtio_blk.c'
def dig(b): return hashlib.sha256(b).hexdigest()
if sys.argv[1]=='copy8':
    patchfile=(D/'qa/copy.patch').read_bytes()
    assert dig(patchfile)=='fe0c88baf8d383b3fb50a7f42fe970682e17b0ddb7d66ae2aea5b0480a9d2c08'
    subprocess.run(['patch','--batch','--forward','--fuzz=0','-p1'],input=patchfile,cwd=out/'stub',check=True)
print('driver before count probe',dig(driver.read_bytes()))
body=driver.read_text()
before='    os_out16(unit->io + QUEUE_NOTIFY, 0);'
driver.write_text('#include <stdint.h>\nstatic volatile uint64_t notices;\nuint64_t qa_count(void) { return notices; }\n'+one(body,before,before+'\n    if (op == BLK_IN) ++notices;'))
if sys.argv[1]=='base8': assert driver.read_bytes()==(D/'out/stub/src/arch/x86_64/virtio_blk.c').read_bytes()
