// Tests of _SCREENIMAGE (func__screenimage, libqb/internal/c/libqb/src/screenimage.cpp): the size of the image
// it returns with and without coordinates, the clipping of coordinates outside the desktop, the destination left as
// it was, and freeing the image. Sizes are written relative to the whole desktop's, W by H, so that they do not
// depend on the screen the test runs on; the pixels are not compared. Every value was recorded from qb64pe.exe (the
// parity target, 16f629784e) on 2026-12-12, by the same calls in a header built with it.

#include "check.h"

#include <string>

int32 func__screenimage(int32 x1, int32 y1, int32 x2, int32 y2, int32 passed);
int32_t func__width(int32_t i, int32_t passed);
int32_t func__height(int32_t i, int32_t passed);
int32_t func__pixelsize(int32_t i, int32_t passed);
int32_t func__dest();
void sub__freeimage(int32_t i, int32_t passed);

namespace screenimage_help {

// The whole desktop's size, from the first call without coordinates.
inline int32_t desktop_w = 0;
inline int32_t desktop_h = 0;

// One size relative to the desktop's: "W", "W-10", "W+3", or the number itself when it is less than half of full.
inline std::string relative(int32_t v, int32_t full, const char *name) {
    if (v == full)
        return name;
    int32_t d = v - full;
    if (d > -full / 2)
        return std::string(name) + (d < 0 ? "" : "+") + std::to_string(d);
    return std::to_string(v);
}

// _SCREENIMAGE(x1, y1)-(x2, y2), then _FREEIMAGE: the error, the width by the height, and the pixel size.
inline std::string region(int32_t x1, int32_t y1, int32_t x2, int32_t y2) {
    int32_t i = func__screenimage(x1, y1, x2, y2, 1);
    int32_t e = libqb_test::take_error();
    std::string s = "e" + std::to_string(e) + " " + relative(func__width(i, 1), desktop_w, "W") + "x" +
                    relative(func__height(i, 1), desktop_h, "H") + " " + std::to_string(func__pixelsize(i, 1));
    sub__freeimage(i, 1);
    libqb_test::take_error();
    return s;
}

} // namespace screenimage_help
using namespace screenimage_help;

namespace screenimage_test {

using namespace libqb_test;

#ifdef QB64_WINDOWS
void check_whole_desktop() {
    int32_t dest = func__dest();
    int32_t i = func__screenimage(0, 0, 0, 0, 0);
    CHECK_INT("no coordinates: error", take_error(), 0);
    CHECK_INT("no coordinates: an image handle", i < -1, 1);
    CHECK_INT("no coordinates: the destination kept", func__dest(), dest);
    desktop_w = func__width(i, 1);
    desktop_h = func__height(i, 1);
    CHECK_INT("no coordinates: a width", desktop_w > 0, 1);
    CHECK_INT("no coordinates: a height", desktop_h > 0, 1);
    CHECK_INT("no coordinates: 32-bit", func__pixelsize(i, 1), 4);
    // Freeing it: the handle is then not an image.
    sub__freeimage(i, 1);
    CHECK_INT("free: error", take_error(), 0);
    func__width(i, 1);
    CHECK_INT("freed: _WIDTH's error", take_error(), 258);
    // A second call without coordinates gives the same size; the numbers passed beside them are ignored.
    int32_t j = func__screenimage(5, 6, 7, 8, 0);
    CHECK_TEXT("no coordinates again", relative(func__width(j, 1), desktop_w, "W") + "x" +
                                           relative(func__height(j, 1), desktop_h, "H"), "WxH");
    sub__freeimage(j, 1);
    take_error();
}

// The coordinates are clipped to the desktop, then the image is (x2 - x1 + 1) by (y2 - y1 + 1). Only Windows reads
// them: elsewhere the image is always the desktop's size.
void check_regions() {
    const int32_t w = desktop_w, h = desktop_h;
    CHECK_TEXT("100 by 50", region(10, 20, 109, 69), "e0 100x50 4");
    CHECK_TEXT("one pixel", region(3, 3, 3, 3), "e0 1x1 4");
    CHECK_TEXT("the whole desktop", region(0, 0, w - 1, h - 1), "e0 WxH 4");
    CHECK_TEXT("negative start", region(-5, -7, 9, 9), "e0 10x10 4");
    CHECK_TEXT("end past the desktop", region(w - 10, h - 5, w + 100, h + 100), "e0 10x5 4");
    CHECK_TEXT("both past", region(-5, -5, w + 5, h + 5), "e0 WxH 4");
    CHECK_TEXT("the last row and column", region(w - 1, h - 1, w - 1, h - 1), "e0 1x1 4");
}
#endif

} // namespace screenimage_test

int32_t screenimage_tests() {
    using namespace screenimage_test;
#ifdef QB64_WINDOWS
    check_whole_desktop();
    check_regions();
#else
    // Elsewhere the image is a blank one of the desktop's size, which is 0 by 0 in a program without a window.
    CHECK_INT("without a window: no image", func__screenimage(0, 0, 0, 0, 0), 0);
    CHECK_INT("without a window: error", take_error(), 5);
#endif
    return finish("screenimage");
}
