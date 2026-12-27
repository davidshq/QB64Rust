// Tests of the keyboard in a program with a window (keyboard_window.bas): the functions GLFW calls when a key is pressed
// or a character typed, GLUT_KEYBOARD_BUTTON_FUNC and GLUT_KEYBOARD_CHARACTER_FUNC (libqb/internal/c/libqb/src/
// keyboard.cpp), called in the order GLFW calls them. What INKEY$, _KEYHIT, _KEYDOWN, INP(&H60) and the keyboard's
// _DEVICES events then give. keyboard_test.h tests keyboard_keydown, which these functions end in, without a window.
//
// The window is on the runner's hidden desktop, which no one types on, and reports focus there; a program without a
// window drops every key. The checks leave out what acts on the window or the machine: Alt+Enter, Alt+F4, and
// _CAPSLOCK, _NUMLOCK and _SCROLLLOCK as statements, which press the real lock keys.
//
// Every value was recorded from libqb itself on 2026-12-21 and read against the code, as keyboard_test.h's were. 2 are
// QB64Rust's own: the key a character outside code page 437 presses is let go (DIVERGENCES-QB64PE.md D-110). So are
// the 6 of Pause with Ctrl, which is Ctrl+Break (D-115).

#include "check.h"

#include "glut-emu.h"
#include "keyboard.h"

#include <chrono>
#include <string>
#include <thread>
#include <vector>

int32 func_inp(int32 port);
int32 func__deviceinput(int32 i, int32 passed);
int32 func__button(int32 i, int32 passed);
int32 func__exit();
extern int32 exit_blocked;
extern int32 exit_value;
extern std::atomic<uint8> suspend_program;
extern int32_t qb64rust_strings_utf8;

