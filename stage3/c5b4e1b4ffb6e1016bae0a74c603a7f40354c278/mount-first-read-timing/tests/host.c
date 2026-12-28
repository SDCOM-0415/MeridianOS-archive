// Host-only ordinary CPU threads. Never start a native process or register a provider.
#define _XOPEN_SOURCE 700
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ucontext.h>
#include <os/interrupts.h>
#include <os/kvmem.h>
#include <os/log.h>
#include <os/memory.h>
#include <os/scheduler.h>
#include "process.h"
#include "slab.h"
#include "sched_policy.h"
#include "service.c"

enum { STACK = OS_STACK_MIN_PAGES_V1 * OS_PAGE_SIZE, NCTX = 3, HZ = OS_TICKS_PER_SECOND };
_Static_assert(HZ == 100 && OS_PARK_WAKE == 1, "expected BSP profile");
static _Alignas(4096) uint8_t stacks[NCTX][STACK];
static ucontext_t ctx[NCTX], console;
static bool used[NCTX], irqs = true;
static uint64_t tick, switches, fired;
static unsigned fields[10], nf, calls, probes, buckets[10], ncases, competing, denied, parks;
struct fixture { unsigned op, older, missing, spend, pre, poll, check, sample; };
static struct fixture f;
static unsigned result, code, blocked_beyond;
static bool finished, waited;
static uint64_t start;
extern void os_thread_start(void);
extern void lens_reset(unsigned op);
extern void lens_tick(uint64_t t);
extern uint32_t lens_request(unsigned caller, unsigned bytes, uint64_t end);
extern unsigned lens_poll(void);
extern void os_installed_mount_failure_v1(void);

uint64_t os_ticks(void) { return tick; }
bool os_arch_interrupts_enabled(void) { return irqs; }
void os_arch_interrupts_enable_v1(void) { assert(!irqs); irqs = true; }
void os_interrupts_disable(void) { assert(irqs); irqs = false; }
void os_arch_idle_if_unchanged(uint64_t t) { (void)t; abort(); }
uint64_t os_arch_user_kernel_root_v1(void) { abort(); }
void os_process_run_v1(void) { abort(); }
void os_repair_mutex_depart_locked_v1(uint64_t task) { assert(!irqs && task); }
void os_log_emergency(void) { abort(); }
void os_log(const char *s) {
    assert(!strcmp(s, "INSTALLED QA: first mount") || !strcmp(s, "INSTALLED QA: mount split"));
}
void os_log_char(char c) { assert(c == ' ' || c == '\n'); }
void os_log_uint(uint64_t n) { assert(nf < 10 && n <= 9); fields[nf++] = n; }
_Noreturn void os_panic(const char *s) { fprintf(stderr, "scheduler: %s\n", s); abort(); }
void *os_slab_alloc_locked_v1(size_t n) { assert(!irqs); return calloc(1, n); }
bool os_slab_free_locked_v1(void *p) { assert(!irqs && p); free(p); return true; }
struct os_kvmem_v1 os_kstack_alloc_locked_v1(size_t pages) {
    assert(!irqs && pages == OS_STACK_MIN_PAGES_V1);
    for (unsigned i = 0; i < NCTX; ++i) if (!used[i]) {
        used[i] = true;
        return (struct os_kvmem_v1){(uintptr_t)stacks[i], pages, i + 1};
    }
    abort();
}
bool os_kstack_free_locked_v1(struct os_kvmem_v1 s) {
    assert(!irqs && s.generation > 1 && s.generation <= NCTX);
    unsigned i = s.generation - 1;
    assert(used[i] && s.base == (uintptr_t)stacks[i]);
    used[i] = false;
    return true;
}
void *os_arch_context_init(void *end) {
    uintptr_t base = (uintptr_t)end - STACK;
    size_t i = (base - (uintptr_t)stacks) / STACK;
    assert(!irqs && i < NCTX && base == (uintptr_t)stacks[i] && used[i]);
    ucontext_t *c = &ctx[i];
    assert(getcontext(c) == 0);
    c->uc_stack.ss_sp = stacks[i] + 64;
    c->uc_stack.ss_size = STACK - 64;
    c->uc_stack.ss_flags = 0;
    c->uc_link = NULL;
    makecontext(c, os_thread_start, 0);
    return c;
}
void os_arch_context_switch(void **old, void *next) {
    assert(!irqs && next);
    if (!*old) *old = &console;
    ++switches;
    assert(swapcontext(*old, next) == 0 && !irqs);
}
static void advance(unsigned n) {
    assert(irqs);
    while (n--) {
        os_interrupts_disable();
        assert(tick < UINT64_MAX);
        ++tick;
        ++fired;
        os_scheduler_tick_v1();
        os_arch_interrupts_enable_v1();
    }
}
void lens_delay(unsigned which) {
    if (which == 0) advance(f.spend);
    else if (which == 1) advance(f.pre);
    else if (which == 2) {
        advance(f.poll);
        struct os_scheduler_load_v1 load;
        assert(os_scheduler_load_v1(&load) && load.blocked == 2 && !load.ready);
        blocked_beyond += tick >= start + HZ;
    }
    else if (which == 3) advance(f.check);
    else if (which == 4) { ++probes; advance(f.sample); }
    else abort();
}
bool lens_missing(void) { return f.missing; }

