from pathlib import Path as P
import hashlib,re,shutil
D=P(__file__).resolve().parents[1]
out=D/'out'
src=D/'repo/src'
stub=out/'stub/src'
shutil.copytree(src,stub)
def digest(b):return hashlib.sha256(b).hexdigest()
for l,h in [('A','5832c3ed5f4c9f4f9d443eb4395778de2ad0067f3ab3bd691d4fb1faffec95f0'),('B','4682d44649fbe48a6bd95edd4f3b044126eb82eb07cfe90a7ad64474ccc9cb03')]:
    p=out/l;p.mkdir()
    raw=(D/'data'/l/'host_fixture.c').read_text()
    field=re.search(r'slot_v1\[256\]=\{([0-9,]+)\};',raw)[1]
    assert digest(bytes(map(int,field.split(','))))==h
    (p/'record.c').write_text('#include <stdint.h>\nconst uint8_t qa_record[256]={'+field+'};\n')
view=stub/'kernel/installed_view.rs'
with view.open('a') as f: f.write('\n'+(D/'qa/observe.rs').read_text())
storage=stub/'arch/x86_64/virtio_blk.c'
body=storage.read_text()
before='    os_out16(unit->io + QUEUE_NOTIFY, 0);'
assert body.count(before)==1
storage.write_text('#include <stdint.h>\nstatic volatile uint64_t notices;\nuint64_t qa_count(void) { return notices; }\n'+body.replace(before,before+'\n    if (op == BLK_IN) ++notices;'))
