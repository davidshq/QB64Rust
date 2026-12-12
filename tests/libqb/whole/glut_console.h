// Tests of the window functions a program without a window links in place of glut-emu.cpp
// (libqb/internal/c/libqb/src/qb64rust-glut-console.cpp, OpenSpec change console-without-window). QB64Rust's own:
// each stand-in answers what glut-emu.cpp answers when no window was made, which verification\v92_* records from
// qb64pe.exe through the BASIC words that reach them. On Windows the process runs with per-monitor DPI awareness,
// version 2, as a QB64pe console program does (v92_a6).

#include "check.h"

#include "glut-emu.h"

#include <chrono>
#include <thread>
#ifdef QB64_WINDOWS
#    include <windows.h>
#endif

void sub__mousehide(int32_t disable);
void sub__mouseshow(qbs *qbsStyle, int32_t passed);
int32_t func__mousehidden();
int32_t func__mousedisabled();

namespace glut_console_help {

#ifdef QB64_WINDOWS
// The thread's DPI awareness (2 is per-monitor), and whether its context is per-monitor version 2, by the
// functions of Windows 10 1607 and later, looked up; -1 where Windows lacks them.
inline int32_t dpi_awareness(bool *v2) {
    typedef HANDLE(WINAPI * get_context_t)();
    typedef int(WINAPI * awareness_t)(HANDLE);
    typedef BOOL(WINAPI * equal_t)(HANDLE, HANDLE);
    HMODULE user32 = GetModuleHandleA("user32.dll");
    auto get_context = reinterpret_cast<get_context_t>(reinterpret_cast<void *>(GetProcAddress(user32, "GetThreadDpiAwarenessContext")));
    auto awareness = reinterpret_cast<awareness_t>(reinterpret_cast<void *>(GetProcAddress(user32, "GetAwarenessFromDpiAwarenessContext")));
    auto equal = reinterpret_cast<equal_t>(reinterpret_cast<void *>(GetProcAddress(user32, "AreDpiAwarenessContextsEqual")));
    if (!get_context || !awareness || !equal)
        return -1;
    HANDLE context = get_context();
    *v2 = equal(context, reinterpret_cast<HANDLE>(static_cast<intptr_t>(-4))) != 0;
    return awareness(context);
}
#endif

} // namespace glut_console_help

inline int32_t glut_console_tests() {
    // No window, so never focused, and its close does nothing.
    CHECK_INT("WindowIsFocused", GLUTEmu_WindowIsFocused(), 0);
    GLUTEmu_WindowSetShouldClose(true);

    // No modifier or lock key is set, and toggling one changes nothing.
    const GLUTEmu_KeyboardKeyModifier modifiers[] = {Shift, Control, Alt, Super, CapsLock, NumLock, ScrollLock};
    for (auto m : modifiers)
        CHECK_INT("KeyboardIsKeyModifierSet", GLUTEmu_KeyboardIsKeyModifierSet(m), 0);
    CHECK_INT("KeyboardToggleLockKeyState", GLUTEmu_KeyboardToggleLockKeyState(CapsLock), 0);
    CHECK_INT("caps lock after the toggle", GLUTEmu_KeyboardIsKeyModifierSet(CapsLock), 0);
    CHECK_INT("KeyboardGetKeyName is null", GLUTEmu_KeyboardGetKeyName(GLUTEmu_KeyboardKey::A, 0) == nullptr, 1);

    // The pointer is not changed.
    CHECK_INT("MouseGetCursorMode", (int)GLUTEmu_MouseGetCursorMode(), (int)GLUTEnum_MouseCursorMode::Normal);
    GLUTEmu_MouseSetCursorMode(GLUTEnum_MouseCursorMode::Hidden);
    CHECK_INT("cursor mode after setting it", (int)GLUTEmu_MouseGetCursorMode(), (int)GLUTEnum_MouseCursorMode::Normal);
    CHECK_INT("MouseSetStandardCursor", GLUTEmu_MouseSetStandardCursor(GLUTEmu_MouseStandardCursor::Crosshair), 0);
    CHECK_INT("MouseSetCustomCursor", GLUTEmu_MouseSetCustomCursor(0, 0, 0), 0);
    GLUTEmu_MouseMove(1, 1);

    // The BASIC words, through mouse.cpp: nothing is hidden or disabled, and no error is raised.
    sub__mousehide(1);
    CHECK_INT("_MOUSEHIDE: _MOUSEHIDDEN", func__mousehidden(), 0);
    sub__mousehide(2);
    CHECK_INT("_MOUSEHIDE _DISABLE: _MOUSEDISABLED", func__mousedisabled(), 0);
    qbs *style = libqb_test::string_of("CROSSHAIR");
    sub__mouseshow(style, 1);
    CHECK_INT("_MOUSESHOW \"CROSSHAIR\": error", libqb_test::take_error(), 0);
    qbs_free(style);

    // _UPTIME counts from the program's start, and grows with the time waited.
    double t = GLUTEmu_TimeGet();
    CHECK_INT("TimeGet at start is 0 to 60", t >= 0 && t < 60, 1);
    std::this_thread::sleep_for(std::chrono::milliseconds(100));
    double d = GLUTEmu_TimeGet() - t;
    CHECK_INT("TimeGet grows by 0.08 to 2 over 100 ms", d >= 0.08 && d <= 2, 1);

#ifdef QB64_WINDOWS
    // The 1 ms timer is not checked here: a check of time fails under load, and v92_a5 pins it.
    bool v2 = false;
    int32_t awareness = glut_console_help::dpi_awareness(&v2);
    if (awareness == -1) {
        printf("glut_console: skipped the DPI awareness: this Windows lacks GetThreadDpiAwarenessContext\n");
    } else {
        CHECK_INT("DPI awareness", awareness, 2);
        CHECK_INT("DPI awareness context is per-monitor version 2", v2, 1);
    }
#endif

    return libqb_test::finish("glut_console");
}
