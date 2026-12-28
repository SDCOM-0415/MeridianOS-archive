/* Host unit only: private mrdsh loop + byte callbacks. No process entry,
 * login, authorization, service, filesystem, actual IPC or target execution. */
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
typedef struct msh_session_v1 Session;
typedef struct msh_command_v1 Report;
typedef struct msh_stop_v1 Stop;
enum { IN = 11, OUT, ERR, SEND, RECV, IMAGE, DELEGATE, INBOX, WRITER };
enum { DIRECT, SEND_FAIL, SHORT_SEND, RECV_FAIL, SHORT_RECV, LONG_RECV,
       MAGIC, SEQUENCE, STATUS, SHAPE, FAULTS };
enum { CHUNK, ZERO, EXCESS, IO };
enum { PAYLOAD = 519 };
struct fixture {
    Session s; /* first member: no borrowed pointer escapes a call */
    unsigned mode, fault_at, fault, reject_at, reject, short_cap, write_fault;
    unsigned sends, receives, pending, writes, reports, finish, closes;
    size_t line, at, accepted;
    uint64_t alias;
    char input[640], expected[PAYLOAD + 1];
    Report report;
};

static uint64_t get(const unsigned char *b)
{
    uint64_t n = 0;
    for (unsigned i = 0; i < 8; ++i) n |= (uint64_t)b[i] << (8 * i);
    return n;
}
static void put(unsigned char *b, uint64_t n)
{
    for (unsigned i = 0; i < 8; ++i) b[i] = (unsigned char)(n >> (8 * i));
}

static Reply call(void *ctx, Call c)
{
    struct fixture *f = ctx;
    const Reply io = {MERIDIAN_NATIVE_IO_V1, 0};
    unsigned char *p = (unsigned char *)(uintptr_t)c.b;
    assert((c.selector & ~UINT64_C(0xffffffff)) == MERIDIAN_NATIVE_TAG_V1);
    switch ((unsigned)c.selector) {
    case MERIDIAN_NATIVE_READ_V1:
        assert(c.a == IN && c.c == 1 && c.d == UINT64_MAX && !f->pending);
        assert(f->at < strlen(f->input));
        *p = f->input[f->at++];
        return (Reply){0, 1};
    case MERIDIAN_NATIVE_SEND_V1: {
        assert(c.a == SEND && c.c == 56 && c.d == UINT64_MAX && !f->pending);
        assert(!memcmp(p, "MHO1", 4) && !p[6] && !p[7] && f->at == f->line);
        assert(++f->sends <= 2 && get(p + 16) == f->sends);
        if (f->sends == 1) {
            assert(p[4] == f->mode && !get(p + 8));
            assert(p[5] == 5 && !memcmp(p + 24, "a.txt", 5));
        } else {
            f->finish = p[4];
            assert(p[4] == (f->write_fault ? 3 : 4) && !p[5] && get(p + 8) == WRITER);
        }
        for (unsigned i = 24 + p[5]; i < 56; ++i) assert(!p[i]);
        if (f->sends == f->fault_at) {
            if (f->fault == SEND_FAIL) return io;
            if (f->fault == SHORT_SEND) return (Reply){0, 55};
        }
        f->pending = 1;
        return (Reply){0, 56};
    }
    case MERIDIAN_NATIVE_RECV_V1: {
        assert(c.a == RECV && c.c == 64 && !c.d && f->pending);
        f->pending = 0;
        assert(++f->receives == f->sends);
        unsigned fault = f->fault_at == f->receives ? f->fault : DIRECT;
        if (fault == RECV_FAIL) return io;
        unsigned status = f->reject_at == f->receives ? f->reject : 0;
        uint64_t writer = f->receives == 1 && !status ? (f->alias ? f->alias : WRITER) : 0;
        memcpy(p, fault == MAGIC ? "MHO0" : "MHO1", 4);
        put(p + 4, fault == STATUS ? MERIDIAN_NATIVE_RETRY_V1 + 1u : status);
        put(p + 8, fault == SHAPE ? (writer ? 0 : WRITER) : writer);
        put(p + 16, f->receives + (fault == SEQUENCE));
        return (Reply){0, fault == SHORT_RECV ? 23 : fault == LONG_RECV ? 25 : 24};
    }
    case MERIDIAN_NATIVE_WRITE_V1: {
        assert(c.a == WRITER && c.c && c.c <= 256 && c.d == UINT64_MAX);
        assert(f->sends == 1 && f->receives == 1 && !f->pending && f->at == f->line);
        assert(c.c <= sizeof f->expected - f->accepted);
        assert(!memcmp(p, f->expected + f->accepted, c.c));
        if (++f->writes == 2) {
            if (f->write_fault == ZERO) return (Reply){0, 0};
            if (f->write_fault == EXCESS) return (Reply){0, c.c + 1};
            if (f->write_fault == IO) return io;
        }
        unsigned n = c.c < f->short_cap ? (unsigned)c.c : f->short_cap;
        f->accepted += n;
        return (Reply){0, n};
    }
    case MERIDIAN_NATIVE_CLOSE_V1: {
        static const uint64_t slots[] = {
#ifdef MRD_INSTALLED_COMMAND_IPC
            DELEGATE, INBOX,
#endif
            IMAGE
        };
        assert(f->at == strlen(f->input) && !c.b && !c.c && !c.d && !f->pending);
        assert(f->closes < sizeof slots / sizeof slots[0] && c.a == slots[f->closes]);
        ++f->closes;
        return (Reply){0, 0};
    }
    default: assert(0); /* no other calls allowed */
    }
    return io;
}

