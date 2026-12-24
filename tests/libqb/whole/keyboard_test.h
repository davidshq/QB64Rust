// Tests of the keyboard (libqb/internal/c/libqb/src/keyboard.cpp): keyboard_keydown and keyboard_keyup with each kind
// of key and modifier, and what INKEY$, _KEYHIT, _KEYDOWN, ON KEY, KEY's texts and CTRL+BREAK then give. Every value
// was recorded from libqb itself on 2026-12-19, before its static variables became locals, and read against the code.

#include "check.h"

#include "key-events.h"
#include "keyboard.h"
#include "main-thread.h"

#include <string>
#include <vector>

extern int32 exit_blocked, exit_value;
extern int32 fullscreen_allowedmode, fullscreen_allowedsmooth, fullscreen_smooth;

namespace keyboard_test {
using namespace libqb_test;

const uint32_t SHIFT = VK + QBVK_LSHIFT, CTRL = VK + QBVK_LCTRL, ALT = VK + QBVK_LALT;

void clear() {
    sub__keyclear(0, 0);
    take_error();
}

// What INKEY$ gives until it has no more: each key's bytes as numbers, a space between keys.
std::string inkeys() {
    std::string s;
    for (int n = 0; n < 40; n++) {
        qbs *k = qbs_inkey();
        if (!k->len)
            break;
        for (int i = 0; i < k->len; i++)
            s += (i ? "," : s.empty() ? "" : " ") + std::to_string(k->chr[i]);
    }
    return s;
}

// What _KEYHIT gives until it has no more.
std::string keyhits() {
    std::string s;
    for (int n = 0; n < 40; n++) {
        int32_t k = func__keyhit();
        if (!k)
            break;
        s += (s.empty() ? "" : " ") + std::to_string(k);
    }
    return s;
}

// Presses the modifiers, then the key, and lets all go: INKEY$, then _KEYHIT.
std::string pressed(uint32_t key, const std::vector<uint32_t> &held = {}) {
    clear();
    for (uint32_t m : held)
        keyboard_keydown(m);
    keyboard_keydown(key);
    keyboard_keyup(key);
    for (uint32_t m : held)
        keyboard_keyup(m);
    std::string s = inkeys();
    return s + " | " + keyhits();
}

void plain_keys() {
    CHECK_TEXT("a", pressed('a'), "97 | 97 -97");
    CHECK_TEXT("A with Shift", pressed('A', {SHIFT}), "65 | 100304 65 -65 -100304");
    CHECK_TEXT("a with Ctrl", pressed('a', {CTRL}), "1 | 100306 97 -97 -100306");
    CHECK_TEXT("a with Alt", pressed('a', {ALT}), "0,30 | 100308 97 -97 -100308");
    CHECK_TEXT("a with Ctrl and Alt", pressed('a', {CTRL, ALT}), "0,30 | 100306 100308 97 -97 -100306 -100308");
    CHECK_TEXT("1 with Ctrl", pressed('1', {CTRL}), " | 100306 49 -49 -100306");
    CHECK_TEXT("1 with Alt", pressed('1', {ALT}), "0,120 | 100308 49 -49 -100308");
    CHECK_TEXT("Enter", pressed(13), "13 | 13 -13");
    CHECK_TEXT("Enter with Ctrl", pressed(13, {CTRL}), "10 | 100306 13 -13 -100306");
    CHECK_TEXT("Tab with Shift", pressed(9, {SHIFT}), "0,15 | 100304 9 -9 -100304");
    CHECK_TEXT("Esc", pressed(27), "27 | 27 -27");
    CHECK_TEXT("character 200", pressed(200), "200 | 200 -200");
    CHECK_TEXT("character 0", pressed(0), "0 | 200013 -200013");
}

void other_keys() {
    CHECK_TEXT("F1", pressed(QBKC_F1), "0,59 | 15104 -15104");
    CHECK_TEXT("F1 with Shift", pressed(QBKC_F1, {SHIFT}), "0,84 | 100304 15104 -15104 -100304");
    CHECK_TEXT("F1 with Ctrl", pressed(QBKC_F1, {CTRL}), "0,94 | 100306 15104 -15104 -100306");
    CHECK_TEXT("F1 with Alt", pressed(QBKC_F1, {ALT}), "0,104 | 100308 15104 -15104 -100308");
    CHECK_TEXT("F12", pressed(QBKC_F12), "0,134 | 34304 -34304");
    CHECK_TEXT("Up", pressed(QBKC_UP), "0,72 | 18432 -18432");
    CHECK_TEXT("Left with Ctrl", pressed(QBKC_LEFT, {CTRL}), "0,115 | 100306 19200 -19200 -100306");
    CHECK_TEXT("Delete with Alt", pressed(QBKC_DELETE, {ALT}), "0,163 | 100308 21248 -21248 -100308");
    CHECK_TEXT("7 on the number pad", pressed(VK + QBVK_KP7), "55 | 55 -55");
    CHECK_TEXT("7 on the number pad, Shift", pressed(VK + QBVK_KP7, {SHIFT}), "0,71 | 100304 55 -55 -100304");
    CHECK_TEXT("7 on the number pad, Ctrl", pressed(VK + QBVK_KP7, {CTRL}), "0,119 | 100306 55 -55 -100306");
    CHECK_TEXT("the number pad's period", pressed(VK + QBVK_KP_PERIOD), "46 | 46 -46");
    CHECK_TEXT("/ on the number pad", pressed(VK + QBVK_KP_DIVIDE), "47 | 47 -47");
    CHECK_TEXT("Enter on the number pad", pressed(VK + QBVK_KP_ENTER), "13 | 13 -13");
    CHECK_TEXT("the number pad's 7, no Num Lock", pressed(QBK + 7), "0,71 | 18176 -18176");
    CHECK_TEXT("the number pad's 7, no Num Lock, Shift", pressed(QBK + 7, {SHIFT}), "55 | 100304 18176 -18176 -100304");
    CHECK_TEXT("the number pad's 0, no Num Lock", pressed(QBK + 0), "0,82 | 20992 -20992");
    CHECK_TEXT("the left Shift key", pressed(SHIFT), " | 100304 -100304");
    CHECK_TEXT("Caps Lock", pressed(VK + QBVK_CAPSLOCK), " | 100301 -100301");
}

void held_keys() {
    clear();
    keyboard_keydown('q');
    CHECK_INT("_KEYDOWN while held", func__keydown('q'), -1);
    keyboard_keydown('q');
    CHECK_TEXT("a key that repeats", inkeys() + " | " + keyhits(), "113 113 | 113 113");
    keyboard_keyup('q');
    CHECK_INT("_KEYDOWN after it", func__keydown('q'), 0);
    // INSERT and SCROLL LOCK change a mode at each press, not at each repeat.
    int before = func__keydown(QBK + QBK_INSERT_MODE);
    keyboard_keydown(QBKC_INSERT);
    int first = func__keydown(QBK + QBK_INSERT_MODE);
    keyboard_keydown(QBKC_INSERT);
    CHECK_INT("Insert changes the mode", first != before, 1);
    CHECK_INT("its repeat does not", func__keydown(QBK + QBK_INSERT_MODE), first);
    keyboard_keyup(QBKC_INSERT);
    keyboard_keydown(QBKC_INSERT);
    keyboard_keyup(QBKC_INSERT);
    CHECK_INT("a second press changes it back", func__keydown(QBK + QBK_INSERT_MODE), before);
    before = func__keydown(QBK + QBK_SCROLL_LOCK_MODE);
    keyboard_keydown(VK + QBVK_SCROLLLOCK);
    first = func__keydown(QBK + QBK_SCROLL_LOCK_MODE);
    keyboard_keydown(VK + QBVK_SCROLLLOCK);
    CHECK_INT("Scroll Lock changes the mode", first != before, 1);
    CHECK_INT("its repeat does not", func__keydown(QBK + QBK_SCROLL_LOCK_MODE), first);
    keyboard_keyup(VK + QBVK_SCROLLLOCK);
    keyboard_keydown(VK + QBVK_SCROLLLOCK);
    keyboard_keyup(VK + QBVK_SCROLLLOCK);
    CHECK_INT("a second press changes it back", func__keydown(QBK + QBK_SCROLL_LOCK_MODE), before);
    clear();
}

// A press of the key: how often KEY n's event is due, and what INKEY$ gets.
std::string trapped(int n, uint32_t key, const std::vector<uint32_t> &held = {}) {
    onkey[n].state = 0;
    std::string s = pressed(key, held);
    return std::to_string(onkey[n].state) + " due, " + s;
}

void on_key() {
    onkey_setup(1, 99, 0);
    sub_key(1, 1);
    CHECK_TEXT("KEY(1) ON: F1", trapped(1, QBKC_F1), "1 due,  | ");
    CHECK_TEXT("KEY(1) ON: F2", trapped(1, QBKC_F2), "0 due, 0,60 | 15360 -15360");
    sub_key(1, 3);
    CHECK_TEXT("KEY(1) STOP: F1", trapped(1, QBKC_F1), "1 due,  | ");
    sub_key(1, 2);
    CHECK_TEXT("KEY(1) OFF: F1", trapped(1, QBKC_F1), "0 due, 0,59 | 15104 -15104");
    // KEY 15, CHR$(4) + CHR$(30): Ctrl and the scan code of A; KEY 16 with Shift and F3; KEY 17 an extended key.
    const std::string ctrl_a = {4, 30}, shift_f3 = {3, 61}, extended_up = {(char)128, 72}, plain_up = {0, 72};
    key_assign(15, qbs_new_txt_len(ctrl_a.data(), 2));
    onkey_setup(15, 98, 0);
    sub_key(15, 1);
    CHECK_TEXT("KEY(15) ON: Ctrl+A", trapped(15, 'a', {CTRL}), "1 due,  | 100306 -100306");
    CHECK_TEXT("KEY(15) ON: a", trapped(15, 'a'), "0 due, 97 | 97 -97");
    CHECK_TEXT("KEY(15) ON: Ctrl+Shift+A", trapped(15, 'a', {CTRL, SHIFT}), "0 due, 1 | 100306 100304 97 -97 -100306 -100304");
    CHECK_TEXT("KEY(15) ON: Ctrl+Alt+A", trapped(15, 'a', {CTRL, ALT}), "0 due, 0,30 | 100306 100308 97 -97 -100306 -100308");
    sub_key(15, 3);
    CHECK_TEXT("KEY(15) STOP: Ctrl+A", trapped(15, 'a', {CTRL}), "1 due,  | 100306 -100306");
    sub_key(15, 2);
    key_assign(16, qbs_new_txt_len(shift_f3.data(), 2));
    onkey_setup(16, 97, 0);
    sub_key(16, 1);
    CHECK_TEXT("KEY(16) ON: Shift+F3", trapped(16, QBKC_F3, {SHIFT}), "1 due,  | 100304 -100304");
    CHECK_TEXT("KEY(16) ON: F3", trapped(16, QBKC_F3), "0 due, 0,61 | 15616 -15616");
    sub_key(16, 2);
    key_assign(17, qbs_new_txt_len(extended_up.data(), 2));
    onkey_setup(17, 96, 0);
    sub_key(17, 1);
    CHECK_TEXT("KEY(17) ON: Up", trapped(17, QBKC_UP), "1 due,  | ");
    CHECK_TEXT("KEY(17) ON: the number pad's Up", trapped(17, QBK + 8), "0 due, 0,72 | 18432 -18432");
    key_assign(17, qbs_new_txt_len(plain_up.data(), 2));
    CHECK_TEXT("KEY(17) without the flag: Up", trapped(17, QBKC_UP), "0 due, 0,72 | 18432 -18432");
    CHECK_TEXT("KEY(17) without the flag: the number pad's Up", trapped(17, QBK + 8), "0 due, 0,72 | 18432 -18432");
    sub_key(17, 2);
    onkey_reset_runtime_state();
}

void key_text() {
    key_assign(2, qbs_new_txt("Run"));
    CHECK_TEXT("KEY 2, Run: F2", pressed(QBKC_F2), "82 117 110 | 82 -82 117 -117 110 -110");
    CHECK_TEXT("KEY 2, Run: F2 again", pressed(QBKC_F2), "82 117 110 | 82 -82 117 -117 110 -110");
    key_assign(2, qbs_new_txt(""));
    CHECK_TEXT("KEY 2 with no text: F2", pressed(QBKC_F2), "0,60 | 15360 -15360");
}

void special() {
    exit_blocked = 1;
    exit_value = 0;
    CHECK_TEXT("Ctrl+Break with _EXIT", pressed(VK + QBVK_BREAK), " | -100318");
    CHECK_INT("_EXIT after it", func__exit(), 2);
    // libqb ends the program at Alt+F4 on Windows only; elsewhere it is a key like any other.
    CHECK_TEXT("Alt+F4 with _EXIT", pressed(QBKC_F4, {ALT}), WINDOWS_OR(" | 100308 -15872 -100308", "0,107 | 100308 15872 -15872 -100308"));
    CHECK_INT("_EXIT after it", func__exit(), WINDOWS_OR(1, 0));
    CHECK_INT("the program goes on", close_program, 0);
    exit_blocked = 0;
    CHECK_TEXT("Pause", pressed(VK + QBVK_PAUSE), " | -100019");
    CHECK_INT("the program waits", suspend_program, 1);
    CHECK_TEXT("a key ends the pause", pressed('x'), " | -120");
    CHECK_INT("the program goes on", suspend_program, 0);
    // ALT+ENTER goes round the modes of _FULLSCREEN; a program without a window only notes the smoothing.
    int32_t mode = fullscreen_allowedmode, smooth = fullscreen_allowedsmooth, old = fullscreen_smooth;
    std::string seen;
    for (int32_t allowed : {0, 1, 2}) {
        fullscreen_allowedmode = allowed;
        fullscreen_allowedsmooth = 1;
        fullscreen_smooth = 0;
        for (int k = 0; k < 2; k++) {
            seen += pressed(13, {ALT}); // a statement of its own: C++ may read fullscreen_smooth before the call
            seen += " smooth " + std::to_string(fullscreen_smooth) + "; ";
        }
    }
    CHECK_TEXT("Alt+Enter", seen, " | 100308 -13 -100308 smooth 1;  | 100308 -13 -100308 smooth 0;  | 100308 -13 -100308 smooth 0;  | 100308 -13 -100308 smooth 0;  | 100308 -13 -100308 smooth 0;  | 100308 -13 -100308 smooth 0; ");
    fullscreen_allowedmode = -1;
    CHECK_TEXT("Alt+Enter with _ALLOWFULLSCREEN _OFF", pressed(13, {ALT}), " | 100308 13 -13 -100308");
    fullscreen_allowedmode = mode;
    fullscreen_allowedsmooth = smooth;
    fullscreen_smooth = old;
}

// Without a window: _CAPSLOCK, _NUMLOCK and _SCROLLLOCK are 0 and their statements do nothing, and the functions a
// window's keys call drop every key, since no window has the focus. keyboard_window.h tests them with a window.
void no_window() {
    // With a window the statements would press the machine's real lock keys: keyboard.bas has none ($CONSOLE:ONLY).
    if (libqb_is_glut_up()) {
        CHECK_INT("keyboard.bas has no window", libqb_is_glut_up(), 0);
        return;
    }
    for (int32_t option : {1, 2, 3}) {
        sub__capslock(option);
        sub__numlock(option);
        sub__scrolllock(option);
    }
    CHECK_TEXT("_CAPSLOCK, _NUMLOCK, _SCROLLLOCK",
               std::to_string(func__capslock()) + " " + std::to_string(func__numlock()) + " " + std::to_string(func__scrolllock()),
               "0 0 0");
    clear();
    GLUT_KEYBOARD_BUTTON_FUNC(GLUTEmu_KeyboardKey::F1, 59, GLUTEmu_ButtonAction::Pressed, 0);
    GLUT_KEYBOARD_CHARACTER_FUNC(U'a', 0);
    GLUT_KEYBOARD_BUTTON_FUNC(GLUTEmu_KeyboardKey::F1, 59, GLUTEmu_ButtonAction::Released, 0);
    CHECK_TEXT("a window's keys, without a window", inkeys() + " | " + keyhits(), " | ");
}

} // namespace keyboard_test

int32_t keyboard_tests() {
    keyboard_test::plain_keys();
    keyboard_test::other_keys();
    keyboard_test::held_keys();
    keyboard_test::on_key();
    keyboard_test::key_text();
    keyboard_test::special();
    keyboard_test::no_window();
    keyboard_test::clear();
    return libqb_test::finish("keyboard");
}
