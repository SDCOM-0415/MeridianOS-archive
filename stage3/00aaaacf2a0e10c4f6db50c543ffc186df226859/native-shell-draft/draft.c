/* Real C foreground entry and Rust parser, memory-only standard streams.
 * This is not a PTY, login, image grant, native execution or file test. */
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
#define F(s) {(const uint8_t *)(s), sizeof(s)-1}
#define SYNTAX "mrdsh: syntax error\n"
#define LIMIT "mrdsh: command limit exceeded\n"
#define END "mrdsh: end of input, draft discarded\n"
#define LIST "help  echo  history  exit\n"
#define GUIDE "edit -   :p  :n  :i N  :r N  :d [N]  :clear  ::  :out  :q\n"
enum { IN = 11, OUT, ERR, SEND, RECV };
enum { NORMAL, FAILED, ZERO, TOO_MANY, BAD_ERROR, MID_WRITE };
typedef struct { size_t n; char data[16384]; } Buffer;
static struct {
    Buffer input, text, err, want, want_err;
    size_t at, chunk, echunk, fault, writes, eof, queries, ids;
    int interactive, editing, failed_input, fail_prompt;
} io;
static _Alignas(16) struct { Entry entry; uint8_t block[256]; } start;
static unsigned cases;

static void add(Buffer *b, const char *p, size_t n)
{
    assert(n + b->n < sizeof b->data);
    memcpy(b->data + b->n, p, n);
    b->n += n;
}
static void str(Buffer *b, const char *s) { add(b, s, strlen(s)); }
static void begin(int interactive)
{
    memset(&io, 0, sizeof io);
    memset(&start, 0, sizeof start);
    io.chunk = 256;
    io.echunk = 1;
    io.interactive = interactive;
    Field args[] = {F("/bin/mrdsh"), F("-i")};
    struct meridian_start_pack_result_v1 p =
        meridian_start_pack_v1(start.block, sizeof start.block, args, 1 + interactive, NULL, 0);
    assert(!p.status);
    start.entry = (Entry){MERIDIAN_NATIVE_TAG_V1, 64 + p.size, 91, 37, {IN, OUT, ERR, 0, 0}};
#ifdef MRD_INSTALLED_OUTPUT
    start.entry.handles.send = SEND;
    start.entry.handles.recv = RECV;
#endif
}

static void expect_prompt(void)
{
    if (io.interactive) str(&io.want_err, io.editing ? "edit> " : "mrdsh> ");
}
static void line(const char *s)
{
    expect_prompt();
    str(&io.input, s);
    str(&io.input, "\n");
}
static void enter(void) { line("edit -"); io.editing = 1; }
static void leave(const char *s) { line(s); io.editing = 0; }
static void wrong(const char *s, const char *error) { line(s); str(&io.want_err, error); }