static void report(void *ctx, uint64_t error, const Report *r)
{
    struct fixture *f = ctx;
    assert(error == ERR && !f->s.writer && !f->pending);
    if (!f->reports++) f->report = *r;
    else assert(f->reports == 2 && r->code == 7);
}

static unsigned count, misses, alias_count, ambiguous, denied, good, aborted;
static void run(struct fixture f)
{
    /* Pure protocol fixture. Slots are only distinguishable integers; this
     * deliberately does not load a deployed program or construct an approval. */
    f.s = (Session){
        .ops = {.context = &f, .call = call, .report = report,
                .stage = msh_output_stage_v1, .finish = msh_output_finish_v1},
        .streams = {IN, OUT, ERR, SEND, RECV}, .command_image = IMAGE, .ready = 1,
#ifdef MRD_INSTALLED_COMMAND_IPC
        .mail_delegate = DELEGATE, .mail_inbox = INBOX,
#endif
    };
    if (!f.short_cap) f.short_cap = 13;
    for (unsigned i = 0; i < PAYLOAD; ++i) f.expected[i] = 'a' + (i * 7 + i / 17) % 26;
    f.expected[PAYLOAD] = '\n';
    int n = snprintf(f.input, sizeof f.input, "echo %.*s %s a.txt\n", PAYLOAD,
                     f.expected, f.mode == 1 ? ">" : ">>");
    assert(n > 0 && (size_t)n + sizeof "exit 7\n" <= sizeof f.input);
    f.line = n;
    strcat(f.input, "exit 7\n");
    Stop stop = msh_run_v1(&f.s, UINT32_MAX);
    ++count;
    int early = f.alias || f.fault_at == 1 || f.reject_at == 1;
    assert(f.sends == (early ? 1u : 2u));
    assert(f.receives == f.sends - (f.fault == SEND_FAIL || f.fault == SHORT_SEND));
    if (early) assert(!f.writes && !f.finish && !f.accepted);
    else if (f.write_fault) assert(f.writes == 2 && f.accepted == f.short_cap && f.finish == 3);
    else assert(f.accepted == sizeof f.expected && f.finish == 4);
    if (f.alias || f.fault) {
        if (f.alias) ++alias_count;
        else ++ambiguous;
        if (stop.reason != MSH_BAD_SESSION_V1 || stop.code != 125 ||
            stop.detail != MERIDIAN_NATIVE_IO_V1 || f.s.ready || !f.s.output_stopped ||
            f.at != f.line || f.reports != 1 || f.closes) {
            ++misses;
            printf("FAIL mode=%u alias=%llu fault=%u phase=%u first_status=%u "
                   "stop=%u code=%u extra_reads=%zu reports=%u writes=%u final_op=%u\n",
                   f.mode, (unsigned long long)f.alias, f.fault, f.fault_at, f.report.code,
                   stop.reason, stop.code, f.at - f.line, f.reports, f.writes, f.finish);
            return;
        }
        Stop again = msh_run_v1(&f.s, UINT32_MAX);
        assert(again.reason == MSH_BAD_SESSION_V1 && f.at == f.line && f.reports == 1);
    } else {
        assert(stop.reason == MSH_EXIT_V1 && stop.code == 7 && f.reports == 2);
#ifdef MRD_INSTALLED_COMMAND_IPC
        assert(f.closes == 3);
#else
        assert(f.closes == 1);
#endif
        if (f.reject) ++denied;
        else if (f.write_fault) ++aborted;
        else ++good;
    }
    unsigned result = f.fault || f.alias ? MERIDIAN_NATIVE_IO_V1 : f.reject;
    assert(f.report.code == (unsigned)!!(f.write_fault || result));
    assert(!f.report.close_error && f.report.finish_error == (early ? 0 : result));
    if (early) assert(f.report.problem == MSH_OPEN_V1 && f.report.detail == result);
    else if (f.write_fault) {
        assert(f.report.problem == (f.write_fault == IO ? MSH_WRITE_V1 : MSH_PROTOCOL_V1));
        assert(f.report.detail == (f.write_fault == IO ? MERIDIAN_NATIVE_IO_V1 : 0));
    } else assert(!f.report.problem && !f.report.detail);
}

int main(void)
{
    for (unsigned m = 1; m <= 2; ++m) {
        for (unsigned slot = IN; slot <= IMAGE; ++slot)
            run((struct fixture){.mode=m,.alias=slot});
#ifdef MRD_INSTALLED_COMMAND_IPC
        run((struct fixture){.mode=m,.alias=DELEGATE});
        run((struct fixture){.mode=m,.alias=INBOX});
#endif
        for (unsigned phase = 1; phase <= 2; ++phase) {
            for (unsigned fault = SEND_FAIL; fault < FAULTS; ++fault) {
                run((struct fixture){.mode=m,.fault_at=phase,.fault=fault});
                if (phase == 2)
                    run((struct fixture){.mode=m,.fault_at=phase,.fault=fault,.write_fault=IO});
            }
            for (unsigned r = 1; r <= MERIDIAN_NATIVE_RETRY_V1; ++r) {
                run((struct fixture){.mode=m,.reject_at=phase,.reject=r});
                if (phase == 2)
                    run((struct fixture){.mode=m,.reject_at=phase,.reject=r,.write_fault=IO});
            }
        }
        for (unsigned k = 1; k <= 256; ++k) run((struct fixture){.mode=m,.short_cap=k});
        for (unsigned w = ZERO; w <= IO; ++w) run((struct fixture){.mode=m,.write_fault=w});
    }
    printf("cases=%u slots=%u ambiguous=%u explicit_errors=%u full_data=%u "
           "write_aborts=%u failures=%u\n", count, alias_count, ambiguous, denied,
           good, aborted, misses);
    return misses != 0;
}
