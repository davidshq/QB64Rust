// Tests of the font statements (libqb/internal/c/libqb/src/fonts.cpp): _PRINTSTRING, _PRINTWIDTH, _LOADFONT,
// _FONT, _FONTWIDTH, _FONTHEIGHT, _FREEFONT and _PRINTMODE, called as generated code calls them. Every value was
// recorded from qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, by the same calls in a header built with
// it. The loaded-font checks use Windows' Courier New (C:/Windows/Fonts/cour.ttf) and are skipped without it.

#include "check.h"

#include <algorithm>
#include <cstdio>
#include <string>

// libqb's font tables (libqb.cpp holds them).
extern int32 lastfont;

namespace fonts_help {

// A sum of an image's pixel bytes, each weighted by its place; its handle is _NEWIMAGE's.
inline int64_t pixels(int32_t handle) {
    const img_struct *im = &img[-handle];
    int64_t s = 0, n = (int64_t)im->width * im->height * im->bytes_per_pixel;
    for (int64_t k = 0; k < n; k++)
        s += (int64_t)im->offset[k] * (k % 9973 + 1);
    return s;
}

// A new image of 64 by 32 pixels in a mode, with a color and a background color set; its handle.
inline int32_t image(int32_t mode, uint32_t color, uint32_t background) {
    int32_t h = func__newimage(64, 32, mode, 1);
    img[-h].color = color;
    img[-h].background_color = background;
    return h;
}

// Draws text with _PRINTSTRING onto an image and returns the error it raised (0 for none).
inline int32_t draw(int32_t h, float x, float y, const char *text, int32_t step = 0) {
    sub__printstring(x, y, libqb_test::string_of(text), h, 2 | step);
    return libqb_test::take_error();
}

// The font file the loaded-font checks use: Courier New, which every Windows has.
inline const char *font_file() {
    return "C:/Windows/Fonts/cour.ttf";
}

// Whether the font file is there.
inline bool have_font_file() {
    FILE *f = fopen(font_file(), "rb");
    if (!f)
        return false;
    fclose(f);
    return true;
}

// The bytes of the font file as a string, for _LOADFONT's "MEMORY".
inline std::string font_bytes() {
    std::string s;
    FILE *f = fopen(font_file(), "rb");
    if (!f)
        return s;
    char buf[65536];
    size_t n;
    while ((n = fread(buf, 1, sizeof buf, f)) > 0)
        s.append(buf, n);
    fclose(f);
    return s;
}

} // namespace fonts_help
using namespace fonts_help;

