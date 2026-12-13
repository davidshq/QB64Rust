// Tests of _PRINTIMAGE (sub__printimage): the printer code, libqb/internal/c/libqb/src/printimage.cpp, built
// with DEPENDENCY_PRINTER (printimage.bas), and the stub printimage-stub.cpp, which a program without LPRINT or
// _PRINTIMAGE links (printimage_stub.bas). Only handles that are not images are passed: a valid one would open the default printer.
// Every value was recorded from qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, by the same calls in a
// header built with it.

#include "check.h"

void sub__printimage(int32_t i);
int32_t func__newimage(int32_t x, int32_t y, int32_t bpp, int32_t passed);
void sub__freeimage(int32_t i, int32_t passed);

namespace printimage_test {

using namespace libqb_test;

// The printer code raises error 258 for a handle that is not an image, before it looks for a printer; the stub,
// and the printer code outside Windows, do nothing.
#if defined(DEPENDENCY_PRINTER) && defined(QB64_WINDOWS)
constexpr int32_t BAD_HANDLE_ERROR = 258;
#else
constexpr int32_t BAD_HANDLE_ERROR = 0;
#endif

void check_bad_handles() {
    // An image that was freed: inside the image table, but no longer valid.
    int32_t freed = func__newimage(8, 8, 32, 1);
    sub__freeimage(freed, 1);
    CHECK_INT("free the image", take_error(), 0);
    sub__printimage(freed);
    CHECK_INT("a freed image", take_error(), BAD_HANDLE_ERROR);
    // Handles past the end of the image table.
    sub__printimage(-1000000);
    CHECK_INT("a handle past the table", take_error(), BAD_HANDLE_ERROR);
    sub__printimage(-2147483647);
    CHECK_INT("the lowest handle but one", take_error(), BAD_HANDLE_ERROR);
}

} // namespace printimage_test

int32_t printimage_tests() {
    using namespace printimage_test;
    check_bad_handles();
#ifdef DEPENDENCY_PRINTER
    return finish("printimage");
#else
    return finish("printimage_stub");
#endif
}
