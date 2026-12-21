/* Host regression: test actual raster output, not helper return values. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/text.h>
#include <os/shell_modules.h>
#if OS_SHELL_LOCALE
#include "shell_glyphs.h"
#endif

enum { stride = 1024, height = 768, pad = 8, bg = 0x101b29, fg = 0xe0edff };
static uint32_t pixels[stride * height], copy[stride * height];
static struct os_text text;

static uint32_t at(unsigned x, unsigned y) {
    return pixels[(pad + y) * stride + pad + x];
}
static int has_ink(unsigned y, unsigned k) {
    for (unsigned x = 0; x < 5*k; ++x)
        if (at(x,y) == fg) return 1;
    return 0;
}
static void emit(const char *s) {
    while (*s) os_text_put(&text,*s++);
}
static void new_plane(unsigned k) {
    const struct os_framebuffer fb = {
        .base = (uintptr_t)pixels, .size = sizeof pixels, .width = k==1 ? 64 : stride,
        .height = k==1 ? 46 : height, .pitch = stride * sizeof(uint32_t),
        .format = OS_PIXEL_BGRX,
    };
    memset(pixels,0xaa,sizeof pixels);
    assert(os_text_init(&text,&fb,true) && text.scale == k);
    os_text_show(&text);
}
static void check(unsigned k) {
    new_plane(k);
    for(char ch='!'; ch<='~'; ++ch) {
        os_text_put(&text,'\r');
        os_text_put(&text,ch);
        assert(text.col == 1);
        int any=0;
        for(unsigned y=0;y<9*k;y++) any |= has_ink(y,k);
        assert(any);
        for(unsigned y=9*k;y<10*k;y++) assert(!has_ink(y,k));
        if ((ch>='a'&&ch<='z') || (ch>='A'&&ch<='Z') || (ch>='0'&&ch<='9')) {
            assert(has_ink(7*k-1,k));
            for(unsigned y=7*k; y<9*k;y++) assert(has_ink(y,k) == !!strchr("gjpqy",ch));
        }
        if (strchr("acegmnopqrsuvwxyz",ch)) {
            for(unsigned y=0;y<2*k;y++) assert(!has_ink(y,k));
            for(unsigned y=2*k;y<7*k;y++) assert(has_ink(y,k));
        }
    }
    /* Verify every 16x16 bit, including the last row/column of every
     * glyph in compact mode. Test only coverage, not the color model. */
#if OS_SHELL_LOCALE
    size_t count = sizeof shell_font.glyphs / sizeof shell_font.glyphs[0];
    for (size_t i=0; i<count; ++i) {
        const struct shell_glyph *g = &shell_font.glyphs[i];
        os_text_put(&text,'\r');
        os_text_put(&text,(char)(0xe0 | (g->code >> 12)));
        os_text_put(&text,(char)(0x80 | ((g->code >> 6) & 63)));
        os_text_put(&text,(char)(0x80 | (g->code & 63)));
        assert(text.col == 2);
        unsigned step=2/k;
        for(unsigned y=0;y<8*k;y++)
            for(unsigned x=0;x<8*k;x++) {
                unsigned covered=0;
                for (unsigned a=0;a<step;a++)
                    for(unsigned b=0;b<step;b++)
                        covered += !!(g->rows[y*step+a] & (0x8000u>>(x*step+b)));
                uint32_t color = at(2*k+x,y);
                assert((color!=bg) == (covered>0));
                assert((color==fg) == (covered==step*step));
            }
        for(unsigned y=8*k;y<10*k;y++)
            for(unsigned x=0;x<12*k;x++) assert(at(x,y)==bg);
    }
#else
    size_t count = 0;
    emit("\r命");
    assert(text.col == 1 && text.lines[0].cells[0] == '?');
#endif
    /* Last-column cursor and wrap must not erase the final descender. */
    os_text_clear(&text);
    for(unsigned x=1;x<text.cols;x++) os_text_put(&text,' ');
    os_text_put(&text,'p');
    unsigned tail=(text.cols-1)*6*k;
    assert(at(tail,9*k-1)==fg && at(tail,9*k)==0x63dfd1);
    os_text_put(&text,'g');
    assert(text.row==1 && text.col==1 && at(tail,9*k-1)==fg && at(tail,9*k)==bg);
    for(unsigned i=0;i<text.rows;i++) emit("pgjyq 命\n");
    memcpy(copy,pixels,sizeof copy);
    os_text_hide(&text);
    os_text_show(&text);
    assert(!memcmp(copy,pixels,sizeof copy));
    if (k==1) assert(pixels[64]==0xaaaaaaaa);
    printf("PASS scale=%u locale=%d: 94 printable non-space ASCII; %zu CJK glyphs; last-column cursor, wrap, scroll and redraw\n",k,OS_SHELL_LOCALE,count);
}
int main(void) { check(1); check(2); }
