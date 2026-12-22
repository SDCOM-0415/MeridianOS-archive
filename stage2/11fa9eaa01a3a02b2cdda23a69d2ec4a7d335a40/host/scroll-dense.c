/* Check the worst-case dirty set (alternating full rows of M and 中).
 * Disable the cursor overlay to count just the scroll operation. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <os/text.h>

static uint8_t *hits;
static size_t total, overlaps;
static struct os_text text;
void __real_os_surface_fill(const struct os_surface *, uint32_t, uint32_t,
                            uint32_t, uint32_t, uint32_t);
void __wrap_os_surface_fill(const struct os_surface *s, uint32_t x, uint32_t y,
                            uint32_t w, uint32_t h, uint32_t color) {
    if (hits) {
        assert(x + w <= s->width && y + h <= s->height);
        for (uint32_t j = y; j < y+h; ++j) {
            for (uint32_t i = x; i < x+w; ++i) {
                ++total;
                if (hits[j * s->width + i]++) ++overlaps;
            }
        }
    }
    __real_os_surface_fill(s, x, y, w, h, color);
}

static void check(unsigned w, unsigned h, enum os_pixel_format format, int baseline) {
    unsigned pitch = w*4 + 7;
    size_t size = (size_t)pitch*h;
    uint8_t *fb = malloc(size), *shift = malloc(size);
    assert(fb && shift);
    memset(fb, 0x5a, size);
    struct os_framebuffer mode = { .base = (uintptr_t)fb, .width = w, .height = h,
                                   .format = format, .pitch = pitch, .size = size };
    assert(os_text_init(&text, &mode, false));
    os_text_show(&text);
    memcpy(shift, fb, size);
    for (unsigned y = 0; y < text.rows; ++y) {
        if (y) os_text_put(&text, '\n');
        if (y & 1) {
            for (unsigned x = 0; x+1 < text.cols; x += 2) {
                unsigned col = text.col;
                for (const char *s = "中"; *s; ++s) os_text_put(&text, *s);
                assert(text.col == col + 2);
            }
            if (text.cols & 1) os_text_put(&text, 'g');
        } else {
            for (unsigned x = 0; x < text.cols; ++x) os_text_put(&text, 'M');
        }
        assert(text.col == text.cols && text.row == y);
    }
    const unsigned cw = text.scale * 6, ch = text.scale * 10;
    for (unsigned y = 8; y < 8 + (text.rows - 1) * ch; ++y)
        memcpy(shift + y*pitch + 32, fb + (y+ch)*pitch + 32, text.cols*cw*4);
    total = overlaps = 0;
    hits = calloc(w*h, 1);
    assert(hits);
    os_text_put(&text, '\n');
    assert(!memcmp(fb, shift, size));
    size_t missed = 0, outside = 0;
    for (unsigned y = 0; y < h; ++y) {
        for (unsigned x = 0; x < w; ++x) {
            int grid = x >= 8 && y >= 8 && x < 8 + text.cols*cw && y < 8 + text.rows*ch;
            if (grid) missed += !hits[y*w+x];
            else outside += hits[y*w+x] != 0;
        }
    }
    printf("%ux%u dense LF: pixel writes=%zu, overdraw=%zu, missed=%zu, "
           "outside grid=%zu, matches previous scanout shifted 1 row\n",
           w, h, total, overlaps, missed, outside);
    assert(!missed);
    if (baseline) assert(overlaps && outside);
    else assert(!overlaps && !outside && total == (size_t)text.cols*cw*text.rows*ch);
    free(shift); free(fb); free(hits); hits = NULL;
}
int main(int argc, char **argv) {
    int baseline = argc == 2 && !strcmp(argv[1], "--baseline");
    check(64, 46, OS_PIXEL_RGBX, baseline);
    check(1024, 768, OS_PIXEL_BGRX, baseline);
    check(1280, 800, OS_PIXEL_RGBX, baseline);
    check(1941, 1301, OS_PIXEL_BGRX, baseline); /* capped 160x64 */
}
