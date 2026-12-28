#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <os/text.h>
#include <meridian/native.h>
#include "src/boot/installed/main.c"
#include "src/kernel/installed_authority.h"

extern uint32_t absent_terminal(void);
extern uint32_t unavailable_login(const uint8_t *, uint32_t);
extern void observer(uint32_t);

static char serial[256], text[256];
static unsigned ns, nt, attempts, checked, revoked, why, status, writes;
void os_serial_putchar(char ch) { assert(ns + 1 < sizeof serial); serial[ns++] = ch; }
void os_serial_debug_putchar(char ch, bool fatal) { (void)ch; (void)fatal; abort(); }
void os_text_put(struct os_text *t, char ch) {
    (void)t; assert(nt + 1 < sizeof text); text[nt++] = ch;
}
static void expect(const char *line) {
    assert(!strcmp(text, line));
    unsigned p = 0;
    for (; *line; ++line) {
        if (*line == '\n') assert(serial[p++] == '\r');
        assert(serial[p++] == *line);
    }
    assert(p == ns);
    memset(serial, 0, sizeof serial); memset(text, 0, sizeof text); ns = nt = 0;
}
struct os_process_start_v1 os_process_installed_init_v1(void) {
    assert(status && !attempts++); return (struct os_process_start_v1){.status=status};
}
uint32_t os_process_boot_supervise_v1(void) {
    assert(attempts == 1 && !checked++ && !revoked); return why;
}
void os_process_boot_revoke_v1(void) { assert(checked == 1 && !revoked++); }
bool os_process_poll_v1(void) { abort(); }
void os_process_init_poll_v1(void) { abort(); }
bool os_console_poll_protected_v1(void) { abort(); }
void os_thread_yield(void) { abort(); }
struct os_process_wait_v1 os_process_wait_v1(uint64_t child, uint64_t end) {
    (void)child; (void)end; abort();
}
void os_installed_stop_v1(void) { abort(); }
bool os_process_installed_drained_v1(void) { abort(); }

static void refusal(uint32_t rc, uint32_t reason, const char *line) {
    status = rc; why = reason; attempts = checked = revoked = 0;
    assert(!start_init());
    assert(attempts == 1 && checked == OS_INSTALLED_AUTHORITY && revoked == checked);
    expect(line);
}

// No real task, broker or terminal. Discard private stderr in this fixture.
struct meridian_native_reply_v1 mrd_logind_call_v1(const struct meridian_native_call_v1 *r) {
    typedef struct meridian_native_reply_v1 Reply;
    assert((r->selector & ~UINT64_C(0xffffffff)) == MERIDIAN_NATIVE_TAG_V1);
    switch ((uint32_t)r->selector) {
    case MERIDIAN_NATIVE_INFO_V1: return (Reply){0, 15 | (1<<8) | (1<<9) | (1<<10)};
    case MERIDIAN_NATIVE_PID_V1: return (Reply){0, 1};
    case MERIDIAN_NATIVE_RECV_V1:
        assert(!r->d && r->c == 64); return (Reply){MERIDIAN_NATIVE_AGAIN_V1, 0};
    case MERIDIAN_NATIVE_TICKS_V1: return (Reply){0, 0};
    case MERIDIAN_NATIVE_WRITE_V1:
        assert(r->a == 3 && r->c && r->c <= 256 && !r->d); ++writes; return (Reply){0,r->c};
    default: abort(); // especially SEND (ready)
    }
}
static void login(void) {
    _Alignas(16) struct {
        struct meridian_native_entry_v1 h;
        uint8_t data[22];
    } record = {{MERIDIAN_NATIVE_TAG_V1, 86, 100, 1, {1,2,3,4,5}},
                "\1\0\26\0\1\0\0\0\14\0/sbin/logind"};
    assert(unavailable_login((const uint8_t *)&record, 86) == 5 && writes == 1);
    expect("");
}

int main(int argc, char **argv) {
#if OS_INSTALLED_MOUNT_TRACE
    if (argc == 2) {
        static const char *const lines[] = {
            "",
            "INSTALLED QA: first mount 1 1 1 0 0 7 0 0\n",
            "INSTALLED QA: first mount 2 1 4 1 0 2 2 6\nINSTALLED QA: mount split 1 6\n",
            "INSTALLED QA: first mount 2 1 5 1 0 2 2 2\nINSTALLED QA: mount split 1 2\n",
            "INSTALLED QA: first mount 2 2 4 1 0 2 2 0\n",
            "INSTALLED QA: first mount 2 4 4 1 0 2 2 0\n",
            "INSTALLED QA: first mount 1 3 9 0 0 2 0 0\n"
        };
        unsigned i = (unsigned)atoi(argv[1]); assert(i < 7);
        observer(i); os_installed_mount_failure_v1(); expect(lines[i]);
        os_installed_mount_failure_v1(); expect("");
        printf("observer case %u exact, repeat silent\n", i);
        return 0;
    }
#else
    (void)argc; (void)argv;
#endif
    assert(absent_terminal() == OS_BOOT_NO_CONSOLE);
    refusal(OS_PROCESS_IDENTITY, OS_BOOT_ABSENT, "INSTALLED: init not published; status=4\n");
    refusal(OS_PROCESS_IMAGE, OS_BOOT_ABSENT, "INSTALLED: init not published; status=5\n");
#if OS_INSTALLED_AUTHORITY
    refusal(OS_PROCESS_IDENTITY, absent_terminal(), "INSTALLED: protected console unavailable\n"
                                    "INSTALLED: init not published; status=4\n");
    // Formatter input only; no terminal or credentials constructed.
    refusal(OS_PROCESS_IDENTITY, OS_BOOT_NO_CREDENTIALS, "INSTALLED: credential provider unavailable\n"
                                    "INSTALLED: init not published; status=4\n");
    refusal(OS_PROCESS_IDENTITY, OS_BOOT_REVOKED, "INSTALLED: init not published; status=4\n");
#endif
    login();
    printf("refusals=%d; serial and text exact; no loop; absent logind assignment: code 5, no SEND\n",
           OS_INSTALLED_AUTHORITY ? 5 : 2);
}
