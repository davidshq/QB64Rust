// _ICON: sub__icon sets the window's icon from an image, or to the program's own icon. Only generated code calls
// it (its declaration is in qbx.cpp), so build.mk links it only into a program built with DEP_ICON. QB64pe's code
// from libqb.cpp, moved unchanged except that its #ifndef DEPENDENCY_CONSOLE_ONLY is gone: a program without a
// window links qb64rust-glut-console.cpp's GLUTEmu_WindowSetIcon, which does nothing (QB64Rust, OpenSpec change
// libqb-flags-out, D4).

#include "libqb-common.h"

#include "error_handle.h"
#include "glut-emu.h"

#include <cstdint>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;

void sub__icon(int32 handle_icon, int32 handle_window_icon, int32 passed) {
    if (is_error_pending()) {
        return;
    }

    if ((passed & 1) && (passed & 2)) {
        GLUTEmu_WindowSetIcon(handle_icon, handle_window_icon);
    } else if (passed & 1) {
        GLUTEmu_WindowSetIcon(handle_icon, 0);
    } else if (passed & 2) {
        GLUTEmu_WindowSetIcon(0, handle_window_icon);
    } else {
        GLUTEmu_WindowSetIcon(0, 0);
    }
} // sub__icon
