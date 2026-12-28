/* Hosted supervision only. No guest entry, syscall, image loader or credentials. */
#include "init.h"
#include <meridian/start_pack.h>
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <inttypes.h>

typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_handles_v1 Handles;
typedef struct meridian_native_entry_v1 Entry;
typedef struct mrd_init_binding_v1 Binding;

enum { GOOD, SPAWN_CANCEL, SPAWN_BAD_CANCEL, SPAWN_ZERO, SPAWN_SELF, SPAWN_DENY, SPAWN_TIMEOUT,
       RECV_CANCEL, RECV_BAD_CANCEL, RECV_TIMEOUT, WAIT_CANCEL, WAIT_BAD_CANCEL, WAIT_ERROR,
       EARLY_EXIT, CASES };
enum { NORMAL, RECHECK, UNRESOLVED, TIMED_OUT, ABORTED, ABNORMAL, NO_STOP, NO_CLOCK, DRAINS };
static const char *const path[3] = { "/sbin/mountd", "/sbin/deviced", "/sbin/logind" };
static const Binding binding[3] = { {10,11,12,13,14}, {15,16,17,18,19}, {20,21,22,23,24} };
static const char *const diagnostic[] = {
    [MRD_INIT_STOPPED] = "init: services stopped\n",
    [MRD_INIT_SPAWN] = "init: cannot start service\n",
    [MRD_INIT_READY] = "init: readiness not confirmed\n",
    [MRD_INIT_CHILD] = "init: service exit or wait failure\n",
    [MRD_INIT_CANCELLED] = "init: startup or wait cancelled\n",
    [MRD_INIT_UNREAPED] = "init: child unresolved; supervisor takeover required\n",
};

static struct {
    unsigned kind, point, drain;
    unsigned starts, children, receives, ready, fail, stops, waits, outstanding, retired, retry;
    uint64_t now, end;
    char text[256];
    size_t off;
} run;
static Reply reply(uint64_t s, uint64_t v) { return (Reply){s, v}; }
static Reply fail(unsigned err, uint64_t value) {
    assert(!run.fail);
    run.fail = 1;
    return reply(err, value);
}

Reply mrd_init_call_v1(const Call *r)
{
    assert((r->selector & UINT64_C(0xffffffff00000000)) == MERIDIAN_NATIVE_TAG_V1);
    const unsigned op = (unsigned)r->selector;
    switch (op) {
    case MERIDIAN_NATIVE_INFO_V1: return reply(0,0x73f);
    case MERIDIAN_NATIVE_PID_V1: return reply(0,40);
    case MERIDIAN_NATIVE_TICKS_V1:
        if (run.drain == NO_CLOCK && (run.fail || run.ready) && run.retired) return reply(14,0);
        return reply(0,++run.now);
    case MERIDIAN_NATIVE_WRITE_V1: {
        assert(r->a == 4 && !r->d && r->c && run.off + r->c < sizeof run.text);
        memcpy(run.text + run.off, (const void *)(uintptr_t)r->b, (size_t)r->c);
        run.off += (size_t)r->c;
        return reply(0,r->c);
    }
    case MERIDIAN_NATIVE_SPAWN_V1: {
        const unsigned i = run.starts++;
        assert(!run.fail && i < 3 && i == run.children && i == run.receives);
        assert(r->a == binding[i].image && r->b && r->d);
        const Handles *h = (const void *)(uintptr_t)r->d;
        assert(h->input == (i==2?2u:0u) && h->output == (i==2?3u:0u) && h->error==4);
        assert(h->send==binding[i].ready_send && h->recv==binding[i].stop_recv);
        const uint8_t *data = (const void *)(uintptr_t)r->b;
        struct meridian_start_result_v1 a = meridian_start_arg_v1(data,r->c,0);
        assert(!a.status && a.argc == 1 && a.envc == 0 && a.length == strlen(path[i]));
        assert(!memcmp(data+a.offset,path[i],a.length));
        if (i == run.point) {
            switch (run.kind) {
                case SPAWN_CANCEL: return fail(12,0);
                case SPAWN_BAD_CANCEL: return fail(12,999);
                case SPAWN_ZERO: return fail(0,0);
                case SPAWN_SELF: return fail(0,40);
                case SPAWN_DENY: return fail(6,0);
                case SPAWN_TIMEOUT: return fail(11,0);
            }
        }
        ++run.children;
        return reply(0,50+i);
    }
    case MERIDIAN_NATIVE_RECV_V1: {
        assert(!run.fail && r->c == 64);
        uint8_t *dst=(void *)(uintptr_t)r->b;
        if (r->a == 6) {
            if (!r->d) return reply(10,0);
            assert(run.ready && run.children == 3 && r->d == run.now+100);
            memcpy(dst,"stop-v1",7);
            run.retired=1;
            return reply(0,7);
        }
        const unsigned i = run.receives++;
        assert(i < 3 && r->a == binding[i].ready_recv && r->d == run.now+500);
        if (i == run.point) {
            switch (run.kind) {
                case RECV_CANCEL: return fail(12,0);
                case RECV_BAD_CANCEL: return fail(12,123);
                case RECV_TIMEOUT: return fail(11,0);
            }
        }
        memcpy(dst,"ready-v1",8);
        return reply(0,8);
    }
    case MERIDIAN_NATIVE_SEND_V1: {
        if (r->a==5) {
            assert(!run.fail && run.receives==3 && !run.ready && r->c==8);
            assert(r->d==run.now+100 && !memcmp((const void *)(uintptr_t)r->b,"ready-v1",8));
            ++run.ready;
            return reply(0,8);
        }
        assert(run.children && !run.outstanding && (run.fail || run.ready));
        assert(r->a==binding[run.children-1].stop_send && r->c==7);
        assert(!memcmp((const void *)(uintptr_t)r->b,"stop-v1",7));
        assert(r->d == (run.drain==NO_CLOCK ? 0 : run.now+500));
        ++run.stops;
        run.outstanding=1;
        run.end=r->d;
        return run.drain == NO_STOP ? reply(6,0) : reply(0,7);
    }
    case MERIDIAN_NATIVE_WAIT_V1: {
        assert(!r->c && !r->d && r->a>=50 && r->a<50+run.children);
        if (run.outstanding) {
            assert(r->a == 49+run.children && r->b == run.end);
            ++run.waits;
            if (run.drain == TIMED_OUT) return reply(11,0);
            if (run.drain == ABORTED) return reply(12,0);
            if (run.drain == UNRESOLVED || (run.drain == RECHECK && !run.retry)) {
                ++run.retry;
                return reply(16,0);
            }
            run.outstanding=run.retry=0;
            --run.children;
            return reply(0,(UINT64_C(1)<<32) | (run.drain==ABNORMAL ? 6 : 0));
        }
        assert(!r->b && !run.fail);
        if (r->a==50+run.point) {
            switch (run.kind) {
                case WAIT_CANCEL: return fail(12,0);
                case WAIT_BAD_CANCEL: return fail(12,100);
                case WAIT_ERROR: return fail(6,0);
                case EARLY_EXIT:
                    assert(run.children==run.point+1);
                    --run.children;
                    return fail(0,UINT64_C(1)<<32);
            }
        }
        return reply(10,0);
    }
    default: assert(0); return reply(14,0);
    }
}

