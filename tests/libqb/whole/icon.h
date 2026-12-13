// Tests of _ICON (sub__icon, libqb/internal/c/libqb/src/icon.cpp) in a program without a window (icon.bas) and with one
// (icon_window.bas): handles that are not images, a freed image, a text image, a 32-bit image, and a call made
// while an error is pending. Without a window the statement does nothing. With one, 0 and -1 give the program's
// own icon back; any other negative handle is read as an image, so one that is not (freed, or never made) is error
// 258, and a text image is error 5. Every value was recorded from qb64pe.exe (the parity target, 16f629784e) on
// 2026-12-12, by the same calls in a header built with it, except the 7 errors 258 and 5 in a window, which are
// QB64Rust's own. Our _ICON waits for the window's thread to set the icon, so the error that thread raises comes
// at the call; qb64pe.exe queues the change and returns, and the call gives 0 (DIVERGENCES-QB64PE.md D-082).

#include "check.h"

void sub__icon(int32 handle_icon, int32 handle_window_icon, int32 passed);
int32_t func__newimage(int32_t x, int32_t y, int32_t bpp, int32_t passed);
void sub__freeimage(int32_t i, int32_t passed);

namespace icon_test {

using namespace libqb_test;

// The errors a handle that is not an image and a text image raise: only a program with a window looks at the
// image (QB64Rust's own values, D-082).
#ifdef DEPENDENCY_CONSOLE_ONLY
constexpr int32_t NOT_AN_IMAGE_ERROR = 0;
constexpr int32_t TEXT_IMAGE_ERROR = 0;
#else
constexpr int32_t NOT_AN_IMAGE_ERROR = 258;
constexpr int32_t TEXT_IMAGE_ERROR = 5;
#endif

void check_handles() {
    int32_t text = func__newimage(10, 10, 0, 1);
    int32_t color = func__newimage(32, 32, 32, 1);
    int32_t freed = func__newimage(16, 16, 32, 1);
    sub__freeimage(freed, 1);
    CHECK_INT("make the images", take_error(), 0);

    sub__icon(0, 0, 0);
    CHECK_INT("_ICON alone", take_error(), 0);
    sub__icon(-1, 0, 1);
    CHECK_INT("-1: the program's icon", take_error(), 0);
    sub__icon(0, -1, 3);
    CHECK_INT("0 and -1: the program's icon", take_error(), 0);
    sub__icon(-12345, 0, 1);
    CHECK_INT("a handle that is not an image", take_error(), NOT_AN_IMAGE_ERROR);
    sub__icon(-12345, -54321, 3);
    CHECK_INT("two handles that are not images", take_error(), NOT_AN_IMAGE_ERROR);
    sub__icon(0, -12345, 2);
    CHECK_INT("the window's handle alone, not an image", take_error(), NOT_AN_IMAGE_ERROR);
    sub__icon(freed, 0, 1);
    CHECK_INT("a freed image", take_error(), NOT_AN_IMAGE_ERROR);
    sub__icon(text, 0, 1);
    CHECK_INT("a text image", take_error(), TEXT_IMAGE_ERROR);
    sub__icon(0, text, 2);
    CHECK_INT("a text image for the window", take_error(), TEXT_IMAGE_ERROR);
    sub__icon(color, text, 3);
    CHECK_INT("a 32-bit image and a text image", take_error(), TEXT_IMAGE_ERROR);
    sub__icon(color, 0, 1);
    CHECK_INT("a 32-bit image", take_error(), 0);
    sub__icon(color, color, 3);
    CHECK_INT("a 32-bit image twice", take_error(), 0);

    // A call made while an error is pending does nothing, and the error stays.
    error(6);
    sub__icon(text, 0, 1);
    CHECK_INT("pending error", take_error(), 6);

    // Back to the program's own icon.
    sub__icon(0, 0, 0);
    take_error();
    sub__freeimage(text, 1);
    sub__freeimage(color, 1);
    take_error();
}

} // namespace icon_test

int32_t icon_tests() {
    using namespace icon_test;
    check_handles();
#ifdef DEPENDENCY_CONSOLE_ONLY
    return finish("icon");
#else
    return finish("icon_window");
#endif
}
