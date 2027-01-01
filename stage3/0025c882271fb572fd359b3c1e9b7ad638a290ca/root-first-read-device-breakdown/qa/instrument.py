from pathlib import Path
d=Path(__file__).resolve().parents[1]
out=d/'out'
def one(s,a,b):
    assert s.count(a)==1, a
    return s.replace(a,b)
driver=out/'stub/src/arch/x86_64/virtio_blk.c'
s=driver.read_text()
s=one(s,'#include <stdint.h>\nstatic volatile uint64_t notices;\nuint64_t qa_count(void) { return notices; }',r'''#include <stdint.h>
struct qa_group {
    uint64_t span, calls, notify, ok, sectors, full_sum, full_max, queue_sum, queue_max;
};
static struct qa_group timing[3];
static unsigned phase;
static uint64_t origin;
static unsigned active;
static inline uint64_t qa_stamp(void) {
    uint32_t lo,hi;
    __asm__ volatile("lfence; rdtsc; lfence" : "=a"(lo),"=d"(hi) :: "memory");
    return ((uint64_t)hi<<32)|lo;
}
void qa_begin(void) {
    for (unsigned i=0; i<3; ++i) timing[i]=(struct qa_group){0};
    phase=0;
    active=1;
    origin=qa_stamp();
}
void qa_end(uint64_t dst[28]) {
    dst[0]=qa_stamp()-origin;
    active=0;
    for (unsigned i=0; i<3; ++i) {
        struct qa_group g=timing[i];
        uint64_t a[9]={g.span,g.calls,g.notify,g.ok,g.sectors,g.full_sum,g.full_max,g.queue_sum,g.queue_max};
        for (unsigned j=0; j<9; ++j) dst[1+9*i+j]=a[j];
    }
}
uint64_t qa_overhead(void) {
    uint64_t result=UINT64_MAX;
    for (unsigned i=0; i<256; ++i) {
        uint64_t t=qa_stamp(), span=qa_stamp()-t;
        if (span<result) result=span;
    }
    return result;
}''')
s=one(s,'    if (!queue_ports()) return fail("PIO ownership changed");\n    if (os_in8(unit->io + STATUS) != READY)', '''    const unsigned probe = active && op == BLK_IN;
    const uint64_t q_first = probe ? qa_stamp() : 0;
    if (!queue_ports()) return fail("PIO ownership changed");
    if (os_in8(unit->io + STATUS) != READY)''')
s=one(s,'''    __atomic_store_n(&unit->avail->index, next, __ATOMIC_RELEASE);
    os_out16(unit->io + QUEUE_NOTIFY, 0);
    if (op == BLK_IN) ++notices;''','''    const uint64_t q_notify = probe ? qa_stamp() : 0;
    __atomic_store_n(&unit->avail->index, next, __ATOMIC_RELEASE);
    os_out16(unit->io + QUEUE_NOTIFY, 0);
    if (probe) ++timing[phase].notify;''')
s=one(s,'''        return fail("invalid completion or I/O error");
    if (!flush)''','''        return fail("invalid completion or I/O error");
    const uint64_t q_complete = probe ? qa_stamp() : 0;
    if (!flush)''')
s=one(s,'''    return true;
}

static bool transfer(uint32_t lba, bool write)''','''    if (probe) {
        const uint64_t full=qa_stamp()-q_first, wait=q_complete-q_notify;
        struct qa_group *g=&timing[phase];
        ++g->ok;
        g->sectors+=blocks;
        g->full_sum+=full;
        if(full>g->full_max) g->full_max=full;
        g->queue_sum+=wait;
        if(wait>g->queue_max) g->queue_max=wait;
    }
    return true;
}

static bool transfer(uint32_t lba, bool write)''')
s=one(s,'''    const enum os_partuuid_status_v1 status =
        os_partuuid_scan_v1(capacities, count, read_gpt, key, length, out);''','''    const unsigned old_phase=phase;
    const uint64_t qa_start=active ? qa_stamp() : 0;
    if (active) phase=1;
    const enum os_partuuid_status_v1 status =
        os_partuuid_scan_v1(capacities, count, read_gpt, key, length, out);
    if (active) { timing[1].span+=qa_stamp()-qa_start; ++timing[1].calls; phase=old_phase; }''')
s=one(s,'''    visit(&view, result);
    rc = os_disk_partuuid_v1(NULL, 0, &check);''','''    const unsigned old_phase=phase;
    const uint64_t qa_start=active ? qa_stamp() : 0;
    if (active) phase=2;
    visit(&view, result);
    if (active) { timing[2].span+=qa_stamp()-qa_start; ++timing[2].calls; phase=old_phase; }
    rc = os_disk_partuuid_v1(NULL, 0, &check);''')
driver.write_text(s)
p=out/'stub/src/kernel/installed_view.rs'
s=p.read_text().replace('times: *mut [u64; 6]', 'times: *mut [[u64; 29]; 8]')
s=one(s,'fn qa_count() -> u64;', 'fn qa_begin(); fn qa_end(row: *mut u64);')
a=s.index('        let n0=unsafe { qa_count() };')
b=s.index('        0\n    })',a)
s=s[:a]+'''        for row in unsafe { &mut *times } {
            let t0=unsafe { os_ticks() };
            unsafe { qa_begin(); }
            let ok=view.check_storage(&mut s.seals);
            let t1=unsafe { os_ticks() };
            unsafe { qa_end(row.as_mut_ptr().add(1)); }
            if !ok || t0>t1 { return 20; }
            row[0]=t1-t0;
        }
'''+s[b:]
p.write_text(s)
p=d/'qa/observe.c'
s=p.read_text().replace('uint64_t[6]', 'uint64_t[8][29]').replace('uint64_t times[6]', 'uint64_t times[8][29]').replace('uint64_t times[8][29]={0}', 'static uint64_t times[8][29]={0}')
s=one(s,'_Noreturn void os_arch_halt(void);','_Noreturn void os_arch_halt(void);\nextern uint64_t qa_overhead(void);')
a=s.index('        os_log(qa_record[15]')
b=s.index('    }\n    os_log("\\nROOTQA: HALT',a)
s=s[:a]+'''        for(unsigned i=0;i<8;i++) {
            os_log(qa_record[15]==1?"ROOTQA: ROW A":"ROOTQA: ROW B");
            for(unsigned j=0;j<29;j++) { os_log(" "); os_log_uint(times[i][j]); }
            os_log("\\n");
        }
        os_log("ROOTQA: PASS tsc_pair_floor="); os_log_uint(qa_overhead());
'''+s[b:]
(out/'observe.c').write_text(s)
p=d/'qa/probe.mk'
s=one(p.read_text(),'$(QA_BASE)/modules.obj: ../qa/observe.c','$(QA_BASE)/modules.obj: $(QA_BASE)/observe.c')
(out/'measure.mk').write_text(s)
