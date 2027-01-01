"""Change only the private timing fixture; never a production source file."""
from pathlib import Path
d=Path(__file__).resolve().parents[1]
out=d/'out'
mark=[0x43,0x4f,0x4e,0x54,0x52,0x4f,0x4c,0x32,0xb6,0x7a,0x81,0x50,0x61,0x9f,0x20,1]
def sub(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)
p=out/'stub/src/arch/x86_64/virtio_blk.c'
s=p.read_text()
s=sub(s,'static unsigned active;','static unsigned active, timed;\nextern const uint8_t qa_control_selector[16];')
s=sub(s,'    origin=qa_stamp();','    timed=qa_control_selector[15] == 1;\n    origin=timed ? qa_stamp() : 0;')
s=sub(s,'    dst[0]=qa_stamp()-origin;','    dst[0]=timed ? qa_stamp()-origin : 0;')
s=sub(s,'    uint64_t result=UINT64_MAX;','    if (!timed) return 0;\n    uint64_t result=UINT64_MAX;')
s=sub(s,'    const uint64_t q_first = probe ? qa_stamp() : 0;','    const unsigned stamp = probe && timed;\n    const uint64_t q_first = stamp ? qa_stamp() : 0;')
s=sub(s,'q_notify = probe ?', 'q_notify = stamp ?')
s=sub(s,'q_complete = probe ?', 'q_complete = stamp ?')
s=sub(s,'''        const uint64_t full=qa_stamp()-q_first, wait=q_complete-q_notify;
        struct qa_group *g=&timing[phase];
        ++g->ok;
        g->sectors+=blocks;
        g->full_sum+=full;
        if(full>g->full_max) g->full_max=full;
        g->queue_sum+=wait;
        if(wait>g->queue_max) g->queue_max=wait;''','''        const uint64_t full=stamp ? qa_stamp()-q_first : 0;
        struct qa_group *g=&timing[phase];
        ++g->ok;
        g->sectors+=blocks;
        if (stamp) {
            const uint64_t wait=q_complete-q_notify;
            g->full_sum+=full;
            if(full>g->full_max) g->full_max=full;
            g->queue_sum+=wait;
            if(wait>g->queue_max) g->queue_max=wait;
        }''')
assert s.count('const uint64_t qa_start=active ? qa_stamp() : 0;')==2
s=s.replace('const uint64_t qa_start=active ? qa_stamp() : 0;', 'const uint64_t qa_start=active && timed ? qa_stamp() : 0;')
for i in (1,2):
    s=sub(s,f'if (active) {{ timing[{i}].span+=qa_stamp()-qa_start; ++timing[{i}].calls; phase=old_phase; }}',
            f'if (active) {{ if (timed) timing[{i}].span+=qa_stamp()-qa_start; ++timing[{i}].calls; phase=old_phase; }}')
p.write_text(s)
p=out/'B/record.c'
p.write_text(p.read_text()+'const uint8_t qa_control_selector[16]={'+','.join(map(str,mark))+'};\n')
