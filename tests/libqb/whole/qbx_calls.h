// Tests of the functions of libqb/internal/c/qbx.cpp, which is compiled into each program: SWAP, LBOUND and UBOUND's
// checks, the input devices (_DEVICEINPUT, _BUTTON, _AXIS, ...) with two devices of the test's own, STRIG ON and
// ON STRIG's setup, and _FREETIMER. The program (qbx_calls.bas) tests TIMER events and CLEAR. The values follow from
// the code's own rules and were confirmed by a run before its static variables became locals.

#include "check.h"
#include "game_controller.h"

#include <string>

// The functions of qbx.cpp that come after this header in it.
extern int32 device_selected;
extern int32 onstrig_inprogress;
extern onstrig_struct *onstrig;
extern int32 ontimer_nextfree;
extern uint32 ontimer_freelist_available;
int32 func__devices();
qbs *func__device(int32 i, int32 passed);
int32 func__deviceinput(int32 i, int32 passed);
int32 func__button(int32 i, int32 passed);
int32 func__buttonchange(int32 i, int32 passed);
double func__axis(int32 i, int32 passed);
double func__wheel(int32 i, int32 passed);
int32 func__lastbutton(int32 di, int32 passed);
int32 func__lastaxis(int32 di, int32 passed);
int32 func__lastwheel(int32 di, int32 passed);
void onstrig_setup(int32 i, int32 controller, int32 controller_passed, uint32 id, int64 pass);
void sub_strig(int32 i, int32 controller, int32 option, int32 passed);
int32 func__freetimer();
void sub_timer(int32 i, int32 option, int32 passed);

