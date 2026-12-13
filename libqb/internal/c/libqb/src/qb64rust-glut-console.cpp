// QB64Rust: the window functions a program without a window still names (OpenSpec change console-without-window).
//
// A $CONSOLE:ONLY program links this object in place of glut-emu.o, and no GLFW (build.mk, the Makefile). Each
// function answers what glut-emu.cpp answers when no window was made (design D2): no modifier or lock key is set,
// the mouse pointer words do nothing, and _UPTIME counts from the program's start.
//
// glut-emu.cpp's start-up also made two process-wide settings that a console program can observe, and a static
// object here makes them instead (design D3): on Windows the 1 ms timer (timeBeginPeriod, as GLUTEmu() does) and
// the DPI awareness glfwInit() sets, and on Linux the locale glfwInit() sets when it is "C".

#include "libqb-common.h"

#include "glut-emu.h"

#include <chrono>

#ifdef QB64_WINDOWS
#    include <windows.h>
#endif
#ifdef QB64_LINUX
#    include <clocale>
#    include <cstring>
#endif

namespace {

#ifdef QB64_WINDOWS
// The DPI awareness glfwInit() sets (win32_init.c, _glfwInitWin32), in GLFW's order. The first two functions are
// looked up, as GLFW does, so that the program still starts on a Windows that lacks them. _WIN32_WINNT is 0x0600
// here, so the names Windows 8.1 and 10 added are given by value.
void qb64rust_set_dpi_awareness() {
    typedef BOOL(WINAPI * set_context_t)(HANDLE);
    typedef HRESULT(WINAPI * set_awareness_t)(int);
    const auto per_monitor_aware_v2 = reinterpret_cast<HANDLE>(static_cast<intptr_t>(-4)); // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
    const int process_per_monitor_dpi_aware = 2;                                         // PROCESS_PER_MONITOR_DPI_AWARE

    if (HMODULE user32 = GetModuleHandleA("user32.dll")) {
        if (auto set_context = reinterpret_cast<set_context_t>(reinterpret_cast<void *>(GetProcAddress(user32, "SetProcessDpiAwarenessContext")))) {
            set_context(per_monitor_aware_v2);
            return;
        }
    }
    if (HMODULE shcore = LoadLibraryA("shcore.dll")) {
        if (auto set_awareness = reinterpret_cast<set_awareness_t>(reinterpret_cast<void *>(GetProcAddress(shcore, "SetProcessDpiAwareness")))) {
            set_awareness(process_per_monitor_dpi_aware);
            return;
        }
    }
    SetProcessDPIAware();
}
#endif

// Made at static start-up, before main: earlier than glut-emu.cpp's singleton, which libqb.cpp's start-up made
// with its first call of GLUTEmu_KeyboardIsKeyModifierSet. Nothing before that call reads these settings.
struct qb64rust_console_process {
    std::chrono::steady_clock::time_point start = std::chrono::steady_clock::now();

    qb64rust_console_process() {
#ifdef QB64_WINDOWS
        timeBeginPeriod(1);
        qb64rust_set_dpi_awareness();
#endif
#ifdef QB64_LINUX
        if (std::strcmp(std::setlocale(LC_CTYPE, nullptr), "C") == 0)
            std::setlocale(LC_CTYPE, "");
#endif
    }

    ~qb64rust_console_process() {
#ifdef QB64_WINDOWS
        timeEndPeriod(1);
#endif
    }

    qb64rust_console_process(const qb64rust_console_process &) = delete;
    qb64rust_console_process &operator=(const qb64rust_console_process &) = delete;
};

const qb64rust_console_process console_process;

} // namespace

// Only the window's close button calls it.
void GLUTEmu_WindowSetShouldClose(bool) {}

// _ICON (icon.cpp) calls it. No window has an icon to set, so nothing is done, as QB64pe's console build did.
void GLUTEmu_WindowSetIcon(int32_t, int32_t) {}

// No window, so never focused.
bool GLUTEmu_WindowIsFocused() {
    return false;
}

// Only the window's keyboard callbacks set a modifier, so none is set: _CAPSLOCK, _NUMLOCK and _SCROLLLOCK are 0,
// and so are the BIOS bytes at &H417 and &H497.
bool GLUTEmu_KeyboardIsKeyModifierSet(GLUTEmu_KeyboardKeyModifier) {
    return false;
}

// Nothing is toggled. keyboard.cpp's OPTIONAL_GLUT returns before it calls this in a console program.
bool GLUTEmu_KeyboardToggleLockKeyState(GLUTEmu_KeyboardKeyModifier) {
    return false;
}

// Only the window's keyboard callbacks call it.
const char *GLUTEmu_KeyboardGetKeyName(GLUTEmu_KeyboardKey, int) {
    return nullptr;
}

// The mouse pointer words: mouse.cpp's OPTIONAL_GLUT returns before it calls these in a console program.
void GLUTEmu_MouseSetCursorMode(GLUTEnum_MouseCursorMode) {}

GLUTEnum_MouseCursorMode GLUTEmu_MouseGetCursorMode() {
    return GLUTEnum_MouseCursorMode::Normal;
}

bool GLUTEmu_MouseSetStandardCursor(GLUTEmu_MouseStandardCursor) {
    return false;
}

bool GLUTEmu_MouseSetCustomCursor(int32_t, int, int) {
    return false;
}

void GLUTEmu_MouseMove(double, double) {}

// _UPTIME: glfwGetTime counted from glfwInit() at start-up; this counts from static start-up, a little earlier.
double GLUTEmu_TimeGet() {
    return std::chrono::duration<double>(std::chrono::steady_clock::now() - console_process.start).count();
}
