// QB64Rust: the game controller's calls for a program built without DEP_DEVICEINPUT (OpenSpec change
// libqb-flags-out, D5). libqb.cpp calls them in every program, and game_controller.a, which defines the real ones,
// links only with the flag. These do nothing, which is what libqb.cpp's #ifdef DEPENDENCY_DEVICEINPUT did.

#include "game_controller.h"

void QB64_GAMEPAD_INIT() {}

void QB64_GAMEPAD_POLL() {}

void QB64_GAMEPAD_SHUTDOWN() {}
