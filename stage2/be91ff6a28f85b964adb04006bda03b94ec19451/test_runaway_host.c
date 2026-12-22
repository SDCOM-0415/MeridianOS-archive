#include <stdio.h>
#define main baseline_shell_tests
#include "shell.c"
#undef main

static void state(struct session *s, unsigned stage) {
    assert(s->shell.remove.phase == stage);
}

int main(void) {
    struct session a = {0}, b = {0};
    init(&a, 0);
    init(&b, 1);
    send(a, "mkdir /DEMO\n");
    send(a, "write /DEMO/TEST.TXT retained\n");
    send(a, "write /.dot dotfile\n");
    send(b, "cd /DEMO\n");
    send(a, "runaway\n");
    state(&a, 0);
    assert(strstr(a.output, "return both TTYs"));
    send(b, "cd /\n");
    send(b, "edit NOTE.TXT\n");
    send(a, "runaway\n");
    state(&a, 0);
    assert(strstr(a.output, "Close editors"));
    send(b, "\003");

    send(a, "help runaway\n");
    state(&a, 0);
    assert(strstr(a.output, "three separate y"));
    send(a, "runaway -f\n");
    state(&a, 0);

    send(a, "runaway\n");
    state(&a, 1);
    send(a, "\n");
    state(&a, 0);
    send(a, "runaway\n");
    state(&a, 1);
    send(a, "y\r\n");
    state(&a, 2);
    send(a, "yy\n");
    state(&a, 0);
    send(a, "runaway\n");
    const char buffered[] = "y\r\ny\r\ny\r\n";
    for (size_t i=0; i<sizeof buffered-1; ++i)
        assert(os_tty_receive(&a.tty, (unsigned char)buffered[i]));
    while (os_shell_poll(&a.shell)) {}
    state(&a, 2); /* Typeahead before the second prompt is discarded. */
    send(a, "y\r\n");
    state(&a, 3);
    send(a, "\003");
    state(&a, 0);
    send(a, "runaway\n");
    state(&a, 1);
    send(a, "y");
    os_tty_menu_focus_v1(&a.tty, false);
    assert(os_shell_poll(&a.shell));
    state(&a, 0);
    send(a, "cat /DEMO/TEST.TXT\n");
    assert(strstr(a.output, "\nretained\n"));

    send(a, "runaway\n");
    for (unsigned step = 1; step <= 3; ++step) {
        state(&a, step);
        assert(os_tty_keyboard_v1(&a.tty, 'y'));
        assert(os_shell_poll(&a.shell));
        assert(os_tty_keyboard_v1(&a.tty, '\n'));
        assert(os_shell_poll(&a.shell));
    }
    state(&a, 0);
    assert(strstr(a.output,"Runaway complete"));
    send(b, "ls /\n");
    assert(strstr(b.output, "(empty)"));
    send(a, "rm -rf /\n");
    assert(strstr(a.output, "Protected root:"));
    send(a, "mkdir /AGAIN\n");
    send(a, "ls /\n");
    assert(strstr(a.output, "AGAIN/"));
    puts("PASS root/editor preconditions, side-effect-free help, no -f override, empty/invalid/Ctrl+C cancellations, CRLF, typeahead, VT switch, three PS/2 confirmations, empty/reusable root, rm root protection");
    return 0;
}