namespace fonts_test {

using namespace libqb_test;

void check_printstring() {
    int32_t h;
    h = image(13, 14, 1); sub__printmode(1, h, 1);
    CHECK_INT("mode 13 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 13 printmode 1: pixels", pixels(h), 673421LL);
    CHECK_INT("mode 13 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 13 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(13, 14, 1); sub__printmode(2, h, 1);
    CHECK_INT("mode 13 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 13 printmode 2: pixels", pixels(h), 569870LL);
    CHECK_INT("mode 13 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 13 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(13, 14, 1); sub__printmode(3, h, 1);
    CHECK_INT("mode 13 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 13 printmode 3: pixels", pixels(h), 103551LL);
    CHECK_INT("mode 13 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 13 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(1, h, 1);
    CHECK_INT("mode 12 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 12 printmode 1: pixels", pixels(h), 2161894LL);
    CHECK_INT("mode 12 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 12 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(2, h, 1);
    CHECK_INT("mode 12 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 12 printmode 2: pixels", pixels(h), 805930LL);
    CHECK_INT("mode 12 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 12 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(3, h, 1);
    CHECK_INT("mode 12 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 12 printmode 3: pixels", pixels(h), 1355964LL);
    CHECK_INT("mode 12 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 12 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(9, 11, 2); sub__printmode(1, h, 1);
    CHECK_INT("mode 9 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 9 printmode 1: pixels", pixels(h), 1339481LL);
    CHECK_INT("mode 9 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 9 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(9, 11, 2); sub__printmode(2, h, 1);
    CHECK_INT("mode 9 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 9 printmode 2: pixels", pixels(h), 809787LL);
    CHECK_INT("mode 9 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 9 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(9, 11, 2); sub__printmode(3, h, 1);
    CHECK_INT("mode 9 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 9 printmode 3: pixels", pixels(h), 529694LL);
    CHECK_INT("mode 9 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 9 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(1, 3, 1); sub__printmode(1, h, 1);
    CHECK_INT("mode 1 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 1 printmode 1: pixels", pixels(h), 225666LL);
    CHECK_INT("mode 1 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 1 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(1, 3, 1); sub__printmode(2, h, 1);
    CHECK_INT("mode 1 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 1 printmode 2: pixels", pixels(h), 122115LL);
    CHECK_INT("mode 1 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 1 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(1, 3, 1); sub__printmode(3, h, 1);
    CHECK_INT("mode 1 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 1 printmode 3: pixels", pixels(h), 103551LL);
    CHECK_INT("mode 1 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 1 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(2, 1, 0); sub__printmode(1, h, 1);
    CHECK_INT("mode 2 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 2 printmode 1: pixels", pixels(h), 40705LL);
    CHECK_INT("mode 2 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 2 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(2, 1, 0); sub__printmode(2, h, 1);
    CHECK_INT("mode 2 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 2 printmode 2: pixels", pixels(h), 40705LL);
    CHECK_INT("mode 2 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 2 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(2, 1, 0); sub__printmode(3, h, 1);
    CHECK_INT("mode 2 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 2 printmode 3: pixels", pixels(h), 0LL);
    CHECK_INT("mode 2 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 2 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(256, 200, 17); sub__printmode(1, h, 1);
    CHECK_INT("mode 256 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 256 printmode 1: pixels", pixels(h), 21881447LL);
    CHECK_INT("mode 256 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 256 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(256, 200, 17); sub__printmode(2, h, 1);
    CHECK_INT("mode 256 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 256 printmode 2: pixels", pixels(h), 16118600LL);
    CHECK_INT("mode 256 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 256 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(256, 200, 17); sub__printmode(3, h, 1);
    CHECK_INT("mode 256 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 256 printmode 3: pixels", pixels(h), 5762847LL);
    CHECK_INT("mode 256 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 256 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(1, h, 1);
    CHECK_INT("mode 32 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 32 printmode 1: pixels", pixels(h), 681470729LL);
    CHECK_INT("mode 32 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 32 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(2, h, 1);
    CHECK_INT("mode 32 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 32 printmode 2: pixels", pixels(h), 205617637LL);
    CHECK_INT("mode 32 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 32 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(3, h, 1);
    CHECK_INT("mode 32 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 32 printmode 3: pixels", pixels(h), 475853092LL);
    CHECK_INT("mode 32 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 32 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(7, 5, 9); sub__printmode(1, h, 1);
    CHECK_INT("mode 7 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 7 printmode 1: pixels", pixels(h), 1135484LL);
    CHECK_INT("mode 7 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 7 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(7, 5, 9); sub__printmode(2, h, 1);
    CHECK_INT("mode 7 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 7 printmode 2: pixels", pixels(h), 203525LL);
    CHECK_INT("mode 7 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 7 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(7, 5, 9); sub__printmode(3, h, 1);
    CHECK_INT("mode 7 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 7 printmode 3: pixels", pixels(h), 931959LL);
    CHECK_INT("mode 7 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 7 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(10, 3, 0); sub__printmode(1, h, 1);
    CHECK_INT("mode 10 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 10 printmode 1: pixels", pixels(h), 220851LL);
    CHECK_INT("mode 10 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 10 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(10, 3, 0); sub__printmode(2, h, 1);
    CHECK_INT("mode 10 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 10 printmode 2: pixels", pixels(h), 220851LL);
    CHECK_INT("mode 10 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 10 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(10, 3, 0); sub__printmode(3, h, 1);
    CHECK_INT("mode 10 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 10 printmode 3: pixels", pixels(h), 0LL);
    CHECK_INT("mode 10 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 10 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(11, 1, 0); sub__printmode(1, h, 1);
    CHECK_INT("mode 11 printmode 1: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 11 printmode 1: pixels", pixels(h), 80593LL);
    CHECK_INT("mode 11 printmode 1: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 11 printmode 1: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(11, 1, 0); sub__printmode(2, h, 1);
    CHECK_INT("mode 11 printmode 2: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 11 printmode 2: pixels", pixels(h), 80593LL);
    CHECK_INT("mode 11 printmode 2: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 11 printmode 2: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    h = image(11, 1, 0); sub__printmode(3, h, 1);
    CHECK_INT("mode 11 printmode 3: error", draw(h, 3, 5, "Ab!~"), 0LL);
    CHECK_INT("mode 11 printmode 3: pixels", pixels(h), 0LL);
    CHECK_INT("mode 11 printmode 3: x", (int64_t)img[-h].x, 3LL);
    CHECK_INT("mode 11 printmode 3: y", (int64_t)img[-h].y, 5LL);
    sub__freeimage(h, 1);
    // Each built-in font on an image of 32 bits, and the characters above 127.
    h = image(32, 0xFFFFFFFFu, 0xFF000000u); sub__font(8, h, 1);
    CHECK_INT("font 8: error", take_error(), 0LL);
    CHECK_INT("font 8: draw", draw(h, 0, 0, "\x01\xB0\xDB\xFE Qq"), 0LL);
    CHECK_INT("font 8: pixels", pixels(h), 253486320LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0xFF000000u); sub__font(14, h, 1);
    CHECK_INT("font 14: error", take_error(), 0LL);
    CHECK_INT("font 14: draw", draw(h, 0, 0, "\x01\xB0\xDB\xFE Qq"), 0LL);
    CHECK_INT("font 14: pixels", pixels(h), 759581250LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0xFF000000u); sub__font(16, h, 1);
    CHECK_INT("font 16: error", take_error(), 0LL);
    CHECK_INT("font 16: draw", draw(h, 0, 0, "\x01\xB0\xDB\xFE Qq"), 0LL);
    CHECK_INT("font 16: pixels", pixels(h), 957916170LL);
    sub__freeimage(h, 1);
    // Clipped at the edges.
    h = image(13, 15, 0);
    CHECK_INT("at 60 5: error", draw(h, 60, 5, "WWW"), 0LL);
    CHECK_INT("at 60 5: pixels", pixels(h), 158805LL);
    sub__freeimage(h, 1);
    h = image(13, 15, 0);
    CHECK_INT("at -5 3: error", draw(h, -5, 3, "WWW"), 0LL);
    CHECK_INT("at -5 3: pixels", pixels(h), 497295LL);
    sub__freeimage(h, 1);
    h = image(13, 15, 0);
    CHECK_INT("at 3 -10: error", draw(h, 3, -10, "WWW"), 0LL);
    CHECK_INT("at 3 -10: pixels", pixels(h), 0LL);
    sub__freeimage(h, 1);
    h = image(13, 15, 0);
    CHECK_INT("at 3 28: error", draw(h, 3, 28, "WWW"), 0LL);
    CHECK_INT("at 3 28: pixels", pixels(h), 1460115LL);
    sub__freeimage(h, 1);
    h = image(13, 15, 0);
    CHECK_INT("at -100 -100: error", draw(h, -100, -100, "WWW"), 0LL);
    CHECK_INT("at -100 -100: pixels", pixels(h), 0LL);
    sub__freeimage(h, 1);
    h = image(13, 15, 0);
    CHECK_INT("at 70 40: error", draw(h, 70, 40, "WWW"), 0LL);
    CHECK_INT("at 70 40: pixels", pixels(h), 0LL);
    sub__freeimage(h, 1);
    // In a view, and in a view with a window.
    int32_t old = func__dest(); h = image(13, 15, 2); sub__dest(h); qbg_sub_view(10, 4, 50, 28, NULL, NULL, 1); sub__dest(old);
    CHECK_INT("view: error", draw(h, 3, 5, "Ab"), 0LL);
    CHECK_INT("view: pixels", pixels(h), 261625LL);
    sub__dest(h); qbg_sub_window(0, 0, 100, 100, 1); sub__dest(old);
    CHECK_INT("window: error", draw(h, 30, 70, "Ab"), 0LL);
    CHECK_INT("window: pixels", pixels(h), 261625LL);
    CHECK_INT("window: x", (int64_t)img[-h].x, 30LL);
    sub__freeimage(h, 1);
    // The destination is put back after drawing.
    h = image(13, 15, 0); old = func__dest(); draw(h, 0, 0, "A");
    CHECK_INT("the destination is put back", func__dest() == old, 1LL);
    CHECK_INT("an empty text draws nothing", draw(h, 0, 0, ""), 0LL);
    CHECK_INT("the empty text's pixels", pixels(h), 89790LL);
    sub__freeimage(h, 1);
    // A text image: the text is printed at the row and column given, and the cursor put back.
    h = func__newimage(20, 5, 0, 1); old = func__dest(); sub__dest(h); qbg_sub_locate(2, 4, 0, 0, 0, 3); sub__dest(old);
    CHECK_INT("text image: error", draw(h, 6, 3, "Hi"), 0LL);
    CHECK_INT("text image: characters", pixels(h), 401129LL);
    CHECK_INT("text image: cursor column", img[-h].cursor_x, 4LL);
    CHECK_INT("text image: cursor row", img[-h].cursor_y, 2LL);
    sub__freeimage(h, 1);
    // Handles that are not images, and a call made while an error is pending.
    CHECK_INT("a handle not there", draw(-12345, 0, 0, "A"), 258LL);
    h = image(13, 15, 0); sub__freeimage(h, 1);
    CHECK_INT("a freed image", draw(h, 0, 0, "A"), 258LL);
    CHECK_INT("a page not there", draw(7, 0, 0, "A"), 5LL);
    h = image(13, 15, 0); error(5);
    CHECK_INT("pending: error", draw(h, 0, 0, "A"), 5LL);
    CHECK_INT("pending: pixels", pixels(h), 0LL);
    sub__freeimage(h, 1);
}

void check_printwidth() {
    int32_t h;
    h = image(13, 1, 0);
    CHECK_INT("mode 13: width", func__printwidth(string_of("Hello"), h, 1), 40LL);
    CHECK_INT("mode 13: empty", func__printwidth(string_of(""), h, 1), 0LL);
    sub__freeimage(h, 1);
    h = image(12, 1, 0);
    CHECK_INT("mode 12: width", func__printwidth(string_of("Hello"), h, 1), 40LL);
    CHECK_INT("mode 12: empty", func__printwidth(string_of(""), h, 1), 0LL);
    sub__freeimage(h, 1);
    h = image(9, 1, 0);
    CHECK_INT("mode 9: width", func__printwidth(string_of("Hello"), h, 1), 40LL);
    CHECK_INT("mode 9: empty", func__printwidth(string_of(""), h, 1), 0LL);
    sub__freeimage(h, 1);
    h = image(32, 1, 0);
    CHECK_INT("mode 32: width", func__printwidth(string_of("Hello"), h, 1), 40LL);
    CHECK_INT("mode 32: empty", func__printwidth(string_of(""), h, 1), 0LL);
    sub__freeimage(h, 1);
    h = func__newimage(20, 5, 0, 1);
    CHECK_INT("text image: width", func__printwidth(string_of("Hello"), h, 1), 5LL);
    sub__freeimage(h, 1);
    h = image(13, 1, 0); int32_t old = func__dest(); sub__dest(h);
    CHECK_INT("the destination", func__printwidth(string_of("abc"), 0, 0), 24LL);
    sub__dest(old); sub__freeimage(h, 1);
    CHECK_INT("screen page 0", func__printwidth(string_of("abc"), 0, 1), 3LL);
    CHECK_INT("a page not there", func__printwidth(string_of("abc"), 7, 1), 3LL);
    CHECK_INT("its error", take_error(), 0LL);
    CHECK_INT("a handle not there", func__printwidth(string_of("abc"), -12345, 1), 0LL);
    CHECK_INT("its error", take_error(), 258LL);
    h = image(13, 1, 0); sub__freeimage(h, 1);
    CHECK_INT("a freed image", func__printwidth(string_of("abc"), h, 1), 0LL);
    CHECK_INT("its error", take_error(), 258LL);
}

void check_font() {
    int32_t h, t;
    h = image(13, 1, 0); t = func__newimage(40, 10, 0, 1);
    sub__font(8, h, 1);
    CHECK_INT("_FONT 8 on graphics: error", take_error(), 0LL);
    CHECK_INT("_FONT 8 on graphics: font", func__font(h, 1), 8LL);
    CHECK_INT("_FONT 8 on graphics: bottom row", img[-h].bottom_row, 3LL);
    sub__font(8, t, 1);
    CHECK_INT("_FONT 8 on text: error", take_error(), 0LL);
    CHECK_INT("_FONT 8 on text: font", func__font(t, 1), 8LL);
    CHECK_INT("_FONT 8 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(9, h, 1);
    CHECK_INT("_FONT 9 on graphics: error", take_error(), 5LL);
    CHECK_INT("_FONT 9 on graphics: font", func__font(h, 1), 8LL);
    CHECK_INT("_FONT 9 on graphics: bottom row", img[-h].bottom_row, 3LL);
    sub__font(9, t, 1);
    CHECK_INT("_FONT 9 on text: error", take_error(), 0LL);
    CHECK_INT("_FONT 9 on text: font", func__font(t, 1), 9LL);
    CHECK_INT("_FONT 9 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(14, h, 1);
    CHECK_INT("_FONT 14 on graphics: error", take_error(), 0LL);
    CHECK_INT("_FONT 14 on graphics: font", func__font(h, 1), 14LL);
    CHECK_INT("_FONT 14 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(14, t, 1);
    CHECK_INT("_FONT 14 on text: error", take_error(), 0LL);
    CHECK_INT("_FONT 14 on text: font", func__font(t, 1), 14LL);
    CHECK_INT("_FONT 14 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(15, h, 1);
    CHECK_INT("_FONT 15 on graphics: error", take_error(), 5LL);
    CHECK_INT("_FONT 15 on graphics: font", func__font(h, 1), 14LL);
    CHECK_INT("_FONT 15 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(15, t, 1);
    CHECK_INT("_FONT 15 on text: error", take_error(), 0LL);
    CHECK_INT("_FONT 15 on text: font", func__font(t, 1), 15LL);
    CHECK_INT("_FONT 15 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(16, h, 1);
    CHECK_INT("_FONT 16 on graphics: error", take_error(), 0LL);
    CHECK_INT("_FONT 16 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 16 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(16, t, 1);
    CHECK_INT("_FONT 16 on text: error", take_error(), 0LL);
    CHECK_INT("_FONT 16 on text: font", func__font(t, 1), 16LL);
    CHECK_INT("_FONT 16 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(17, h, 1);
    CHECK_INT("_FONT 17 on graphics: error", take_error(), 5LL);
    CHECK_INT("_FONT 17 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 17 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(17, t, 1);
    CHECK_INT("_FONT 17 on text: error", take_error(), 0LL);
    CHECK_INT("_FONT 17 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 17 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(10, h, 1);
    CHECK_INT("_FONT 10 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT 10 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 10 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(10, t, 1);
    CHECK_INT("_FONT 10 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT 10 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 10 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(0, h, 1);
    CHECK_INT("_FONT 0 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT 0 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 0 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(0, t, 1);
    CHECK_INT("_FONT 0 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT 0 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 0 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(18, h, 1);
    CHECK_INT("_FONT 18 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT 18 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 18 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(18, t, 1);
    CHECK_INT("_FONT 18 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT 18 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 18 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(31, h, 1);
    CHECK_INT("_FONT 31 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT 31 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 31 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(31, t, 1);
    CHECK_INT("_FONT 31 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT 31 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 31 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(32, h, 1);
    CHECK_INT("_FONT 32 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT 32 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 32 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(32, t, 1);
    CHECK_INT("_FONT 32 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT 32 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 32 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(48, h, 1);
    CHECK_INT("_FONT 48 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT 48 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 48 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(48, t, 1);
    CHECK_INT("_FONT 48 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT 48 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 48 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(49, h, 1);
    CHECK_INT("_FONT 49 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT 49 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT 49 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(49, t, 1);
    CHECK_INT("_FONT 49 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT 49 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT 49 on text: bottom row", img[-t].bottom_row, 9LL);
    sub__font(-1, h, 1);
    CHECK_INT("_FONT -1 on graphics: error", take_error(), 258LL);
    CHECK_INT("_FONT -1 on graphics: font", func__font(h, 1), 16LL);
    CHECK_INT("_FONT -1 on graphics: bottom row", img[-h].bottom_row, 1LL);
    sub__font(-1, t, 1);
    CHECK_INT("_FONT -1 on text: error", take_error(), 258LL);
    CHECK_INT("_FONT -1 on text: font", func__font(t, 1), 17LL);
    CHECK_INT("_FONT -1 on text: bottom row", img[-t].bottom_row, 9LL);
    img[-h].cursor_x = 5; img[-h].cursor_y = 3; sub__font(16, h, 1);
    CHECK_INT("_FONT puts the cursor home", img[-h].cursor_x * 100 + img[-h].cursor_y, 101LL);
    int32_t small = func__newimage(8, 10, 13, 1); sub__font(16, small, 1);
    CHECK_INT("a small image's bottom row", img[-small].bottom_row, 1LL);
    sub__freeimage(small, 1);
    int32_t old = func__dest(); sub__dest(h); sub__font(8, 0, 0);
    CHECK_INT("_FONT on the destination", img[-h].font, 8LL);
    CHECK_INT("_FONT of the destination", func__font(0, 0), 8LL);
    sub__dest(old);
    sub__font(8, -12345, 1);
    CHECK_INT("_FONT on a handle not there", take_error(), 258LL);
    CHECK_INT("_FONT() of a handle not there", func__font(-12345, 1), 0LL);
    CHECK_INT("its error", take_error(), 258LL);
    int32_t gone = image(13, 1, 0); sub__freeimage(gone, 1); sub__font(8, gone, 1);
    CHECK_INT("_FONT on a freed image", take_error(), 258LL);
    CHECK_INT("_FONT() of a freed image", func__font(gone, 1), 0LL);
    CHECK_INT("its error", take_error(), 258LL);
    CHECK_INT("_FONT() of a page not there", func__font(7, 1), 16LL);
    CHECK_INT("its error", take_error(), 0LL);
    error(5); sub__font(16, h, 1);
    CHECK_INT("pending: _FONT leaves it", img[-h].font, 8LL);
    CHECK_INT("pending: _FONT()", func__font(h, 1), 0LL);
    CHECK_INT("pending: error", take_error(), 5LL);
    CHECK_INT("_FONTWIDTH(8)", func__fontwidth(8, 1), 8LL);
    CHECK_INT("_FONTWIDTH(8) error", take_error(), 0LL);
    CHECK_INT("_FONTHEIGHT(8)", func__fontheight(8, 1), 8LL);
    CHECK_INT("_FONTHEIGHT(8) error", take_error(), 0LL);
    CHECK_INT("_FONTWIDTH(14)", func__fontwidth(14, 1), 8LL);
    CHECK_INT("_FONTWIDTH(14) error", take_error(), 0LL);
    CHECK_INT("_FONTHEIGHT(14)", func__fontheight(14, 1), 14LL);
    CHECK_INT("_FONTHEIGHT(14) error", take_error(), 0LL);
    CHECK_INT("_FONTWIDTH(16)", func__fontwidth(16, 1), 8LL);
    CHECK_INT("_FONTWIDTH(16) error", take_error(), 0LL);
    CHECK_INT("_FONTHEIGHT(16)", func__fontheight(16, 1), 16LL);
    CHECK_INT("_FONTHEIGHT(16) error", take_error(), 0LL);
    CHECK_INT("_FONTWIDTH(9)", func__fontwidth(9, 1), 0LL);
    CHECK_INT("_FONTWIDTH(9) error", take_error(), 258LL);
    CHECK_INT("_FONTHEIGHT(9)", func__fontheight(9, 1), 0LL);
    CHECK_INT("_FONTHEIGHT(9) error", take_error(), 258LL);
    CHECK_INT("_FONTWIDTH(15)", func__fontwidth(15, 1), 0LL);
    CHECK_INT("_FONTWIDTH(15) error", take_error(), 258LL);
    CHECK_INT("_FONTHEIGHT(15)", func__fontheight(15, 1), 0LL);
    CHECK_INT("_FONTHEIGHT(15) error", take_error(), 258LL);
    CHECK_INT("_FONTWIDTH(32)", func__fontwidth(32, 1), 0LL);
    CHECK_INT("_FONTWIDTH(32) error", take_error(), 258LL);
    CHECK_INT("_FONTHEIGHT(32)", func__fontheight(32, 1), 0LL);
    CHECK_INT("_FONTHEIGHT(32) error", take_error(), 258LL);
    CHECK_INT("_FONTWIDTH(0)", func__fontwidth(0, 1), 0LL);
    CHECK_INT("_FONTWIDTH(0) error", take_error(), 258LL);
    CHECK_INT("_FONTHEIGHT(0)", func__fontheight(0, 1), 0LL);
    CHECK_INT("_FONTHEIGHT(0) error", take_error(), 258LL);
    sub__dest(h); sub__font(14, h, 1);
    CHECK_INT("_FONTWIDTH of the destination", func__fontwidth(0, 0), 8LL);
    CHECK_INT("_FONTHEIGHT of the destination", func__fontheight(0, 0), 14LL);
    sub__dest(old); error(5);
    CHECK_INT("pending: _FONTWIDTH", func__fontwidth(8, 1), 0LL);
    CHECK_INT("pending: _FONTHEIGHT", func__fontheight(8, 1), 0LL);
    take_error();
    sub__freefont(8);
    CHECK_INT("_FREEFONT of a built-in font", take_error(), 258LL);
    sub__freefont(40);
    CHECK_INT("_FREEFONT of a font not loaded", take_error(), 258LL);
    error(5); sub__freefont(8);
    CHECK_INT("pending: _FREEFONT", take_error(), 5LL);
    sub__freeimage(h, 1); sub__freeimage(t, 1);
}

void check_printmode() {
    int32_t h = image(13, 1, 0), t = func__newimage(40, 10, 0, 1);
    sub__printmode(1, h, 1);
    CHECK_INT("_PRINTMODE 1 on graphics: error", take_error(), 0LL);
    CHECK_INT("_PRINTMODE 1 on graphics", func__printmode(h, 1), 3LL);
    sub__printmode(1, t, 1);
    CHECK_INT("_PRINTMODE 1 on text: error", take_error(), 0LL);
    CHECK_INT("_PRINTMODE 1 on text", func__printmode(t, 1), 3LL);
    sub__printmode(2, h, 1);
    CHECK_INT("_PRINTMODE 2 on graphics: error", take_error(), 0LL);
    CHECK_INT("_PRINTMODE 2 on graphics", func__printmode(h, 1), 1LL);
    sub__printmode(2, t, 1);
    CHECK_INT("_PRINTMODE 2 on text: error", take_error(), 5LL);
    CHECK_INT("_PRINTMODE 2 on text", func__printmode(t, 1), 3LL);
    sub__printmode(3, h, 1);
    CHECK_INT("_PRINTMODE 3 on graphics: error", take_error(), 0LL);
    CHECK_INT("_PRINTMODE 3 on graphics", func__printmode(h, 1), 2LL);
    sub__printmode(3, t, 1);
    CHECK_INT("_PRINTMODE 3 on text: error", take_error(), 5LL);
    CHECK_INT("_PRINTMODE 3 on text", func__printmode(t, 1), 3LL);
    sub__printmode(0, h, 1);
    CHECK_INT("_PRINTMODE 0 on graphics: error", take_error(), 0LL);
    CHECK_INT("_PRINTMODE 0 on graphics", func__printmode(h, 1), 2LL);
    sub__printmode(0, t, 1);
    CHECK_INT("_PRINTMODE 0 on text: error", take_error(), 5LL);
    CHECK_INT("_PRINTMODE 0 on text", func__printmode(t, 1), 3LL);
    sub__printmode(4, h, 1);
    CHECK_INT("_PRINTMODE 4 on graphics: error", take_error(), 0LL);
    CHECK_INT("_PRINTMODE 4 on graphics", func__printmode(h, 1), 2LL);
    sub__printmode(4, t, 1);
    CHECK_INT("_PRINTMODE 4 on text: error", take_error(), 5LL);
    CHECK_INT("_PRINTMODE 4 on text", func__printmode(t, 1), 3LL);
    int32_t old = func__dest(); sub__dest(h); sub__printmode(2, 0, 0);
    CHECK_INT("_PRINTMODE of the destination", func__printmode(0, 0), 1LL);
    sub__dest(old);
    sub__printmode(1, -12345, 1);
    CHECK_INT("_PRINTMODE on a handle not there", take_error(), 258LL);
    CHECK_INT("_PRINTMODE() of a handle not there", func__printmode(-12345, 1), 0LL);
    CHECK_INT("its error", take_error(), 258LL);
    int32_t gone = image(13, 1, 0); sub__freeimage(gone, 1); sub__printmode(1, gone, 1);
    CHECK_INT("_PRINTMODE on a freed image", take_error(), 258LL);
    CHECK_INT("_PRINTMODE() of a freed image", func__printmode(gone, 1), 0LL);
    CHECK_INT("its error", take_error(), 258LL);
    sub__printmode(1, 7, 1);
    CHECK_INT("_PRINTMODE on a page not there", take_error(), 0LL);
    CHECK_INT("_PRINTMODE() of a page not there", func__printmode(7, 1), 3LL);
    CHECK_INT("its error", take_error(), 0LL);
    error(5); sub__printmode(3, h, 1);
    CHECK_INT("pending: _PRINTMODE leaves it", img[-h].print_mode, 1LL);
    CHECK_INT("pending: _PRINTMODE()", func__printmode(h, 1), 0LL);
    CHECK_INT("pending: error", take_error(), 5LL);
    sub__freeimage(h, 1); sub__freeimage(t, 1);
}

void check_loadfont() {
    CHECK_INT("an empty name", func__loadfont(string_of(""), 16, string_of(""), 0, 0), 0LL);
    CHECK_INT("a size of 0", func__loadfont(string_of("x.ttf"), 0, string_of(""), 0, 0), 0LL);
    CHECK_INT("its error", take_error(), 5LL);
    CHECK_INT("a file not there", func__loadfont(string_of("no such font.ttf"), 16, string_of(""), 0, 0), 0LL);
    CHECK_INT("its error", take_error(), 0LL);
    CHECK_INT("bytes that are no font", func__loadfont(string_of("not a font at all"), 16, string_of("memory"), 0, 1), 0LL);
    error(5);
    CHECK_INT("pending", func__loadfont(string_of(font_file()), 16, string_of(""), 0, 0), 0LL);
    take_error();
    if (!have_font_file()) { printf("fonts: no %s, the loaded-font checks skipped\n", font_file()); return; }
    int32_t old_last = lastfont;
    int32_t f1 = func__loadfont(string_of(font_file()), 16, string_of(""), 0, 0);
    CHECK_INT("loaded", f1 >= 32, 1LL);
    CHECK_INT("its height", func__fontheight(f1, 1), 16LL);
    CHECK_INT("its width", func__fontwidth(f1, 1), 0LL);
    CHECK_INT("its flags", fontflags[f1], 0LL);
    int32_t f2 = func__loadfont(string_of(font_file()), 20, string_of("Monospace, DontBlend"), 0, 3);
    CHECK_INT("monospace and dontblend", fontflags[f2], 24LL);
    CHECK_INT("its width", func__fontwidth(f2, 1), 12LL);
    std::string bytes = font_bytes();
    int32_t f3 = func__loadfont(string_of(bytes), 12, string_of("memory,unicode,automono"), 0, 1);
    CHECK_INT("from memory", f3 >= 32, 1LL);
    CHECK_INT("unicode and automono", fontflags[f3], 112LL);
    CHECK_INT("its height", func__fontheight(f3, 1), 12LL);
    CHECK_INT("a font index not there", func__loadfont(string_of(font_file()), 16, string_of(""), 5, 2), 0LL);
    CHECK_INT("the table grew", lastfont > old_last || f1 > 48, 0LL);
    int32_t h;
    h = image(13, 14, 1); sub__printmode(1, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 13 14 printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 13 14 printmode 1: pixels", pixels(h), 1045960LL);
    sub__freeimage(h, 1);
    h = image(13, 14, 1); sub__printmode(1, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 13 14 printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 13 14 printmode 1: pixels", pixels(h), 1594074LL);
    sub__freeimage(h, 1);
    h = image(13, 14, 1); sub__printmode(2, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 13 14 printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 13 14 printmode 2: pixels", pixels(h), 770000LL);
    sub__freeimage(h, 1);
    h = image(13, 14, 1); sub__printmode(2, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 13 14 printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 13 14 printmode 2: pixels", pixels(h), 1080492LL);
    sub__freeimage(h, 1);
    h = image(13, 14, 1); sub__printmode(3, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 13 14 printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 13 14 printmode 3: pixels", pixels(h), 275960LL);
    sub__freeimage(h, 1);
    h = image(13, 14, 1); sub__printmode(3, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 13 14 printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 13 14 printmode 3: pixels", pixels(h), 513582LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(1, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 12 10 printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 12 10 printmode 1: pixels", pixels(h), 1653840LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(1, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 12 10 printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 12 10 printmode 1: pixels", pixels(h), 2826108LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(2, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 12 10 printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 12 10 printmode 2: pixels", pixels(h), 550000LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(2, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 12 10 printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 12 10 printmode 2: pixels", pixels(h), 771780LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(3, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 12 10 printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 12 10 printmode 3: pixels", pixels(h), 1103840LL);
    sub__freeimage(h, 1);
    h = image(12, 10, 4); sub__printmode(3, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 12 10 printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 12 10 printmode 3: pixels", pixels(h), 2054328LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(1, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0xFFFF8000u printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0xFFFF8000u printmode 1: pixels", pixels(h), 521648189LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(1, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0xFFFF8000u printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0xFFFF8000u printmode 1: pixels", pixels(h), 917836830LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(2, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0xFFFF8000u printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0xFFFF8000u printmode 2: pixels", pixels(h), 126886737LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(2, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0xFFFF8000u printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0xFFFF8000u printmode 2: pixels", pixels(h), 196906134LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(3, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0xFFFF8000u printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0xFFFF8000u printmode 3: pixels", pixels(h), 394726200LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFF8000u, 0xFF102030u); sub__printmode(3, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0xFFFF8000u printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0xFFFF8000u printmode 3: pixels", pixels(h), 720930696LL);
    sub__freeimage(h, 1);
    h = image(32, 0x80FF8000u, 0x40102030u); sub__printmode(1, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0x80FF8000u printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0x80FF8000u printmode 1: pixels", pixels(h), 201047094LL);
    sub__freeimage(h, 1);
    h = image(32, 0x80FF8000u, 0x40102030u); sub__printmode(1, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0x80FF8000u printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0x80FF8000u printmode 1: pixels", pixels(h), 279199374LL);
    sub__freeimage(h, 1);
    h = image(32, 0x80FF8000u, 0x40102030u); sub__printmode(2, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0x80FF8000u printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0x80FF8000u printmode 2: pixels", pixels(h), 63458178LL);
    sub__freeimage(h, 1);
    h = image(32, 0x80FF8000u, 0x40102030u); sub__printmode(2, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0x80FF8000u printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0x80FF8000u printmode 2: pixels", pixels(h), 98453118LL);
    sub__freeimage(h, 1);
    h = image(32, 0x80FF8000u, 0x40102030u); sub__printmode(3, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0x80FF8000u printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0x80FF8000u printmode 3: pixels", pixels(h), 98970220LL);
    sub__freeimage(h, 1);
    h = image(32, 0x80FF8000u, 0x40102030u); sub__printmode(3, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0x80FF8000u printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0x80FF8000u printmode 3: pixels", pixels(h), 180746256LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0x00000000u); sub__printmode(1, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0xFFFFFFFFu printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0xFFFFFFFFu printmode 1: pixels", pixels(h), 202817026LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0x00000000u); sub__printmode(1, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0xFFFFFFFFu printmode 1: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0xFFFFFFFFu printmode 1: pixels", pixels(h), 314730180LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0x00000000u); sub__printmode(2, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0xFFFFFFFFu printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0xFFFFFFFFu printmode 2: pixels", pixels(h), 202817026LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0x00000000u); sub__printmode(2, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0xFFFFFFFFu printmode 2: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0xFFFFFFFFu printmode 2: pixels", pixels(h), 314730180LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0x00000000u); sub__printmode(3, h, 1); sub__font(f1, h, 1);
    CHECK_INT("blended font mode 32 0xFFFFFFFFu printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blended font mode 32 0xFFFFFFFFu printmode 3: pixels", pixels(h), 0LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0x00000000u); sub__printmode(3, h, 1); sub__font(f2, h, 1);
    CHECK_INT("dontblend font mode 32 0xFFFFFFFFu printmode 3: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("dontblend font mode 32 0xFFFFFFFFu printmode 3: pixels", pixels(h), 0LL);
    sub__freeimage(h, 1);
    h = image(32, 0xFFFFFFFFu, 0xFF000000u); img[-h].alpha_disabled = 1; sub__font(f1, h, 1);
    CHECK_INT("blending off: error", draw(h, 2, 3, "Ag%"), 0LL);
    CHECK_INT("blending off: pixels", pixels(h), 505761390LL);
    CHECK_INT("width of the loaded font", func__printwidth(string_of("Hello"), h, 1), 50LL);
    sub__freeimage(h, 1);
    h = image(13, 1, 0); sub__font(f3, h, 1);
    CHECK_INT("width of an automono font", func__printwidth(string_of("Hello"), h, 1), 35LL);
    int32_t t = func__newimage(40, 10, 0, 1); sub__font(f1, t, 1);
    CHECK_INT("a font not monospace on a text image", take_error(), 5LL);
    sub__font(f2, t, 1);
    CHECK_INT("a monospace font on a text image: error", take_error(), 0LL);
    CHECK_INT("a monospace font on a text image", func__font(t, 1) == f2, 1LL);
    sub__freefont(f3);
    CHECK_INT("_FREEFONT of a font in use", take_error(), 5LL);
    sub__freeimage(h, 1); sub__freefont(f3);
    CHECK_INT("_FREEFONT: error", take_error(), 0LL);
    sub__freefont(f3);
    CHECK_INT("_FREEFONT again", take_error(), 258LL);
    CHECK_INT("its slot is taken again", func__loadfont(string_of(font_file()), 10, string_of(""), 0, 0) == f3, 1LL);
    sub__freeimage(t, 1);
    // Twenty more fonts: the table of fonts grows past 48.
    int32_t many[20]; for (int k = 0; k < 20; k++) many[k] = func__loadfont(string_of(font_file()), 8 + k, string_of(""), 0, 0);
    CHECK_INT("all loaded", (int64_t)std::count_if(many, many + 20, [](int32_t v) { return v >= 32; }), 20LL);
    CHECK_INT("the table grew", lastfont > 48, 1LL);
    CHECK_INT("the last one's height", func__fontheight(many[19], 1), 27LL);
    for (int k = 0; k < 20; k++) sub__freefont(many[k]);
    CHECK_INT("freed", take_error(), 0LL);
}

// The characters of _UPRINTWIDTH's text, by its width in the built-in font of 8 pixels. Text with an invalid part, or
// cut off inside a character, has none (DIVERGENCES-QB64PE.md D-107).
inline int64_t characters(const std::string &bytes, int32_t encoding) {
    return func__UPrintWidth(qbs_new_txt_len(bytes.data(), (int32_t)bytes.size()), encoding, 16, 3) / 8;
}

void check_utf_text() {
    CHECK_INT("UTF-8 text: 1 to 4 bytes", characters("a\xC3\xA9\xE2\x82\xAC\xF0\x9F\x98\x80", 8), 4);
    CHECK_INT("UTF-8 text: U+FFFD itself", characters("a\xEF\xBF\xBD", 8), 2);
    CHECK_INT("UTF-8 text: a byte order mark", characters("\xEF\xBB\xBF" "a", 8), 2);
    CHECK_INT("UTF-8 text: cut off", characters("a\xE2\x82", 8), 0);
    CHECK_INT("UTF-8 text: an invalid byte", characters("a\xFF" "b", 8), 0);
    CHECK_INT("UTF-8 text: too long an encoding", characters("\xC0\x80", 8), 0);
    CHECK_INT("UTF-8 text: a surrogate", characters("\xED\xA0\x80", 8), 0);
    CHECK_INT("UTF-8 text: over U+10FFFF", characters("\xF4\x90\x80\x80", 8), 0);
    CHECK_INT("UTF-8 text: empty", characters("", 8), 0);
    CHECK_INT("UTF-16 text", characters(std::string("a\0\xAC\x20", 4), 16), 2);
    CHECK_INT("UTF-16 text: a pair", characters(std::string("\x3D\xD8\x00\xDE", 4), 16), 1);
    CHECK_INT("UTF-16 text: a low byte first mark", characters(std::string("\xFF\xFE" "a\0", 4), 16), 1);
    CHECK_INT("UTF-16 text: a high byte first mark", characters(std::string("\xFE\xFF\0a\xD8\x3D\xDE\0", 8), 16), 2);
    CHECK_INT("UTF-16 text: a mark alone", characters("\xFF\xFE", 16), 0);
    CHECK_INT("UTF-16 text: half a unit", characters(std::string("a\0b", 3), 16), 0);
    CHECK_INT("UTF-16 text: a high surrogate at the end", characters(std::string("a\0\x3D\xD8", 4), 16), 0);
    CHECK_INT("UTF-16 text: a low surrogate first", characters(std::string("\x00\xDE" "a\0", 4), 16), 0);
}

void check_qb64rust() {
    // QB64Rust's own behavior, which qb64pe.exe cannot record; the values are QB64Rust's.
    // _PRINTSTRING STEP draws from the stepped point (DIVERGENCES-QB64PE.md D-096).
    int32_t h = image(13, 15, 0), old = func__dest();
    img[-h].x = 30; img[-h].y = 2;
    CHECK_INT("STEP: error", draw(h, 4, 4, "A", 1), 0);
    CHECK_INT("STEP: x", (int64_t)img[-h].x, 34);
    CHECK_INT("STEP: y", (int64_t)img[-h].y, 6);
    CHECK_INT("STEP: pixels", pixels(h), 265350);
    sub__dest(h); sub__printstring(20, 0, string_of("B"), 0, 1); sub__dest(old);
    CHECK_INT("STEP on the destination: x", (int64_t)img[-h].x, 54);
    CHECK_INT("STEP on the destination: pixels", pixels(h), 579210);
    sub__freeimage(h, 1);
    // A UTF-8 program's text is drawn and measured as characters (D-094).
    qb64rust_strings_utf8 = 1;
    h = image(32, 0xFFFFFFFFu, 0xFF000000u);
    CHECK_INT("UTF-8: error", draw(h, 0, 0, "\xC3\xA9\xE6\x97\xA5\x01A"), 0);
    CHECK_INT("UTF-8: pixels", pixels(h), 288299430);
    CHECK_INT("UTF-8: width", func__printwidth(string_of("\xC3\xA9\xE6\x97\xA5"), h, 1), 16);
    CHECK_INT("UTF-8: empty width", func__printwidth(string_of(""), h, 1), 0);
    int32_t t = func__newimage(20, 5, 0, 1);
    CHECK_INT("UTF-8: width on a text image", func__printwidth(string_of("\xC3\xA9\xE6\x97\xA5"), t, 1), 2);
    sub__freeimage(t, 1);
    if (have_font_file()) {
    int32_t f = func__loadfont(string_of(font_file()), 16, string_of(""), 0, 0);
    sub__font(f, h, 1);
    CHECK_INT("UTF-8, loaded font: error", draw(h, 0, 0, "\xC3\xA9\x01A"), 0);
    CHECK_INT("UTF-8, loaded font: pixels", pixels(h), 263590062);
    CHECK_INT("UTF-8, loaded font: width", func__printwidth(string_of("\xC3\xA9\x01A"), h, 1), 20);
    int32_t g = image(13, 15, 0);
    sub__font(f, g, 1);
    CHECK_INT("UTF-8, loaded font, 8 bits: error", draw(g, 0, 0, "\xC3\xA9\x01A"), 0);
    CHECK_INT("UTF-8, loaded font, 8 bits: pixels", pixels(g), 323775);
    sub__freeimage(g, 1);
    sub__font(16, h, 1);
    sub__freefont(f);
    }
    qb64rust_strings_utf8 = 0;
    sub__freeimage(h, 1);
}

} // namespace fonts_test

int32_t fonts_tests() {
    using namespace fonts_test;
    check_printstring();
    check_printwidth();
    check_font();
    check_printmode();
    check_loadfont();
    check_utf_text();
    check_qb64rust();
    return finish("fonts");
}
