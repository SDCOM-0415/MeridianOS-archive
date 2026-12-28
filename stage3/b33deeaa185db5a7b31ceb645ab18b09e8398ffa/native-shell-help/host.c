/* Linux host test. Real mrdsh front end and parser, in-memory streams only.
 * Do not execute a target ELF or grant any program or file capabilities. */
#include "program.h"
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_start_field_v1 Field;
typedef struct msh_session_v1 Session;

enum { IN = 11, OUT, ERR, SEND, RECV };
enum { NORMAL, STOP, ZERO, OVERSIZE, PARTIAL, INVALID_ERROR };
#define LIST "help  echo  history  exit\n"
#define PROMPT "mrdsh> "
#define CMD(s) {(const uint8_t *)(s), sizeof(s) - 1}
#define UFAIL "mrdsh: output failed\n"
#define SYNTAX "mrdsh: syntax error\n"
#define PROTOCOL "mrdsh: invalid operation result\n"
static struct {
    const char *input;
    char out[256], err[512];
    size_t nout, nerr, chunk;
    unsigned mode, query, pid, writes, images, reports;
} io;
static unsigned cases;
static _Alignas(16) struct { Entry entry; uint8_t args[256]; } start;
static Session adapter;

static void reset(const char *input, int interactive, int pair)
{
    memset(&io, 0, sizeof io);
    io.input = input;
    io.chunk = 256;
    memset(&start, 0, sizeof start);
    Field args[] = { CMD("/bin/mrdsh"), CMD("-i") };
    struct meridian_start_pack_result_v1 pack =
        meridian_start_pack_v1(start.args, sizeof start.args, args, 1 + interactive, NULL, 0);
    assert(!pack.status && pack.size == (interactive ? 24 : 20));
    start.entry = (Entry){MERIDIAN_NATIVE_TAG_V1, 64 + pack.size, 91, 37,
                          {IN, OUT, ERR, pair ? SEND : 0, pair ? RECV : 0}};
}

Reply mrdsh_call_v1(const Call *q)
{
    unsigned op = (uint32_t)q->selector;
    assert(q->selector == (MERIDIAN_NATIVE_TAG_V1 | op));
    if (op == MERIDIAN_NATIVE_INFO_V1 || op == MERIDIAN_NATIVE_PID_V1) {
        assert(!q->a && !q->b && !q->c && !q->d);
        if (op == MERIDIAN_NATIVE_INFO_V1) {
            assert(++io.query == 1);
            /* No hostname or monotonic capability, even in those builds. */
            return (Reply){0, 0x7ff};
        }
        assert(++io.pid == 1);
        return (Reply){0, 37};
    }
    uint8_t *p = (uint8_t *)(uintptr_t)q->b;
    if (op == MERIDIAN_NATIVE_READ_V1) {
        assert(q->a == IN && p && q->c == 1 && q->d == MERIDIAN_NATIVE_FOREVER_V1);
        if (!*io.input) return (Reply){0, 0};
        *p = (uint8_t)*io.input++;
        return (Reply){0, 1};
    }
    assert(op == MERIDIAN_NATIVE_WRITE_V1 && p && q->c && q->c <= 256);
    size_t n = q->c;
    if (q->a == ERR) {
        assert(q->d == 0);
        if (n > 3) n = 3;
        assert(io.nerr + n < sizeof io.err);
        memcpy(io.err + io.nerr, p, n);
        io.nerr += n;
    } else {
        assert(q->a == OUT && q->d == MERIDIAN_NATIVE_FOREVER_V1);
        ++io.writes;
        if (io.mode == STOP || (io.mode == PARTIAL && io.writes > 1))
            return (Reply){MERIDIAN_NATIVE_IO_V1, 0};
        if (io.mode == ZERO) return (Reply){0, 0};
        if (io.mode == OVERSIZE) return (Reply){0, n + 1};
        if (io.mode == INVALID_ERROR) return (Reply){MERIDIAN_NATIVE_IO_V1, 1};
        if (n > io.chunk) n = io.chunk;
        assert(io.nout + n < sizeof io.out);
        memcpy(io.out + io.nout, p, n);
        io.nout += n;
    }
    return (Reply){0, n};
}

