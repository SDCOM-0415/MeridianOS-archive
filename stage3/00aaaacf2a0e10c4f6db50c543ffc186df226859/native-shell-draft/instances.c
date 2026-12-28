/* Two distinct resumable stream sessions; real foreground loop. No native launch. */
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_entry_v1 Entry;
typedef struct msh_session_v1 Session;
typedef struct {
    Session session;
    const char *input;
    char out[80];
    size_t at, n, fail_at, reads;
    unsigned errors, lookups, reports;
} Env;
static Env a, b, custom;
static _Alignas(16) struct { Entry e; uint8_t block[128]; } start;

static Reply call(void *ctx, struct meridian_native_call_v1 q)
{
    Env *t = ctx;
    switch ((uint32_t)q.selector) {
    case MERIDIAN_NATIVE_INFO_V1: return (Reply){0, 0x1ff};
    case MERIDIAN_NATIVE_PID_V1: return (Reply){0, 37};
    case MERIDIAN_NATIVE_READ_V1:
        assert(q.a == 11 && q.c == 1);
        ++t->reads;
        if (t->at == t->fail_at && !t->errors) {
            ++t->errors;
            return (Reply){MERIDIAN_NATIVE_IO_V1, 0};
        }
        if (!t->input[t->at]) return (Reply){0, 0};
        *(uint8_t *)(uintptr_t)q.b = (uint8_t)t->input[t->at++];
        return (Reply){0, 1};
    case MERIDIAN_NATIVE_WRITE_V1:
        assert(q.a == 12 && q.c && q.c <= 256 && t->n + 1 < sizeof t->out);
        t->out[t->n++] = *(char *)(uintptr_t)q.b;
        return (Reply){0, 1};
    default: abort();
    }
}

static void report(void *ctx, uint64_t e, const struct msh_command_v1 *c)
{
    Env *t = ctx;
    assert(e == 13);
    ++t->reports;
    if (t == &custom) assert(c->code == 127 && c->problem == MSH_IMAGE_V1);
    else assert(!c->code && !c->problem);
}
static Reply image(void *ctx, const uint8_t *name, size_t n)
{
    assert(ctx == &custom && n == 4 && !memcmp(name, "edit", n));
    ++custom.lookups;
    return (Reply){MERIDIAN_NATIVE_UNAVAILABLE_V1, 0};
}
static Reply stage(void *c, const uint8_t *p, size_t n, uint32_t m)
{
    (void)c; (void)p; (void)n; (void)m; abort();
}
static uint64_t forbidden(void *c, uint64_t h, int flag)
{
    (void)c; (void)h; (void)flag; abort();
}
static void init(Env *t, const char *script, size_t gap)
{
    t->input = script;
    t->fail_at = gap;
    struct msh_ops_v1 ops = {.context=t, .call=call, .report=report};
    if (t == &custom) {
        ops.image = image;
        ops.stage = stage;
        ops.finish = ops.set_echo = forbidden;
        assert(msh_start_v1(&t->session, &ops, &start.e, start.e.bytes));
    } else assert(!msh_start_streams_v1(&t->session, &ops, &start.e, start.e.bytes));
}
static void step(Env *t)
{
    if (!t->session.ready) return;
    const size_t at = t->at, reads = t->reads;
    assert(msh_run_v1(&t->session, 0).reason == MSH_SLICE_V1 && t->reads == reads);
    struct msh_stop_v1 stop = msh_run_v1(&t->session, 1);
    assert(t->reads == reads + 1);
    if (stop.reason == MSH_INPUT_V1) {
        assert(at == t->fail_at && t->at == at && t->session.editing);
        assert(stop.detail == MERIDIAN_NATIVE_IO_V1 && t->n == 0);
        assert(t->session.used && t->session.parse.draft.count == 1);
    } else if (stop.reason == MSH_SLICE_V1) {
        assert(t->at == at + 1 && !t->session.history.count);
    } else {
        assert(!t->input[t->at]);
        assert(stop.reason == (t == &b ? MSH_EXIT_V1 : MSH_EOF_V1));
        assert(stop.code == (t == &custom ? 127 : 0));
        const unsigned char *p = (const unsigned char *)&t->session;
        for (size_t i=0; i<sizeof(Session); ++i) assert(!p[i]);
    }
}
int main(void)
{
    struct meridian_start_field_v1 argv[] = {{(const uint8_t *)"mrdsh", 5},
                                             {(const uint8_t *)"-i", 2}};
    struct meridian_start_pack_result_v1 r =
        meridian_start_pack_v1(start.block, sizeof start.block, argv, 2, NULL, 0);
    assert(!r.status);
    start.e = (Entry){MERIDIAN_NATIVE_TAG_V1, 64+r.size, 91, 37, {11, 12, 13, 0, 0}};
    init(&a, "edit -\naaaa\n:r 1 Alpha\n:out\nhistory\n", strlen("edit -\naaaa\n:r 1 Al"));
    init(&b, "edit -\nBeta\n:out\nhistory\nexit\n", strlen("edit -\nBeta\n:out"));
    init(&custom, "edit -\n", SIZE_MAX);
    for (unsigned i=0; i<128; ++i) { step(&a); step(&b); step(&custom); }
    assert(a.errors == 1 && b.errors == 1 && a.reports == 2 && b.reports == 3);
    assert(!strcmp(a.out, "Alpha\n") && !strcmp(b.out, "Beta\n"));
    assert(custom.reports == 1 && custom.lookups == 1 && !custom.n);
    assert(!a.session.ready && !b.session.ready && !custom.session.ready);
    puts("2 interleaved streams + 2 resumed reads + 1 custom-adapter lookup OK");
}