namespace keyboard_window_test {
using namespace libqb_test;

using Key = GLUTEmu_KeyboardKey;
constexpr auto PRESSED = GLUTEmu_ButtonAction::Pressed;
constexpr auto RELEASED = GLUTEmu_ButtonAction::Released;
constexpr auto REPEATED = GLUTEmu_ButtonAction::Repeated;
constexpr int SHIFT = GLUTEmu_KeyboardKeyModifier::Shift, CTRL = GLUTEmu_KeyboardKeyModifier::Control,
              ALT = GLUTEmu_KeyboardKeyModifier::Alt, CAPS = GLUTEmu_KeyboardKeyModifier::CapsLock,
              NUM = GLUTEmu_KeyboardKeyModifier::NumLock;

// The scan codes Windows gives these keys (set 1); an extended key has the same number as its plain neighbor.
constexpr int SC_A = 30, SC_Q = 16, SC_1 = 2, SC_MINUS = 12, SC_SPACE = 57, SC_ENTER = 28, SC_F1 = 59,
              SC_UP = 72, SC_KP7 = 71, SC_KP_DECIMAL = 83, SC_LSHIFT = 42, SC_LCTRL = 29, SC_ALT = 56, SC_PAUSE = 69;

// Lets go of every key still held, as the focus leaving does, and empties every queue a key fills: INKEY$, _KEYHIT,
// port &H60 and the keyboard's _DEVICES events.
void clear() {
    GLUT_KEYBOARD_FOCUS_FUNC(false);
    sub__keyclear(0, 0);
    // INP(&H60) gives the next scan code, or the last one again once none is left. Two equal in a row mean none is
    // left, since the queue never holds the same code twice in a row.
    while (func_inp(0x60) != func_inp(0x60)) {
    }
    while (func__deviceinput(1, 1)) {
    }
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

// A key as GLFW reports it: its press, the character it typed if any, and its release. A held modifier is pressed
// before and released after, as a hand does, and named in the modifiers of every event between.
struct Typed {
    Key key;
    int scancode;
    char32_t character = 0; // 0: GLFW calls no character function
    int mods = 0;
};

void modifier_keys(int mods, GLUTEmu_ButtonAction action, int held) {
    if (mods & SHIFT)
        GLUT_KEYBOARD_BUTTON_FUNC(Key::LeftShift, SC_LSHIFT, action, held);
    if (mods & CTRL)
        GLUT_KEYBOARD_BUTTON_FUNC(Key::LeftControl, SC_LCTRL, action, held);
    if (mods & ALT)
        GLUT_KEYBOARD_BUTTON_FUNC(Key::LeftAlt, SC_ALT, action, held);
}

void type(const Typed &t) {
    int held = t.mods & (SHIFT | CTRL | ALT);
    modifier_keys(held, PRESSED, held);
    GLUT_KEYBOARD_BUTTON_FUNC(t.key, t.scancode, PRESSED, t.mods);
    if (t.character)
        GLUT_KEYBOARD_CHARACTER_FUNC(t.character, t.mods);
    GLUT_KEYBOARD_BUTTON_FUNC(t.key, t.scancode, RELEASED, t.mods);
    modifier_keys(held, RELEASED, 0);
}

// Types the keys, then reads INKEY$ and _KEYHIT.
std::string typed(const std::vector<Typed> &keys) {
    clear();
    for (const Typed &t : keys)
        type(t);
    std::string s = inkeys();
    return s + " | " + keyhits();
}

std::string typed(const Typed &t) {
    return typed(std::vector<Typed>{t});
}

// The name the keyboard layout gives a key, as keyboard.cpp asks GLFW for it.
std::string key_name(Key key, int scancode) {
    const char *name = GLUTEmu_KeyboardGetKeyName(key, scancode);
    return name ? name : "";
}

void printable_keys() {
    CHECK_TEXT("a", typed({Key::A, SC_A, U'a'}), "97 | 97 -97");
    CHECK_TEXT("A with Shift", typed({Key::A, SC_A, U'A', SHIFT}), "65 | 100304 65 -65 -100304");
    CHECK_TEXT("A with Caps Lock", typed({Key::A, SC_A, U'A', CAPS}), "65 | 65 -65");
    CHECK_TEXT("! with Shift", typed({Key::One, SC_1, U'!', SHIFT}), "33 | 100304 33 -33 -100304");
    CHECK_TEXT("a space", typed({Key::Space, SC_SPACE, U' '}), "32 | 32 -32");
    CHECK_TEXT("_ with Shift", typed({Key::Minus, SC_MINUS, U'_', SHIFT}), "95 | 100304 95 -95 -100304");
    CHECK_TEXT("three keys", typed({{Key::A, SC_A, U'a'}, {Key::One, SC_1, U'1'}, {Key::Space, SC_SPACE, U' '}}),
               "97 49 32 | 97 -97 49 -49 32 -32");
}

void direct_keys() {
    CHECK_TEXT("Enter", typed({Key::Enter, SC_ENTER}), "13 | 13 -13");
    CHECK_TEXT("F1", typed({Key::F1, SC_F1}), "0,59 | 15104 -15104");
    CHECK_TEXT("F1 with Shift", typed({Key::F1, SC_F1, 0, SHIFT}), "0,84 | 100304 15104 -15104 -100304");
    CHECK_TEXT("Up", typed({Key::Up, SC_UP}), "0,72 | 18432 -18432");
    CHECK_TEXT("Up with Ctrl", typed({Key::Up, SC_UP, 0, CTRL}), "0,141 | 100306 18432 -18432 -100306");
    // A character GLFW reports after a key that is not deferred is not typed twice.
    CHECK_TEXT("Enter, and a character after it", typed({Key::Enter, SC_ENTER, U'\r'}), "13 | 13 -13");
    // A held key repeats: a second press, and one release.
    clear();
    GLUT_KEYBOARD_BUTTON_FUNC(Key::F1, SC_F1, PRESSED, 0);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::F1, SC_F1, REPEATED, 0);
    CHECK_INT("_KEYDOWN while F1 is held", func__keydown(QBKC_F1), -1);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::F1, SC_F1, RELEASED, 0);
    CHECK_INT("_KEYDOWN after it", func__keydown(QBKC_F1), 0);
    CHECK_TEXT("F1 held", inkeys() + " | " + keyhits(), "0,59 0,59 | 15104 15104 -15104");
}

void number_pad() {
    CHECK_TEXT("7 with Num Lock", typed({Key::KP7, SC_KP7, 0, NUM}), "55 | 55 -55");
    CHECK_TEXT("7 without Num Lock", typed({Key::KP7, SC_KP7}), "0,71 | 18176 -18176");
    // Shift turns Num Lock off for the key, and on the number pad without Num Lock Shift gives the digit.
    CHECK_TEXT("7 with Num Lock and Shift", typed({Key::KP7, SC_KP7, 0, NUM | SHIFT}), "55 | 100304 18176 -18176 -100304");
    CHECK_TEXT("7 with Alt", typed({Key::KP7, SC_KP7, 0, ALT}), "0,126 | 100308 55 -55 -100308");
    CHECK_TEXT("the period with Num Lock", typed({Key::KPDecimal, SC_KP_DECIMAL, 0, NUM}), "46 | 46 -46");
    CHECK_TEXT("the period without Num Lock", typed({Key::KPDecimal, SC_KP_DECIMAL}), "0,83 | 21248 -21248");
    CHECK_TEXT("the period with Alt", typed({Key::KPDecimal, SC_KP_DECIMAL, 0, ALT}), "0,52 | 100308 46 -46 -100308");
}