static uint32_t exercise(unsigned kind, unsigned point, unsigned drain, unsigned encoded)
{
    _Alignas(16) struct { Entry e; uint8_t data[320]; } start = {
        .e = {MERIDIAN_NATIVE_TAG_V1,0,100,40,{2,3,4,5,6}}
    };
    char fields[15][17];
    struct meridian_start_field_v1 args[16] = { {(const uint8_t *)"/sbin/init",10} };
    for (unsigned i=0;i<15;++i) {
        assert(snprintf(fields[i],17,"%016x",10+i)==16);
        args[i+1]=(struct meridian_start_field_v1){(const uint8_t *)fields[i],16};
    }
    struct meridian_start_pack_result_v1 p = meridian_start_pack_v1(
        start.data,sizeof start.data,args,encoded ? 16 : 1,NULL,0);
    assert(!p.status && p.size == (encoded ? 290u : 20u));
    start.e.bytes = (uint32_t)sizeof(Entry)+p.size;
    memset(&run,0,sizeof run);
    run.kind=kind; run.point=point; run.drain=drain; run.now=900;
    run.retired=(kind!=GOOD);
    uint32_t got=mrd_init_v1(&start.e,start.e.bytes,encoded?NULL:binding);
    unsigned spawn = kind>=SPAWN_CANCEL && kind<=SPAWN_TIMEOUT;
    unsigned targets=kind==GOOD?3:point+1;
    unsigned reap=targets-spawn-(kind==EARLY_EXIT);
    unsigned unresolved=reap && (drain==UNRESOLVED || drain==ABORTED || drain==TIMED_OUT);
    assert(run.fail==(kind!=GOOD) && run.ready==(kind==GOOD));
    assert(run.starts==targets && run.receives==targets-spawn);
    assert(run.stops==(unresolved?1:reap) && run.outstanding==unresolved);
    assert(run.waits==run.stops * ((drain==RECHECK || drain==UNRESOLVED)?2:1));
    assert(run.children==(unresolved?reap:0));
    assert(got < sizeof diagnostic / sizeof *diagnostic && diagnostic[got]);
    size_t n = strlen(diagnostic[got]);
    assert(n<=run.off && !strcmp(run.text+run.off-n,diagnostic[got]));
    if (kind!=GOOD) assert(strstr(run.text,path[point]));
    uint32_t want=kind==GOOD?((drain==ABNORMAL || drain==NO_STOP || drain==NO_CLOCK) ?
        MRD_INIT_CHILD : MRD_INIT_STOPPED) :
        kind==SPAWN_CANCEL || kind==RECV_CANCEL || kind==WAIT_CANCEL ? MRD_INIT_CANCELLED :
        spawn ? MRD_INIT_SPAWN : kind==RECV_BAD_CANCEL || kind==RECV_TIMEOUT ? MRD_INIT_READY : MRD_INIT_CHILD;
    if (unresolved) want=MRD_INIT_UNREAPED;
    printf("kind=%u stage=%u drain=%u argv=%u starts=%u ready=%u stops=%u waits=%u got=%u want=%u\n",
           kind,point,drain,encoded,run.starts,run.ready,run.stops,run.waits,got,want);
    return got!=want;
}
int main(void)
{
    unsigned count=0, miss=0, per[CASES]={0};
    for (unsigned kind=0;kind<CASES;++kind)
        for (unsigned point=0;point<(kind==GOOD?1:3);++point)
            for (unsigned drain=0;drain<DRAINS;++drain)
                for (unsigned encoded=0;encoded<2;++encoded) {
                    unsigned n=exercise(kind,point,drain,encoded);
                    per[kind]+=n;
                    miss+=n;
                    ++count;
                }
    printf("runs=%u mismatches=%u spawn-cancel=%u wait-with-payload=%u\n",count,miss,
           per[SPAWN_CANCEL],per[WAIT_BAD_CANCEL]);
    return miss!=0;
}
