/* Run the normal mrdsh C entry and Rust lexer against in-memory standard streams.
 * No terminal, installed image, credentials, child or file interface. */
#include "program.h"
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
enum { INPUT=11, OUTPUT=12, ERROR=13 };
#define FIELD(x) { (const uint8_t *)(x), sizeof(x)-1 }
#define LIMIT "mrdsh: command limit exceeded\n"
#define PROMPT "mrdsh> "
#define SIZE 4096
_Static_assert(SIZE == MERIDIAN_START_BYTES_V1, "line contract changed");

static struct {
    size_t pos, input, eof, row, prompts, reports, info, pid, nout, nerr, cap;
    int interactive;
    char buf[70000], out[1024], err[1024];
} io;
static unsigned cases;
static size_t total_bytes, eof_returns, prompts, limits;

Reply mrdsh_call_v1(const Call *q)
{
    const unsigned op = (uint32_t)q->selector;
    assert(q->selector == (MERIDIAN_NATIVE_TAG_V1 | op));
    if (op == MERIDIAN_NATIVE_INFO_V1 || op == MERIDIAN_NATIVE_PID_V1) {
        assert(!q->a && !q->b && !q->c && !q->d);
        if (op == MERIDIAN_NATIVE_INFO_V1) {
            assert(!io.info++);
            return (Reply){0, 0x18f};
        }
        assert(!io.pid++);
        return (Reply){0, 37};
    }
    char *p = (char *)(uintptr_t)q->b;
    if (op == MERIDIAN_NATIVE_READ_V1) {
        assert(q->a == INPUT && p && q->c == 1 && q->d == MERIDIAN_NATIVE_FOREVER_V1);
        /* No partial or repeated prompt during a line. For a fresh line it
         * must already be complete before reading even a single byte. */
        assert(io.prompts == (io.interactive ? io.row + 1 : 0));
        assert(!io.eof);
        if (io.pos == io.input) {
            ++io.eof;
            return (Reply){0, 0};
        }
        *p = io.buf[io.pos++];
        if (*p == '\n') ++io.row;
        return (Reply){0, 1};
    }
    assert(op == MERIDIAN_NATIVE_WRITE_V1 && p && q->c && q->c <= 256);
    size_t n = q->c < io.cap ? q->c : io.cap;
    if (q->a == ERROR) {
        assert(!q->d && io.nerr + n < sizeof io.err);
        memcpy(io.err + io.nerr, p, n);
        io.nerr += n;
        if (io.nerr >= sizeof PROMPT - 1 &&
            !memcmp(io.err + io.nerr - (sizeof PROMPT - 1), PROMPT, sizeof PROMPT - 1)) {
            assert(io.interactive && !io.eof);
            assert(!io.pos || io.buf[io.pos-1] == '\n');
            ++io.prompts;
        }
        if (io.nerr >= sizeof LIMIT - 1 &&
            !memcmp(io.err + io.nerr - (sizeof LIMIT - 1), LIMIT, sizeof LIMIT - 1)) {
            assert(io.eof || (io.pos && io.buf[io.pos-1] == '\n'));
            ++io.reports;
        }
    } else {
        assert(q->a == OUTPUT && q->d == MERIDIAN_NATIVE_FOREVER_V1);
        assert(io.nout + n < sizeof io.out);
        memcpy(io.out + io.nout, p, n);
        io.nout += n;
    }
    return (Reply){0, n};
}

static void begin(int interactive, size_t cap)
{
    memset(&io, 0, sizeof io);
    io.interactive = interactive;
    io.cap = cap;
}
static void put(const char *s)
{
    size_t n = strlen(s);
    assert(n + io.input < sizeof io.buf);
    memcpy(io.buf + io.input, s, n);
    io.input += n;
}
/* Trailing spaces keep argv tiny so the line limit, not argument packing,
 * is the varying quantity. Even the rejected lines start with a valid echo. */