// Ctrl and Alt take the key's own character, the one the layout names it by; GLFW calls no character function for
// them. The values hold for a layout that names these keys as the US layout does; another skips them, with a line.
void control_keys() {
    const std::string names = key_name(Key::A, SC_A) + key_name(Key::Q, SC_Q) + key_name(Key::One, SC_1) +
                              key_name(Key::Minus, SC_MINUS);
    if (names != "aq1-") {
        printf("keyboard_window: Ctrl and Alt skipped, since the keyboard layout names A, Q, 1 and - as %s\n",
               names.c_str());
        return;
    }
    CHECK_TEXT("a with Ctrl", typed({Key::A, SC_A, 0, CTRL}), "1 | 100306 97 -97 -100306");
    // type() presses Shift before Ctrl, so _KEYHIT names them in that order.
    CHECK_TEXT("A with Ctrl and Shift", typed({Key::A, SC_A, 0, CTRL | SHIFT}), "1 | 100304 100306 65 -65 -100304 -100306");
    CHECK_TEXT("a with Ctrl and Caps Lock", typed({Key::A, SC_A, 0, CTRL | CAPS}), "1 | 100306 65 -65 -100306");
    CHECK_TEXT("q with Alt", typed({Key::Q, SC_Q, 0, ALT}), "0,16 | 100308 113 -113 -100308");
    CHECK_TEXT("1 with Alt", typed({Key::One, SC_1, 0, ALT}), "0,120 | 100308 49 -49 -100308");
    CHECK_TEXT("1 with Ctrl and Shift", typed({Key::One, SC_1, 0, CTRL | SHIFT}), " | 100304 100306 49 -49 -100304 -100306");
    CHECK_TEXT("- with Ctrl", typed({Key::Minus, SC_MINUS, 0, CTRL}), "31 | 100306 45 -45 -100306");
}

// Pause with Ctrl is Ctrl+Break, which GLFW has no key of its own for; Pause alone still pauses the program. _EXIT
// blocks the end of the program that Ctrl+Break is.
void ctrl_break() {
    exit_blocked = 1;
    exit_value = 0;
    CHECK_TEXT("Pause with Ctrl", typed({Key::Pause, SC_PAUSE, 0, CTRL}), " | 100306 -100318 -100306");
    CHECK_INT("_EXIT after Pause with Ctrl", func__exit(), 2);
    CHECK_INT("Pause with Ctrl does not pause", suspend_program, 0);
    CHECK_TEXT("Pause alone", typed({Key::Pause, SC_PAUSE}), " | -100019");
    CHECK_INT("Pause alone pauses", suspend_program, 1);
    suspend_program = 0;
    CHECK_INT("_EXIT after Pause alone", func__exit(), 0);
    exit_blocked = 0;
}

// Characters the layout makes: AltGr, a dead key, a key GLFW has no name for, and characters outside code page 437.
void characters() {
    // A dead key types nothing by itself: the next key gets the accent, as one character.
    CHECK_TEXT("a dead key, then e", typed({{Key::Equal, 13}, {Key::E, 18, U'\u00e9'}}), "130 | 130 -130");
    // AltGr is the right Alt key alone; with it a key types the layout's third character.
    clear();
    GLUT_KEYBOARD_BUTTON_FUNC(Key::RightAlt, SC_ALT, PRESSED, ALT);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::Q, SC_Q, PRESSED, ALT);
    GLUT_KEYBOARD_CHARACTER_FUNC(U'@', ALT);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::Q, SC_Q, RELEASED, ALT);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::RightAlt, SC_ALT, RELEASED, 0);
    CHECK_TEXT("@ with AltGr", inkeys() + " | " + keyhits(), "64 | 100307 64 -64 -100307");
    CHECK_TEXT("a key GLFW has no name for", typed({Key::Unknown, 86, U'\u00e4'}), "132 | 132 -132");
    CHECK_TEXT("a full-width A", typed({Key::A, SC_A, U'\uff21'}), "65 | 65 -65");
    CHECK_TEXT("an ideographic space", typed({Key::Space, SC_SPACE, U'\u3000'}), "32 | 32 -32");
    // The euro sign is not in code page 437: INKEY$ gets nothing for it, and _KEYHIT its code point marked as one
    // (1073741824 + 8364). At the key's release the key's own character, e, is pressed in its place, and let go with the
    // euro sign. QB64pe's keyboard.cpp at 16f629784e lets go of the euro sign only, so e stays held until the focus
    // leaves: these 2 checks are QB64Rust's own (DIVERGENCES-QB64PE.md D-110).
    CHECK_TEXT("the euro sign", typed({Key::E, 18, U'\u20ac'}), "101 | 1073750188 101 -1073750188 -101");
    CHECK_INT("_KEYDOWN of e after the euro sign", func__keydown('e'), 0);
    // In a UTF-8 program INKEY$ gets every character, as its UTF-8 bytes (utf8-input).
    qb64rust_strings_utf8 = 1;
    CHECK_TEXT("e acute, UTF-8", typed({Key::E, 18, U'\u00e9'}), "195,169 | 130 -130");
    CHECK_TEXT("the euro sign, UTF-8", typed({Key::E, 18, U'\u20ac'}), "226,130,172 | 1073750188 -1073750188");
    CHECK_TEXT("a, UTF-8", typed({Key::A, SC_A, U'a'}), "97 | 97 -97");
    qb64rust_strings_utf8 = 0;
}