namespace qbx_test {
using namespace libqb_test;

void swaps() {
    qbs *a = string_of("first"), *b = string_of("the second");
    swap_string(a, b);
    CHECK_TEXT("SWAP of strings: the first", text(a), "the second");
    CHECK_TEXT("SWAP of strings: the second", text(b), "first");
    qbs_free(a);
    qbs_free(b);
    for (uint32 size : {0, 1, 3, 4, 7, 8, 11}) {
        char x[] = "abcdefghijkl", y[] = "ABCDEFGHIJKL";
        std::string x2 = std::string(y, size) + std::string(x + size), y2 = std::string(x, size) + std::string(y + size);
        swap_block(x, y, size);
        CHECK_TEXT("SWAP of records: the first", x, x2);
        CHECK_TEXT("SWAP of records: the second", y, y2);
    }
}

// An array of two dimensions, (3 TO 9, -2 TO 0), as generated code describes it.
void bounds() {
    ptrszint array[16] = {};
    array[2] = 1; // it has been given its bounds
    array[4] = -2, array[5] = 3;
    array[8] = 3, array[9] = 7;
    ptrszint handle = (ptrszint)array;
    CHECK_INT("LBOUND(a)", check_lbound(&handle, 1, 2), 3);
    CHECK_INT("UBOUND(a)", check_ubound(&handle, 1, 2), 9);
    CHECK_INT("LBOUND(a, 2)", check_lbound(&handle, 2, 2), -2);
    CHECK_INT("UBOUND(a, 2)", check_ubound(&handle, 2, 2), 0);
    check_lbound(&handle, 3, 2);
    CHECK_INT("LBOUND(a, 3) leaves no error", take_error(), 0);
    check_ubound(&handle, 0, 2);
    CHECK_INT("UBOUND(a, 0) leaves no error", take_error(), 0);
}

// Two devices: a stick with 3 buttons, 2 axes and 1 wheel, and one with 1 button.
void devices_of_the_test() {
    int32_t last = device_last;
    for (int k = 1; k <= 2; k++) {
        device_struct *d = &devices[last + k];
        *d = {};
        d->type = 1;
        d->name = (char *)(k == 1 ? "first device" : "second device");
        d->lastbutton = k == 1 ? 3 : 1;
        d->lastaxis = k == 1 ? 2 : 0;
        d->lastwheel = k == 1 ? 1 : 0;
        setupDevice(d);
    }
    device_last = last + 2;
    int32_t one = last + 1, two = last + 2;
    device_struct *a = &devices[one], *b = &devices[two];

    CHECK_INT("_DEVICES", func__devices(), two);
    CHECK_TEXT("_DEVICE$(1)", text(func__device(one, 1)), "first device");
    CHECK_INT("_LASTBUTTON(1)", func__lastbutton(one, 1), 3);
    CHECK_INT("_LASTAXIS(1)", func__lastaxis(one, 1), 2);
    CHECK_INT("_LASTWHEEL(1)", func__lastwheel(one, 1), 1);
    CHECK_INT("_LASTBUTTON(2)", func__lastbutton(two, 1), 1);
    CHECK_INT("_LASTAXIS(2)", func__lastaxis(two, 1), 0);
    CHECK_INT("_LASTWHEEL(2)", func__lastwheel(two, 1), 0);

    device_selected = -1;
    CHECK_INT("_DEVICEINPUT with no events", func__deviceinput(0, 0), 0);
    func__button(1, 1);
    CHECK_INT("_BUTTON with no device selected", take_error(), 5);
    func__buttonchange(1, 1);
    CHECK_INT("_BUTTONCHANGE with no device selected", take_error(), 5);
    func__axis(1, 1);
    CHECK_INT("_AXIS with no device selected", take_error(), 5);
    func__wheel(1, 1);
    CHECK_INT("_WHEEL with no device selected", take_error(), 5);

    // Events in this order: the second device's button, the first's button 2 down, its axis and wheel, button 2 up.
    int32 e = createDeviceEvent(b);
    setDeviceEventButtonValue(b, e, 0, 1);
    commitDeviceEvent(b);
    e = createDeviceEvent(a);
    setDeviceEventButtonValue(a, e, 1, 1);
    commitDeviceEvent(a);
    e = createDeviceEvent(a);
    setDeviceEventAxisValue(a, e, 1, -0.5);
    setDeviceEventWheelValue(a, e, 0, 3);
    commitDeviceEvent(a);
    e = createDeviceEvent(a);
    setDeviceEventButtonValue(a, e, 1, 0);
    commitDeviceEvent(a);

    CHECK_INT("_DEVICEINPUT: the oldest event's device", func__deviceinput(0, 0), two);
    CHECK_INT("_BUTTON", func__button(0, 0), -1);
    CHECK_INT("_BUTTONCHANGE", func__buttonchange(0, 0), -1);
    CHECK_INT("_LASTBUTTON of it", func__lastbutton(0, 0), 1);
    CHECK_INT("_LASTAXIS of it", func__lastaxis(0, 0), 0);
    CHECK_INT("_LASTWHEEL of it", func__lastwheel(0, 0), 0);
    CHECK_INT("_DEVICEINPUT: the next event's device", func__deviceinput(0, 0), one);
    CHECK_TEXT("_DEVICE$ of it", text(func__device(0, 0)), "first device");
    CHECK_INT("_BUTTON(1)", func__button(1, 1), 0);
    CHECK_INT("_BUTTON(2)", func__button(2, 1), -1);
    CHECK_INT("_BUTTONCHANGE(1)", func__buttonchange(1, 1), 0);
    CHECK_INT("_BUTTONCHANGE(2)", func__buttonchange(2, 1), -1);
    CHECK_INT("_DEVICEINPUT(1)", func__deviceinput(one, 1), -1);
    CHECK_INT("_AXIS, the first one", func__axis(0, 0) * 10, 0);
    CHECK_INT("_AXIS(2), in tenths", func__axis(2, 1) * 10, -5);
    CHECK_INT("_WHEEL", func__wheel(0, 0), 3);
    CHECK_INT("_BUTTONCHANGE(2), still down", func__buttonchange(2, 1), 0);
    CHECK_INT("_DEVICEINPUT(1) again", func__deviceinput(one, 1), -1);
    CHECK_INT("_BUTTON(2), up", func__button(2, 1), 0);
    CHECK_INT("_BUTTONCHANGE(2), up", func__buttonchange(2, 1), 1);
    CHECK_INT("_DEVICEINPUT(1), no more", func__deviceinput(one, 1), 0);
    CHECK_INT("no error so far", take_error(), 0);

    func__button(4, 1);
    CHECK_INT("_BUTTON(4)", take_error(), 5);
    func__buttonchange(0, 1);
    CHECK_INT("_BUTTONCHANGE(0)", take_error(), 5);
    func__axis(3, 1);
    CHECK_INT("_AXIS(3)", take_error(), 5);
    func__wheel(2, 1);
    CHECK_INT("_WHEEL(2)", take_error(), 5);
    func__lastbutton(0, 1);
    CHECK_INT("_LASTBUTTON(0)", take_error(), 5);
    func__lastaxis(0, 1);
    CHECK_INT("_LASTAXIS(0)", take_error(), 5);
    func__lastwheel(0, 1);
    CHECK_INT("_LASTWHEEL(0)", take_error(), 5);
    func__deviceinput(0, 1);
    CHECK_INT("_DEVICEINPUT(0)", take_error(), 5);
    func__device(0, 1);
    CHECK_INT("_DEVICE$(0)", take_error(), 5);
    device_last = last;
}

// onstrig's entry of a button, as text.
std::string strig(int32 controller, int32 button) {
    onstrig_struct &s = onstrig[(controller - 1) * 256 + button - 1];
    return std::to_string(s.id) + " " + std::to_string(s.pass) + " " + std::to_string(s.active) + " " + std::to_string(s.state);
}

void strig_events() {
    onstrig_setup(0, 0, 0, 11, 101);
    onstrig_setup(6, 0, 0, 12, 102);
    onstrig_setup(4, 3, 1, 13, 103);
    CHECK_TEXT("ON STRIG(0)", strig(1, 1), "11 101 0 0");
    CHECK_TEXT("ON STRIG(6)", strig(2, 2), "12 102 0 0");
    CHECK_TEXT("ON STRIG(4, 3)", strig(3, 2), "13 103 0 0");
    sub_strig(6, 0, 1, 1);
    sub_strig(4, 3, 3, 3);
    CHECK_TEXT("STRIG(6) ON", strig(2, 2), "12 102 1 0");
    CHECK_TEXT("STRIG(4, 3) STOP", strig(3, 2), "13 103 2 0");
    CHECK_TEXT("the others stay", strig(1, 1), "11 101 0 0");
    onstrig[0].state = 2;
    sub_strig(0, 0, 3, 0);
    CHECK_TEXT("STRIG STOP, of every button", strig(1, 1) + ", " + strig(2, 2) + ", " + strig(256, 256), "11 101 2 1, 12 102 2 0, 0 0 2 0");
    sub_strig(0, 0, 2, 0);
    CHECK_TEXT("STRIG OFF, of every button", strig(1, 1) + ", " + strig(2, 2) + ", " + strig(256, 256), "11 101 0 0, 12 102 0 0, 0 0 0 0");
    sub_strig(0, 300, 1, 3);
    onstrig_setup(0, 300, 1, 14, 104);
    CHECK_INT("a controller past the 256th: no error", take_error(), 0);
    sub_strig(1, 0, 1, 1);
    CHECK_INT("STRIG(1) ON", take_error(), 5);
    sub_strig(0, 0, 1, 3);
    CHECK_INT("STRIG(0, 0) ON", take_error(), 5);
    sub_strig(-1, 0, 1, 1);
    CHECK_INT("STRIG(-1) ON", take_error(), 5);
    onstrig_setup(1, 0, 0, 15, 105);
    CHECK_INT("ON STRIG(1)", take_error(), 5);
    onstrig_setup(0, 0, 1, 15, 105);
    CHECK_INT("ON STRIG(0, 0)", take_error(), 5);
    onstrig_setup(-1, 0, 0, 15, 105);
    CHECK_INT("ON STRIG(-1)", take_error(), 5);
    onstrig[0].id = onstrig[256 + 1].id = onstrig[512 + 1].id = 0;
}

void free_timers() {
    int32 first = func__freetimer(), second = func__freetimer();
    CHECK_INT("_FREETIMER: the next one", second, first + 1);
    CHECK_INT("_FREETIMER: the count", ontimer_nextfree, second + 1);
    sub_timer(first, 4, 1);
    CHECK_INT("TIMER(n) FREE: one to use again", ontimer_freelist_available, 1);
    CHECK_INT("_FREETIMER: the freed one again", func__freetimer(), first);
    sub_timer(first, 4, 1);
    sub_timer(second, 4, 1);
    new_error = 5;
    CHECK_INT("_FREETIMER with an error pending", func__freetimer(), 0);
    take_error();
}

} // namespace qbx_test

// A check the program makes itself.
void qbx_check(char *name, int32_t got, int32_t want) { CHECK_INT(name, got, want); }

int32_t qbx_tests() {
    qbx_test::swaps();
    qbx_test::bounds();
    qbx_test::devices_of_the_test();
    qbx_test::strig_events();
    qbx_test::free_timers();
    return libqb_test::finish("qbx");
}