static void padded(size_t n)
{
    size_t start = io.input;
    put("echo first");
    assert(io.input <= start + n && start + n < sizeof io.buf);
    memset(io.buf + io.input, ' ', start + n - io.input);
    io.input = start + n;
}
static void run(unsigned code, const char *out, const char *err, int eof)
{
    _Alignas(16) struct { Entry entry; uint8_t args[64]; } start = {0};
    struct meridian_start_field_v1 argv[] = {FIELD("/bin/mrdsh"), FIELD("-i")};
    struct meridian_start_pack_result_v1 b = meridian_start_pack_v1(start.args,
        sizeof start.args, argv, 1 + io.interactive, NULL, 0);
    assert(!b.status);
    start.entry = (Entry){MERIDIAN_NATIVE_TAG_V1, sizeof(Entry) + b.size, 91, 37,
                          {INPUT, OUTPUT, ERROR, 0, 0}};
    uint32_t actual = mrdsh_entry_v1(&start.entry, start.entry.bytes);
    if (actual != code || strcmp(io.out, out) || strcmp(io.err, err)) {
        fprintf(stderr,"case %u: bytes=%zu status=%u stdout=[%s] stderr=[%s]\n",
                cases + 1, io.input, actual, io.out, io.err);
        assert(0);
    }
    assert(io.nout == strlen(out) && io.nerr == strlen(err));
    assert(io.pos == io.input && io.eof == (size_t)eof && io.info == 1 && io.pid == 1);
    total_bytes += io.pos;
    eof_returns += io.eof;
    prompts += io.prompts;
    limits += io.reports;
    ++cases;
}

int main(void)
{
    const size_t sizes[] = {10, 126, 127, 128, 255, 256, 257, 4095, 4096, 4097, 4098, 8193, 65536};
    const size_t caps[] = {1, 3, 256};
    const char *ends[] = {"\n", "\r\n", ""};
    for (int i=0; i<=1; ++i) for (size_t c=0; c<sizeof caps / sizeof caps[0]; ++c) {
        size_t cap = caps[c];
        for (size_t k=0; k<sizeof sizes/sizeof sizes[0]; ++k) {
            const int over = sizes[k] > SIZE;
            for (size_t t=0; t<3; ++t) {
                begin(i, cap);
                padded(sizes[k]);
                put(ends[t]);
                if (t < 2) {
                    put("echo last");
                    run(0, over ? "last\n" : "first\nlast\n",
                        over ? (i ? PROMPT LIMIT PROMPT : LIMIT) : (i ? PROMPT PROMPT : ""), 1);
                } else {
                    run(over ? 2 : 0, over ? "" : "first\n",
                        over ? (i ? PROMPT LIMIT : LIMIT) : (i ? PROMPT : ""), 1);
                }
            }
        }
        begin(i, cap);
        run(0, "", i ? PROMPT : "", 1);
        begin(i, cap);
        put("\n\r\n   \n\t\r\necho ok\n");
        run(0, "ok\n", i ? PROMPT PROMPT PROMPT PROMPT PROMPT PROMPT : "", 1);
        begin(i, cap);
        put("echo once\nexit 42");
        run(42, "once\n", i ? PROMPT PROMPT : "", 1);
        begin(i, cap);
        put("echo once\r\nexit 43\r\n");
        run(43, "once\n", i ? PROMPT PROMPT : "", 0);
        begin(i, cap);
        padded(4097); put("\n"); padded(8192); put("\r\n\nexit");
        run(2, "", i ? PROMPT LIMIT PROMPT LIMIT PROMPT PROMPT : LIMIT LIMIT, 1);
        begin(i, cap);
        put("echo start\n"); padded(4352); put("\nhistory");
        run(0, i ? "start\n1  echo start\n" : "start\n",
            i ? PROMPT PROMPT LIMIT PROMPT : LIMIT, 1);
        begin(i, cap);
        put("A=after\r\n"); padded(4098); put("\necho $A\re\n");
        run(2, "", i ? PROMPT PROMPT LIMIT PROMPT "mrdsh: syntax error\n" PROMPT :
            LIMIT "mrdsh: syntax error\n", 1);
        begin(i, cap);
        put("A=after\r\n"); padded(4098); put("\necho $A");
        run(0, "after\n", i ? PROMPT PROMPT LIMIT PROMPT : LIMIT, 1);
    }
    printf("streams=%u input-bytes=%zu prompts=%zu limit-errors=%zu eof=%zu OK\n",
           cases, total_bytes, prompts, limits, eof_returns);
}