// Negative timing windows only: no device, I/O, mapped buffer, credential,
// data, registration or successful binding. This never runs the target ELF.
Reply mrd_storage_call_v1(const Call *r) {
    assert(irqs && (r->selector & 0xffffffff00000000ull) == MERIDIAN_NATIVE_TAG_V1);
    switch ((uint32_t)r->selector) {
    case MERIDIAN_NATIVE_TICKS_V1:
        assert(!r->a && !r->b && !r->c && !r->d && !calls);
        lens_tick(tick);
        return (Reply){0, tick};
    case MERIDIAN_NATIVE_RECV_V1:
        assert(f.op == 2 && !r->a && r->c == 64 && !r->d && !calls);
        return (Reply){MERIDIAN_NATIVE_AGAIN_V1, 0};
    case MERIDIAN_NATIVE_READ_V1:
        assert(!calls++ && r->c == (f.op == 1 ? 160 : 184) && r->d == start + HZ);
        assert(r->a == (f.op == 1 ? 1u : 0u));
        code = lens_request(1, r->c, r->d);
        assert(code && irqs);
        return (Reply){code, 0};
    default: abort();
    }
}
static void receiver(void *p) {
    (void)p;
    assert(lens_request(0, 64, start + 5u*HZ) == MERIDIAN_NATIVE_TIMEOUT_V1);
    assert(tick == start + 5u*HZ);
    waited = true;
}
static void reader(void *p) {
    (void)p;
    Binding empty = {0};
    uint64_t floor = 0;
    result = f.op == 1 ? acquire(&empty, HZ, &floor) : serve(&empty, HZ, floor, true);
    const Binding zero = {0};
    assert(!memcmp(&empty, &zero, sizeof empty));
    finished = true;
}
static unsigned bucket(unsigned d) {
    return !d ? 1 : d < 10 ? 2 : d < 25 ? 3 : d < 50 ? 4 : d < 75 ? 5 : d < 100 ? 6 : 7;
}
static void check(void) {
    unsigned p = f.spend + f.pre + f.poll;
    unsigned step = f.spend >= HZ ? 1 : f.missing || p >= HZ ? 4 :
        f.op == 2 && p + f.check >= HZ ? 5 : p + f.check + f.sample >= HZ ? 7 : 8;
    bool missed = f.missing && step == 4;
    unsigned status = (missed || step == 8) ? MERIDIAN_NATIVE_DENIED_V1 : MERIDIAN_NATIVE_TIMEOUT_V1;
    unsigned exit_code = status == MERIDIAN_NATIVE_TIMEOUT_V1 ? MRD_STORAGE_CLOCK :
        f.op == 1 ? MRD_STORAGE_PROVIDER : MRD_STORAGE_IO;
    unsigned post = step == 1 || missed ? 0 : bucket(f.poll);
    unsigned expect[] = {f.op, status == MERIDIAN_NATIVE_TIMEOUT_V1 ? 1 : 2, step,
        step == 1 ? 0 : f.older ? 5 : 1, step >= 7 ? 5 : 0,
        bucket(f.spend), step == 1 ? 0 : bucket(f.pre), post,
        post && !f.older ? 1 : 0, post && !f.older ? post : 0};
    assert(code == status && result == exit_code && probes == (step >= 7) && calls == 1);
    assert(nf == (post ? 10u : 8u) && !memcmp(fields, expect, nf * sizeof *fields));
    ++ncases; ++buckets[step]; competing += f.older; denied += missed; parks += step != 1;
}
static void trial(struct fixture cfg) {
    f = cfg;
    nf = calls = probes = code = 0;
    finished = waited = false;
    start = tick;
    assert(f.op == 1 || (f.op == 2 && !f.older));
    lens_reset(f.op);
    uint64_t a = os_thread_create_cpu_v1("receiver", receiver, NULL, OS_PRIORITY_NORMAL);
    assert(a);
    if (!f.older) {
        os_thread_yield();
        assert(lens_poll() == 1 && !waited);
    }
    uint64_t b = os_thread_create_cpu_v1("reader", reader, NULL, OS_PRIORITY_NORMAL);
    assert(b);
    os_thread_yield();
    if (f.older) assert(lens_poll() == 1 && !waited);
    if (f.spend < HZ) {
        assert(!finished && !waited);
        if (f.older) os_thread_yield(); // console only: older empty receive stays parked
        assert(lens_poll() == 2);
    }
    os_thread_yield();
    assert(finished && !waited && tick < start + 5u*HZ);
    struct os_thread_runtime_v1 r;
    assert(os_thread_runtime_v1(b, &r) && r.priority == OS_PRIORITY_NORMAL);
    assert(r.cpu_ticks == f.spend + (f.spend < HZ ? f.pre : 0));
    assert(r.preemptions == (f.spend >= HZ));
    assert(os_thread_join(b));
    advance((unsigned)(start + 5u*HZ - tick - 1));
    assert(lens_poll() == 0 && !waited);
    os_thread_yield();
    assert(!waited);
    advance(1);
    assert(lens_poll() == 0);
    os_thread_yield();
    assert(waited && os_thread_join(a));
    assert(!used[1] && !used[2]);
    struct os_scheduler_load_v1 load;
    assert(os_scheduler_load_v1(&load) && load.total_ticks == fired && !load.idle_ticks);
    assert(!load.running && !load.ready && !load.blocked && !load.sleeping && !load.exited);
    os_installed_mount_failure_v1();
    check();
}
int main(void) {
    os_scheduler_init();
    // Simultaneous older pre-BIND local RECV, and already sleeping
    // receivers for independent BIND / first READ clock windows.
    for (unsigned mode = 0; mode < 3; ++mode) {
        unsigned op = mode == 2 ? 2 : 1, old = mode == 0;
        for (unsigned i = 0; i <= HZ + 1; ++i) {
            trial((struct fixture){op, old, 0, i, 0, 0, 0, 0});
            trial((struct fixture){op, old, 0, 0, i, 0, 0, 0});
            trial((struct fixture){op, old, 0, 0, 0, i, 0, 0});
            trial((struct fixture){op, old, 0, 0, 0, 0, i, 0});
            trial((struct fixture){op, old, 0, 0, 0, 0, 0, i});
            trial((struct fixture){op, old, 1, 0, 0, i, 0, 0});
            trial((struct fixture){op, old, 0, i/4, i/3, i-i/4-i/3, 1, 1});
        }
    }
    assert(blocked_beyond == 24);
    // Neither code path may synthesize an unbounded request on overflow.
    for (unsigned op = 1; op <= 2; ++op) {
        tick = UINT64_MAX - HZ;
        f.op = op;
        calls = probes = nf = 0;
        lens_reset(op);
        Binding empty = {0};
        uint64_t floor = 0;
        uint32_t rc = op == 1 ? acquire(&empty, HZ, &floor) : serve(&empty, HZ, 0, true);
        os_installed_mount_failure_v1();
        assert(rc == MRD_STORAGE_CLOCK && !calls && !probes && !nf);
    }
    printf("host-only cases=%u injected_ticks=%llu switches=%llu reader_parks=%u "
           "simultaneous=%u missing=%u parked_at_or_past_end=%u overflow_reject=2 steps[1,4,5,7,8]=%u,%u,%u,%u,%u\n", ncases,
           (unsigned long long)fired, (unsigned long long)switches, parks, competing, denied, blocked_beyond,
           buckets[1], buckets[4], buckets[5], buckets[7], buckets[8]);
    assert(ncases == 2142 && fired == (uint64_t)ncases*5*HZ && parks == ncases-6);
    return 0;
}
