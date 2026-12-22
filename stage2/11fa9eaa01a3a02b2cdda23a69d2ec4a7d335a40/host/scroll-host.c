/* Standalone framebuffer regression. Build with scroll-host.sh.
 * Reference: old full repaint; exercise real text/surface/pixel codec.
 * Inspect surface writes only in the DUT, never on the reference plane. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <os/text.h>
#include <os/shell_modules.h>

bool reference_init(struct os_text *, const struct os_framebuffer *, bool);
void reference_hide(struct os_text *);
void reference_show(struct os_text *);
void reference_clear(struct os_text *);
void reference_put(struct os_text *, char);

static struct os_text dut[2], ref[2];
static uint8_t *actual, *expected;
static size_t size;
static unsigned active, comparisons;
static unsigned full_clears, damage_above, writes, last_row;
static bool watching;

void __real_os_surface_fill(const struct os_surface *, uint32_t, uint32_t,
                            uint32_t, uint32_t, uint32_t);
void __wrap_os_surface_fill(const struct os_surface *s, uint32_t x, uint32_t y,
                            uint32_t w, uint32_t h, uint32_t color) {
    if (watching && s->pixels == actual + 5) {
        writes += w*h;
        if (w && h && y < last_row) ++damage_above;
        if (!x && !y && w == s->width && h == s->height) ++full_clears;
    }
    __real_os_surface_fill(s, x, y, w, h, color);
}

static void verify(void) {
    for (unsigned i = 0; i < 2; ++i) {
        const struct os_text *a = &dut[i], *b = &ref[i];
        assert(a->origin == b->origin && a->row == b->row && a->col == b->col);
        assert(a->visible == b->visible && a->remaining == b->remaining && a->utf8 == b->utf8);
        assert(!memcmp(a->lines, b->lines, sizeof a->lines));
    }
    if (memcmp(actual, expected, size)) {
        size_t index = 0;
        while (index < size && actual[index] == expected[index]) ++index;
        fprintf(stderr, "mismatch: check %u offset %zu VT %u row %u col %u origin %u\n",
                comparisons, index, active, dut[active].row, dut[active].col, dut[active].origin);
        abort();
    }
    ++comparisons;
}

static void start(unsigned w, unsigned h, enum os_pixel_format format, bool cursor) {
    unsigned pitch = w*4 + 13;  /* unaligned scanlines, padding, guards */
    size = pitch*h + 17;
    actual = malloc(size);
    expected = malloc(size);
    assert(actual && expected);
    memset(actual, 0xa5, size);
    memset(expected, 0xa5, size);
    struct os_framebuffer fb = { .size = pitch*h, .width = w, .height = h,
                                 .pitch = pitch, .format = format };
    for (unsigned i = 0; i < 2; ++i) {
        fb.base = (uintptr_t)(actual + 5);
        assert(os_text_init(&dut[i], &fb, cursor));
        fb.base = (uintptr_t)(expected + 5);
        assert(reference_init(&ref[i], &fb, cursor));
    }
    active = 0;
    os_text_show(&dut[0]);
    reference_show(&ref[0]);
    verify();
}

static void end(void) {
    const struct os_surface *s = &dut[0].surface;
    for (size_t i = 0; i < size; ++i) {
        if (i < 5 || i >= size-12 || (i-5) % s->pitch >= s->width*4) assert(actual[i] == 0xa5);
    }
    free(actual);
    free(expected);
}

static void put(unsigned which, char byte) {
    os_text_put(&dut[which], byte);
    reference_put(&ref[which], byte);
}

static void switch_vt(void) {
    os_text_hide(&dut[active]);
    reference_hide(&ref[active]);
    active ^= 1;
    os_text_show(&dut[active]);
    reference_show(&ref[active]);
    verify();
}

static void check_repeated(unsigned width, unsigned height, enum os_pixel_format fmt, bool baseline) {
    start(width, height, fmt, true);
    struct os_text *t = &dut[0];
    for (unsigned y = 0; y < t->rows; ++y) {
        for (unsigned x = 0; x < t->cols; ++x) put(0, 'M');
        if (y + 1 < t->rows) put(0, '\n');
    }
    verify();
    full_clears = damage_above = writes = 0;
    last_row = 8 + (t->rows-1)*10*t->scale;
    watching = true;
    put(0, '\n');
    watching = false;
    verify();
    printf("%ux%u, %ux%u grid, single bottom LF: full clears %u; "
           "writes touching unchanged rows %u; total pixels written %u\n",
           width,height,t->cols,t->rows,full_clears,damage_above,writes);
    assert(baseline ? full_clears == 1 : !full_clears && !damage_above);
    for (unsigned x = 0; x < t->cols; ++x) put(0, 'M');
    full_clears = damage_above = writes = 0;
    watching = true;
    put(0, 'g');
    watching = false;
    verify();
    printf("%ux%u, single bottom soft wrap: full clears %u; "
           "writes touching unchanged rows %u; total pixels written %u\n",
           width,height,full_clears,damage_above,writes);
    assert(baseline ? full_clears == 1 : !full_clears && !damage_above);
    end();
}

static void stress(unsigned w, unsigned h, enum os_pixel_format fmt, bool cursor) {
    start(w,h,fmt,cursor);
    /* Align and shift wide tails, wrap pads, hard/soft wraps and cursor moves;
     * include invalid and incomplete UTF-8, hidden writes, explicit clear. */
    const char *samples[] = {"abc", "文", "中文", "系", "文   ", "版", "目录",
         "一", "\n", " ", "\r", "\b", "\b\b", "\n\n", "  qpy_~", "\r  \b\b",
         "\xEF", "\x81", "\xE0\x80\x80", "\xE0\xE1", "\xff", "\n--", "A\nB\n"};
    unsigned r = 37;
    for (unsigned i = 0; i < 2600; ++i) {
        r = 1664525u * r + 1013904223u;
        unsigned which = active ^ ((r & 7u) == 0);
        if (i % 83 == 74) switch_vt();
        if (i % 353 == 42) {
            os_text_clear(&dut[which]);
            reference_clear(&ref[which]);
            verify();
        }
        const char *s = samples[(r >> 9) % (sizeof samples/sizeof *samples)];
        while (*s) {
            put(which, *s++);
            if (size < 100000 || (i % 17) == 0) verify();
        }
    }
    verify();
    switch_vt();
    switch_vt();
    end();
}

int main(int argc, char **argv) {
    setbuf(stdout, NULL);
    bool baseline = argc == 2 && !strcmp(argv[1], "--baseline");
    check_repeated(1024, 768, OS_PIXEL_BGRX, baseline);
    check_repeated(1280, 800, OS_PIXEL_RGBX, baseline);
    if (!baseline) {
        stress(22,26,OS_PIXEL_BGRX,true);   /* 1x1 */
        stress(28,36,OS_PIXEL_RGBX,true);   /* 2x2 */
        stress(64,46,OS_PIXEL_BGRX,false);  /* hidden cursor/log plane */
        stress(83,68,OS_PIXEL_RGBX,true);   /* odd columns, 1x */
        stress(983,520,OS_PIXEL_BGRX,true); /* 2x */
    }
    printf("PASS: locale=%d, %u pixel+state comparisons vs 73235d2 full-repaint reference\n",
           OS_SHELL_LOCALE, comparisons);
}