Reply mrdsh_call_v1(const Call *q)
{
    const unsigned op = (uint32_t)q->selector;
    assert(q->selector == (MERIDIAN_NATIVE_TAG_V1 | op));
    if (op == MERIDIAN_NATIVE_INFO_V1 || op == MERIDIAN_NATIVE_PID_V1) {
        assert(!q->a && !q->b && !q->c && !q->d);
        if (op == MERIDIAN_NATIVE_INFO_V1) {
            assert(!io.queries++);
            return (Reply){0, 0x7ff};
        }
        assert(!io.ids++);
        return (Reply){0, 37};
    }
    char *p = (char *)(uintptr_t)q->b;
    if (op == MERIDIAN_NATIVE_READ_V1) {
        assert(q->a == IN && p && q->c == 1 && q->d == MERIDIAN_NATIVE_FOREVER_V1);
        if (io.at == io.input.n) {
            if (io.failed_input) return (Reply){MERIDIAN_NATIVE_IO_V1, 0};
            assert(!io.eof++);
            return (Reply){0, 0};
        }
        *p = io.input.data[io.at++];
        return (Reply){0, 1};
    }
    /* Any special file, service or child request is a test failure. */
    assert(op == MERIDIAN_NATIVE_WRITE_V1 && p && q->c && q->c <= 256);
    size_t n = q->c;
    if (q->a == ERR) {
        assert(q->d == 0);
        if (io.fail_prompt && n == 6 && !memcmp(p, "edit> ", 6))
            return (Reply){MERIDIAN_NATIVE_IO_V1, 0};
        if (n > io.echunk) n = io.echunk;
        add(&io.err, p, n);
    } else {
        assert(q->a == OUT && q->d == MERIDIAN_NATIVE_FOREVER_V1);
        ++io.writes;
        if (io.fault && (io.fault != MID_WRITE || io.writes == 2)) {
            unsigned fault = io.fault;
            io.fault = 0;
            if (fault == ZERO) return (Reply){0, 0};
            if (fault == TOO_MANY) return (Reply){0, n+1};
            if (fault == BAD_ERROR) return (Reply){MERIDIAN_NATIVE_IO_V1, 1};
            return (Reply){MERIDIAN_NATIVE_IO_V1, 0};
        }
        if (n > io.chunk) n = io.chunk;
        add(&io.text, p, n);
    }
    return (Reply){0, n};
}
static void check(uint32_t code)
{
    uint32_t v = mrdsh_entry_v1(&start.entry, start.entry.bytes);
    if (v != code || io.text.n != io.want.n || io.err.n != io.want_err.n ||
        memcmp(io.text.data, io.want.data, io.want.n) ||
        memcmp(io.err.data, io.want_err.data, io.want_err.n)) {
        fprintf(stderr, "case %u: status %u/%u text %zu/%zu error %zu/%zu\n",
                cases+1, v, code, io.text.n, io.want.n, io.err.n, io.want_err.n);
        assert(0);
    }
    assert(io.queries == 1 && io.ids == 1 && io.at == io.input.n && !io.fault);
    ++cases;
}
static void normal(void)
{
    begin(1);
    line("help");
    str(&io.want, LIST GUIDE);
    line("X=outer");
    line("echo before");
    str(&io.want, "before\n");
    line(" \tedit\t- \r"); io.editing = 1;
    line("a"); line(""); line("::q"); line("::"); line(":i 2  b "); line(":d");
    line(":r 1 first"); line(":n");
    str(&io.want, "1  first\n2   b \n3  \n4  :q\n");
    line(":r 2"); line(":d 3"); line(":i 4 :q"); line(":p");
    str(&io.want, "first\n\n:q\n:q\n");
    line(":clear"); line(":p"); line(":n");
    line("X=changed"); line("echo $X > f"); line("exit"); line("edit -"); line("::out");
    leave(":out\r");
    str(&io.want, "X=changed\necho $X > f\nexit\nedit -\n:out\n");
    line("history"); str(&io.want, "1  echo before\n");
    line("echo $X"); str(&io.want, "outer\n");
    line("exit"); check(0);

    begin(0);
    wrong("edit -", SYNTAX); line("echo remaining"); line("help");
    str(&io.want, "remaining\n" LIST); line("exit"); check(0);

    begin(1);
    line("E=edit"); line("D=-");
    const char *bad[] = {"edit", "edit a.txt", "edit - extra", "edit - > x", "edit - >> x",
                         "edit '-'", "'edit' -", "e\\dit -", "$E -", "edit $D", "edit --"};
    for (size_t i = 0; i < sizeof bad / sizeof *bad; ++i) wrong(bad[i], SYNTAX);
    line("echo still"); str(&io.want, "still\n"); line("exit"); check(0);

    begin(1); enter(); wrong(":d", SYNTAX); line("original");
    const char *invalid[] = {":", ":q ", ":p 1", ":n 0", ":d 0", ":d -1", ":d 2",
        ":d 1 ", ":d +1", ":d 18446744073709551616", ":r", ":r  1", ":i", ":i 3",
        ":wq", ":clear x", ":out >", "a\rb", "\t", "\033", "\177", "\200"};
    for (size_t i = 0; i < sizeof invalid / sizeof *invalid; ++i) wrong(invalid[i], SYNTAX);
    expect_prompt(); add(&io.input, "a\0b\n", 4); str(&io.want_err, SYNTAX);
    leave(":out"); str(&io.want, "original\n"); line("exit"); check(0);

    begin(1); enter(); line("not retained"); leave(":q"); enter(); leave(":out");
    line("history"); line("exit"); check(0);
}
static void boundaries(void)
{
    char raw[4100];
    const size_t widths[] = {1,2,3,7,31,63,64,127,128,129,255,256};
    for (size_t w = 0; w < sizeof widths / sizeof *widths; ++w) {
        begin(1); io.chunk = widths[w]; enter();
        for (unsigned i = 1; i <= 16; ++i) {
            memset(raw, 'a'+i, 127); raw[127] = '\r'; raw[128] = 0;
            line(raw);
            char head[16]; snprintf(head, sizeof head, "%u  ", i);
            str(&io.want, head); add(&io.want, raw, 127); str(&io.want, "\n");
        }
        wrong("overflow", LIMIT); wrong(":i 1 ignored", LIMIT);
        line(":n");
        line(":r 16 last"); line(":r 1 first");
        line(":d 2"); line(":i 2 second");
        leave(":out");
        str(&io.want, "first\nsecond\n");
        for (unsigned i = 3; i < 16; ++i) {
            memset(raw, 'a'+i, 127);
            add(&io.want, raw, 127); str(&io.want, "\n");
        }
        str(&io.want, "last\n");
        line("exit"); check(0);
    }
    const size_t lengths[] = {128,129,255,256,4095,4096,4097,4098};
    for (size_t i=0; i < sizeof lengths / sizeof *lengths; ++i) {
        begin(1); enter(); line("old");
        memset(raw, 'x', lengths[i]); raw[lengths[i]] = 0;
        wrong(raw, LIMIT); leave(":out"); str(&io.want, "old\n"); line("exit"); check(0);
    }
    for (unsigned i = 1; i <= 16; ++i) {
        begin(1); enter();
        for (unsigned j=1; j<=15; ++j) line("x");
        char cmd[32]; snprintf(cmd, sizeof cmd, ":i %u mark", i); line(cmd);
        for (unsigned j=1; j<=16; ++j) str(&io.want, i==j ? "mark\n" : "x\n");
        line(":p");
        snprintf(cmd, sizeof cmd, ":d %u", i); line(cmd);
        leave(":out");
        for (unsigned j=1; j<=15; ++j) str(&io.want, "x\n");
        line("exit"); check(0);
    }
}
static void stops(void)
{
    const char *ends[] = {"", ":out", ":out\r", ":p", ":n", ":q", "unfinished"};
    for (size_t i=0; i<sizeof ends/sizeof *ends; ++i) {
        begin(1); enter(); line("discard"); expect_prompt();
        str(&io.input, ends[i]); str(&io.want_err, END); check(1); assert(io.eof==1);
    }
    begin(1); expect_prompt(); str(&io.input, "edit -"); str(&io.want_err, END); check(1);
    begin(1); enter(); line("discard"); expect_prompt(); str(&io.input, "half");
    io.failed_input = 1; str(&io.want_err, "mrdsh: input failed\n"); check(125);
    begin(1); enter(); io.fail_prompt = 1; check(125);
    for (unsigned m = FAILED; m <= MID_WRITE; ++m) {
        begin(1); io.fault = m; io.chunk = 1; enter(); line("body"); line(":out");
        if (m == MID_WRITE) str(&io.want, "b");
        str(&io.want_err, (m == MID_WRITE || m == FAILED) ?
            "mrdsh: output failed\n" : "mrdsh: invalid operation result\n");
        line(":p"); str(&io.want, "body\n"); leave(":q");
        line("exit"); check(0);
    }
    begin(1); line("LANG=zh-CN"); enter(); expect_prompt();
    str(&io.want_err, "mrdsh: 输入结束，草稿已丢弃\n"); check(1);
    begin(1); line("LANG=zh-TW"); enter(); expect_prompt();
    str(&io.want_err, "mrdsh: 輸入結束，草稿已捨棄\n"); check(1);
}
int main(void)
{
    normal(); boundaries(); stops();
    printf("%u memory-stream cases; session=%zu, scratch=%zu, draft=%zu OK\n",
        cases, sizeof(Session), sizeof(struct msh_scratch_v1), sizeof(struct msh_draft_v1));
}
