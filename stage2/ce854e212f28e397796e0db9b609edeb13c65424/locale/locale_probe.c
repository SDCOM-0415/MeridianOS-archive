#include <assert.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <os/locale.h>
#include <os/text.h>
#include <os/virtio_blk.h>

static unsigned stored, writes;
static bool fail;
unsigned os_language_load_v1(void) { return stored; }
bool os_language_save_v1(unsigned language) {
    ++writes;
    if (!fail) stored = language;
    return !fail;
}

static char replay[256];
static size_t used;
static void collect(char byte) {
    assert(used+1 < sizeof replay);
    replay[used++] = byte;
    replay[used] = 0;
}
static void feed(struct os_text *screen, const char *message) {
    while (*message) os_text_put(screen, *message++);
}
static void expect(struct os_text *screen, const char *expected) {
    replay[0] = 0;
    used = 0;
    os_text_replay_line(screen, collect);
    assert(!strcmp(replay, expected));
}
int main(void) {
    stored = UINT32_MAX;
    os_locale_init_v1();
    assert(os_locale_id_v1() == 1 && !strcmp(os_locale_name_v1(), "en"));
    assert(strstr(os_locale_command_v1(""), "Language: en"));
    assert(strstr(os_locale_command_v1("zh-CN?"), "Usage"));
    assert(!writes);
    assert(strstr(os_locale_command_v1("zh-CN"), "已保存"));
    assert(stored == 2 && writes == 1);
    os_locale_init_v1();
    assert(!strcmp(os_locale_name_v1(), "zh-CN"));
    assert(!strcmp(os_tr_v1("help - commands\n"),"help - 命令列表\n"));
    assert(!strcmp(os_tr_v1("other"),"other"));
    assert(strstr(os_locale_command_v1("zh-TW"), "已儲存"));
    os_locale_init_v1();
    assert(!strcmp(os_tr_v1("help - commands\n"),"help - 指令清單\n"));
    assert(stored == 3 && writes == 2);
    fail = true;
    assert(strstr(os_locale_command_v1("en"), "Not saved"));
    assert(os_locale_id_v1() == 1 && stored == 3);
    os_locale_init_v1();
    assert(os_locale_id_v1() == 3);
    static struct os_text screen, inactive;
    static uint8_t bytes[1024 * 768 * 4], snapshot[sizeof bytes];
    struct os_framebuffer fb = {
        .base = (uintptr_t)bytes, .size = sizeof bytes, .width = 1024, .height = 768,
        .pitch = 1024*4, .format = OS_PIXEL_RGBX,
    };
    assert(os_text_init(&screen, &fb, true) && os_text_init(&inactive, &fb, true));
    os_text_show(&screen);
    feed(&screen,"中");
    assert(screen.col == 2);
    size_t ink = 0;
    for (size_t i = 0; i < sizeof bytes; i+=4)
        if (bytes[i] == 0xe0 && bytes[i+1] == 0xed && bytes[i+2] == 0xff) ++ink;
    assert(ink > 16 && ink < 256);
    feed(&screen,"文。");
    expect(&screen, "中文。");
    feed(&screen, "\b!\b\b");
    expect(&screen, "中");
    os_text_clear(&screen);
    expect(&screen, "");
    feed(&screen,"\xe4");
    feed(&inactive,"繁體中文");
    feed(&screen,"\xb8\xad");
    expect(&screen,"中");
    expect(&inactive,"繁體中文");
    os_text_clear(&screen);
    feed(&screen, "TTY1 OS> lang zh-TW\n");
    feed(&screen, os_locale_command_v1(""));
    feed(&screen, "TTY1 OS> help\n");
    feed(&screen, os_tr_v1("help - commands\n"));
    feed(&screen, os_tr_v1("System: version clear uptime date uname whoami hostname env history\n"));
    feed(&screen, os_tr_v1("Resources: ps free df mem pci ticks threads sched disk\n"));
    feed(&screen, os_tr_v1("Files: ls cd pwd cat write mkdir rm cp mv touch edit\n"));
    feed(&screen, os_tr_v1("Control: lang reboot shutdown install tty echo raw fault\n"));
    feed(&screen, "TTY1 OS> ");
    memcpy(snapshot, bytes, sizeof bytes);
    os_text_hide(&screen);
    os_text_show(&inactive);
    assert(memcmp(bytes, snapshot, sizeof bytes));
    os_text_hide(&inactive);
    os_text_show(&screen);
    assert(!memcmp(bytes,snapshot,sizeof bytes));
    fb.width=64;
    fb.height=46;
    fb.pitch=64*4;
    assert(os_text_init(&screen, &fb, true));
    os_text_show(&screen);
    feed(&screen, "1234567繁體中文");
    expect(&screen, "1234567繁體中文");
    assert(screen.row == 1 && screen.col == 8);
    os_text_clear(&screen);
    feed(&screen,"\xe0\x80\x80!");
    expect(&screen,"?!");
    os_text_clear(&screen);
    feed(&screen,"\xef\xbf\xbf!");
    expect(&screen,"?!");
    os_text_clear(&screen);
    feed(&screen,"\xe4\nnext");
    expect(&screen,"next");
    fb.width=22;
    assert(os_text_init(&screen,&fb,true));
    os_text_show(&screen);
    feed(&screen,"中");
    expect(&screen,"?");
    puts("PASS: locale en/zh-CN/zh-TW, storage success/failure/corruption; UTF-8 cells, glyph pixels, VT redraw, soft wrap, malformed sequences, 1-column bounds");
}