// What port &H60 gives: the scan code of each press, and of each release with 128 added; a repeat adds none.
void port_60h() {
    clear();
    type({Key::A, SC_A, U'a'});
    type({Key::Up, SC_UP});
    GLUT_KEYBOARD_BUTTON_FUNC(Key::F1, SC_F1, PRESSED, 0);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::F1, SC_F1, REPEATED, 0);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::F1, SC_F1, RELEASED, 0);
    type({Key::Unknown, 86, U'\u00e4'});
    type({Key::F13, 100});
    std::string s;
    for (int n = 0; n < 12; n++)
        s += (n ? " " : "") + std::to_string(func_inp(0x60));
    CHECK_TEXT("INP(&H60)", s, "30 158 72 200 59 187 100 228 228 228 228 228");
    clear();
}

// The keyboard's _DEVICES events: a button per scan code, plus 256 for an extended key.
std::string device_events(const Typed &t) {
    clear();
    type(t);
    std::string s;
    while (func__deviceinput(1, 1)) {
        int32_t button = t.scancode + 1 + (t.key == Key::Up || t.key == Key::KPEnter ? 256 : 0);
        s += (s.empty() ? "" : " ") + std::to_string(func__button(button, 1));
    }
    return s;
}

void device_buttons() {
    CHECK_TEXT("_DEVICES: a", device_events({Key::A, SC_A, U'a'}), "-1 0");
    CHECK_TEXT("_DEVICES: Up", device_events({Key::Up, SC_UP}), "-1 0");
    CHECK_TEXT("_DEVICES: Enter on the number pad", device_events({Key::KPEnter, SC_ENTER}), "-1 0");
    CHECK_TEXT("_DEVICES: a key GLFW has no name for", device_events({Key::Unknown, 86, U'\u00e4'}), "-1 0");
    CHECK_TEXT("_DEVICES: no scan code", device_events({Key::F1, 0}), "");
    clear();
}

// When the window loses the focus, every held key is let go.
void focus() {
    clear();
    GLUT_KEYBOARD_BUTTON_FUNC(Key::LeftShift, SC_LSHIFT, PRESSED, SHIFT);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::F1, SC_F1, PRESSED, SHIFT);
    CHECK_INT("_KEYDOWN of Shift, held", func__keydown(VK + QBVK_LSHIFT), -1);
    GLUT_KEYBOARD_FOCUS_FUNC(false);
    CHECK_INT("_KEYDOWN of Shift, after the focus left", func__keydown(VK + QBVK_LSHIFT), 0);
    CHECK_INT("_KEYDOWN of F1, after the focus left", func__keydown(QBKC_F1), 0);
    CHECK_TEXT("what the focus leaving gave", inkeys() + " | " + keyhits(), "0,84 | 100304 15104 -100304 -15104");
    // A key half typed when the focus left: the focus forgets the key, so the character that comes after is typed as
    // one from a key GLFW has no name for, and the key's release lets go of its own character.
    GLUT_KEYBOARD_BUTTON_FUNC(Key::A, SC_A, PRESSED, 0);
    GLUT_KEYBOARD_FOCUS_FUNC(false);
    GLUT_KEYBOARD_CHARACTER_FUNC(U'a', 0);
    GLUT_KEYBOARD_BUTTON_FUNC(Key::A, SC_A, RELEASED, 0);
    CHECK_TEXT("a key half typed", inkeys() + " | " + keyhits(), "97 | 97 -97");
    clear();
}

} // namespace keyboard_window_test

int32_t keyboard_window_tests() {
    using namespace keyboard_window_test;
    // GLFW reports the focus once the window has shown; the window's thread sets it.
    for (int i = 0; i < 300 && !GLUTEmu_WindowIsFocused(); i++)
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    CHECK_INT("the window has the focus", GLUTEmu_WindowIsFocused(), 1);
    // Without the focus every key is dropped: one failure says so, not one per check.
    if (!GLUTEmu_WindowIsFocused())
        return finish("keyboard_window");
    printable_keys();
    direct_keys();
    number_pad();
    control_keys();
    ctrl_break();
    characters();
    port_60h();
    device_buttons();
    focus();
    return finish("keyboard_window");
}
