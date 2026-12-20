// A test of END in a program with a window (libqb/internal/c/libqb.cpp, sub_end): it prints "Press any key to
// continue" on the last row of the page shown and waits for a key, then ends the program. The call does not return, so
// this is a program of its own, and tools/libqb/unit_tests.py judges it by its exit status (EXIT_STATUS there). A
// thread reads the page, presses a key once the line is there, and ends the program with status 1 if it never is.

#include "check.h"

#include "graphics.h"
#include "keyboard.h"

#include <cstdlib>
#include <string>
#include <thread>

extern uint32 display_page_index;
extern void sub_end();

// Row 25 of the page shown, without trailing spaces.
inline std::string libqb_end_last_row() {
    const img_struct *im = &img[display_page_index];
    std::string s;
    for (int x = 0; x < im->width; x++)
        s += (char)im->offset[((im->height - 1) * im->width + x) * 2];
    while (!s.empty() && s.back() == ' ')
        s.pop_back();
    return s;
}

int32_t libqb_end_window_test() {
    qbs_print(qbs_new_txt("above it"), 1);
    keyboard_keydown('a'); // a key pressed before END does not count
    keyboard_keyup('a');
    exit_code = 37;
    std::thread([] {
        for (int tries = 0; tries < 200; tries++) {
            Sleep(100);
            if (libqb_end_last_row() == "Press any key to continue") {
                Sleep(300);
                keyboard_keydown('b');
                keyboard_keyup('b');
                return;
            }
        }
        _exit(1);
    }).detach();
    sub_end();
    return 1;
}
