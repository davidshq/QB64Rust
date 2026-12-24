// Tests of _MOUSESHOW in a program with a window (mouse_window.bas): sub__mouseshow (libqb/internal/c/libqb/src/
// mouse.cpp). glut_console.h tests the pointer words in a program without one.
//
// Every value is QB64Rust's own (DIVERGENCES-QB64PE.md D-116, QB64pe's fix 3949bdf5b): an unknown style raises error 5
// and leaves the cursor hidden, where QB64pe at 16f629784e shows it first. The shape itself is not compared, since
// Windows shows it only while the pointer is over the window: which diagonal is which was read in the code.

#include "check.h"

#include "glut-emu.h"

#include <chrono>
#include <thread>

void sub__mousehide(int32_t disable);
void sub__mouseshow(qbs *qbsStyle, int32_t passed);
int32_t func__mousehidden();

namespace mouse_window_test {
using namespace libqb_test;

// _MOUSEHIDDEN once it is the value wanted, or after ms milliseconds: the window's thread hides and shows the cursor,
// after the statement has returned.
int32_t hidden_within(int32_t want, int ms) {
    for (int i = 0; i < ms / 10 && func__mousehidden() != want; i++)
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    return func__mousehidden();
}

// _MOUSEHIDE, then _MOUSESHOW with the style, or with none for a null pointer: the error, and _MOUSEHIDDEN after it. A
// cursor that must stay hidden is given 200 ms to show.
std::string shown(const char *style) {
    sub__mousehide(0);
    hidden_within(-1, 3000);
    qbs *s = style ? string_of(style) : nullptr;
    sub__mouseshow(s, s ? 1 : 0);
    int32_t e = take_error();
    if (s)
        qbs_free(s);
    return std::to_string(e) + " " + std::to_string(hidden_within(0, e ? 200 : 3000));
}

} // namespace mouse_window_test

int32_t mouse_window_tests() {
    using namespace mouse_window_test;
    sub__mousehide(0);
    CHECK_INT("_MOUSEHIDDEN after _MOUSEHIDE", hidden_within(-1, 3000), -1);
    CHECK_TEXT("no style", shown(nullptr), "0 0");
    for (const char *style : {"DEFAULT", "arrow", "Link", "TEXT", "CROSSHAIR", "VERTICAL", "HORIZONTAL",
                              "TOPLEFT_BOTTOMRIGHT", "TOPRIGHT_BOTTOMLEFT", "WAIT", "CYCLE"})
        CHECK_TEXT(style, shown(style), "0 0");
    CHECK_TEXT("an unknown style", shown("NO SUCH STYLE"), "5 -1");
    CHECK_TEXT("an empty style", shown(""), "5 -1");
    sub__mouseshow(nullptr, 0);
    return finish("mouse_window");
}