static void check(uint32_t status, const char *out, const char *err)
{
    uint32_t code = mrdsh_entry_v1(&start.entry, start.entry.bytes);
    if (code != status || strlen(out) != io.nout || memcmp(out, io.out, io.nout) ||
        strlen(err) != io.nerr || memcmp(err, io.err, io.nerr)) {
        fprintf(stderr, "mismatch case %u: code=%u out=[%s] err=[%s]\n",
                cases + 1, code, io.out, io.err);
        assert(0);
    }
    assert(io.query == 1 && io.pid == 1 && !*io.input);
    ++cases;
}

static Reply bridge(void *ctx, Call q)
{
    assert(ctx == &adapter);
    return mrdsh_call_v1(&q);
}
static Reply image(void *ctx, const uint8_t *p, size_t n)
{
    assert(ctx == &adapter && n == 4 && !memcmp(p, "help", 4));
    ++io.images;
    return (Reply){MERIDIAN_NATIVE_UNAVAILABLE_V1, 0};
}
static Reply stage(void *ctx, const uint8_t *p, size_t n, uint32_t mode)
{
    (void)ctx; (void)p; (void)n; (void)mode;
    assert(0);
    return (Reply){MERIDIAN_NATIVE_UNAVAILABLE_V1, 0};
}
static uint64_t finish(void *ctx, uint64_t id, int commit)
{
    (void)ctx; (void)id; (void)commit;
    assert(0);
    return 0;
}
static void report(void *ctx, uint64_t err, const struct msh_command_v1 *cmd)
{
    assert(ctx == &adapter && err == ERR && cmd->code == 127 && cmd->problem == MSH_IMAGE_V1);
    ++io.reports;
}
static void full_adapter(void)
{
    reset("help\n", 0, 0);
    struct msh_ops_v1 ops = {&adapter, bridge, image, stage, finish, finish, report};
    assert(msh_start_v1(&adapter, &ops, &start.entry, start.entry.bytes));
    struct msh_stop_v1 stop = msh_run_v1(&adapter, 32);
    assert(stop.reason == MSH_EOF_V1 && stop.code == 127 && !*io.input);
    assert(io.images == 1 && io.reports == 1 && io.query == 1 && !io.pid);
    assert(!io.nout && !io.nerr);
    ++cases;
}

int main(void)
{
    const char *bad[] = {"help a\n", "help ''\n", "help>h\n", "help >> h\n",
                         "'help'\n", "h\\elp\n", "X=help\n$X\n", "he\"\"lp\n"};
    for (size_t n = 1; n <= sizeof LIST; ++n) {
        reset(n % 3 == 0 ? "help" : n % 3 == 1 ? "help\n" : "\t help \t\r\n", 0, 0);
        io.chunk = n;
        check(0, LIST, "");
        assert(io.writes == (sizeof LIST - 2 + n) / n);
    }
    for (size_t i = 0; i < sizeof bad / sizeof *bad; ++i) {
        reset(bad[i], 0, 0);
        check(2, "", SYNTAX);
    }
    reset("LANG=zh-CN\nhelp\nhelp extra\n", 0, 0);
    check(2, LIST, "mrdsh: 语法错误\n");
    reset("LANG=zh-TW\nhelp\nhelp extra\n", 0, 0);
    check(2, LIST, "mrdsh: 語法錯誤\n");
    reset("echo ok\nhelp\nhistory\nexit\n", 1, 0);
    check(0, "ok\n" LIST "1  echo ok\n", PROMPT PROMPT PROMPT PROMPT);
    reset("help arg\nhelp\nexit\n", 0, 0);
    check(0, LIST, SYNTAX);
    reset("HELP\n", 0, 0);
    check(127, "", "mrdsh: no program grant\n");
    for (unsigned mode = STOP; mode <= INVALID_ERROR; ++mode) {
        reset("help\n", 0, 0);
        io.chunk = 4;
        io.mode = mode;
        int normal_error = mode == STOP || mode == PARTIAL;
        check(normal_error ? 1 : 125, mode == PARTIAL ? "help" : "", normal_error ? UFAIL : PROTOCOL);
        assert(io.writes == (mode == PARTIAL ? 2u : 1u));
    }
#ifdef MRD_INSTALLED_OUTPUT
    reset("help\nhelp > h\nhelp >> h\n", 0, 1);
    check(2, LIST, SYNTAX SYNTAX);
#endif
    full_adapter();
    printf("%u cases, list=%zu B, no extra queries or file operations: OK\n",
           cases, sizeof LIST - 1);
}
