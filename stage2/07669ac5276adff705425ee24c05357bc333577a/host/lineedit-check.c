#include <stdio.h>
#define main upstream_console
#include "tests/console.c"
#undef main
#define main upstream_shell
#include "tests/shell.c"
#undef main
#include "src/kernel/console.c"
#include <os/tty_input.h>

static void line(struct session *s, const char *expected, unsigned cursor) {
    assert(s->tty.line.length == strlen(expected));
    assert(!memcmp(s->tty.line.bytes, expected, strlen(expected)+1));
    assert(s->tty.line.cursor == cursor);
}

static void snapshot(struct os_text *t, const char *expected) {
    unsigned offset = 0;
    for (unsigned row = 0; row < t->rows && expected[offset]; ++row) {
        unsigned slot = (row+t->origin) % t->rows;
        for (unsigned col = 0; col < t->cols && expected[offset]; ++col) {
            unsigned actual = t->lines[slot].cells[col];
            if (actual != (uint8_t)expected[offset]) {
                fprintf(stderr, "Expected %c got 0x%x at row %u col %u\n",
                        expected[offset], actual, row, col);
                abort();
            }
            offset++;
        }
    }
    assert(!expected[offset]);
}

int main(void) {
    setbuf(stdout, NULL);
    struct session a = {0}, b = {0};
    init(&a, 0);
    init(&b, 1);
    send(a, "whoami\nmem\nhistory\n");
    send(a, "drft\033[D\033[D\033[A"); line(&a, "mem", 3);
    send(a, "\033OA"); line(&a,"whoami",6);
    send(a, "\033[A"); line(&a,"whoami",6);
    send(b, "\033[A"); line(&b,"",0);
    assert(os_tty_keyboard_v1(&a.tty, OS_TTY_KEY_DOWN)); line(&a,"mem",3);
    send(a,"\033OB"); line(&a,"drft",2);
    send(a, "a"); line(&a,"draft",3);
    send(a,"\033[A\003\033[B"); line(&a,"",0);
    send(a,"mem\033[D\033[A\025\033[B"); line(&a,"",0);
    for (int i = 0; i < 20; ++i) {
        char cmd[20]; snprintf(cmd,sizeof cmd,"test%d\n",i);
        input(&a, cmd, strlen(cmd));
    }
    send(a,"z");
    for (int i = 0; i < 20; ++i) send(a,"\033[A");
    line(&a,"test8",5);
    for (int i = 0; i < 20; ++i) send(a,"\033[B");
    line(&a,"z",1);
    puts("PASS per-console history, draft/caret restore, interrupted/cancelled browse, 12-entry ring");
    send(a,"\025hem\033[1~\033[3~\033[Hme\033[C\b\033[D\033[C\033[4~"); line(&a,"mem",3);
    send(a,"\033OH\033OF\033[7~\033[8~\033[D\n");
    assert(strstr(a.output, "MEM total_pages="));
    send(a,"disk\033[\n");
    assert(!disk_calls && strstr(a.output,"Invalid command input."));
    send(a,"disk\033[234~\n");
    assert(!disk_calls && strstr(a.output,"Invalid command input."));
    send(a,"disk\033[\003");
    assert(!disk_calls && strstr(a.output,"Interrupted"));
    send(a,"raw\n\033"); assert(strstr(a.output,"RAW byte=0x1b"));
    send(a,"echo off\n");
    send(a,"private\033[A\t\033[D");
    assert(!a.used);
    send(a,"\necho on\nhistory\n"); assert(!strstr(a.output,"private"));
    puts("PASS ANSI + SS3 editing, Enter midline, malformed/incomplete escape rejection, raw, echo off");
    a.shell.install_mode = 1;
    send(a, "ERASE vd0\t\033[A");
    line(&a,"ERASE vd0\t",10);
    send(a, "\n");
    assert(!a.shell.install_mode && strstr(a.output,"Invalid command input."));
    assert(!os_tty_edit_v1(NULL,'a'));
    struct os_tty_line_v1 wrong = {.length = 128, .cursor = 4};
    assert(!os_tty_edit_v1(&wrong,'a'));
    wrong.length = 0;
    assert(!os_tty_edit_v1(&wrong,'a'));
    puts("PASS installer Tab literal and malformed line bounds");
    char full[128]; memset(full,'m',127); full[127] = 0;
    input(&a,full,127); send(a,"\033[H\033[D\033[3~m"); line(&a,full,1);
    send(a,"m\033[A\033[D\b\n"); assert(strstr(a.output,"Input too long."));
    puts("PASS full-length insertion, overflow non-execution");
    static uint8_t pixels[208*136*4];
    struct os_framebuffer fb={.base=(uintptr_t)pixels,.size=sizeof pixels,.width=208,
        .height=136,.pitch=208*4,.format=OS_PIXEL_RGBX};
    assert(os_console_init(&fb));
    struct os_shell shell = {0};
    assert(os_shell_init(&shell,os_console_tty(0),0));
    const char *expected = "TTY1 OS> abcdefghijklmnopqrstuvwxyz123456789";
    assert(os_tty_clear(&shell.device));
    assert(os_chardev_write(&shell.device, "TTY1 OS> ", 9) == 9);
    serial("abcdefghijklmnopqrstuvwxyz123456789");
    assert(vt[0].screen.cols == 32);
    snapshot(&vt[0].screen,expected);
    serial("\033[H");
    for (unsigned i=0; i<24; ++i) inject(&key,OS_TTY_KEY_RIGHT);
    snapshot(&vt[0].screen,expected);
    serial("\033[H\033[C\033[C\033[C");
    unsigned before = length;
    serial("\0352\0351");
    assert(strstr(output + before, expected));
    for (unsigned i=0; i<32; ++i) assert(output[length-1-i]=='\b');
    snapshot(&vt[0].screen,expected);
    serial("\033[3~");
    snapshot(&vt[0].screen,"TTY1 OS> abcefghijklmnopqrstuvwxyz123456789 ");
    serial("d");
    snapshot(&vt[0].screen,expected);
    serial("\n");
    snapshot(&vt[0].screen,expected);
    assert(vt[0].screen.row==2 && vt[0].screen.col==0);
    assert(os_shell_poll(&shell)); 
    serial("me\033[");
    inject(&key,'x'); inject(&uart, 'D');
    inject(&key, OS_TTY_KEY_DELETE);
    inject(&key, 'm'); inject(&key,'\n');
    assert(os_shell_poll(&shell)); assert(strstr(output,"MEM total_pages="));
    puts("PASS wrapped mid-line edits/Enter, VT suffix and caret, interleaved PS/2 + COM1");
}
