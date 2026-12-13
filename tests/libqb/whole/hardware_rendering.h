// Tests of hardware rendering (libqb/internal/c/libqb/src/hardware-rendering.cpp, built without a window and with
// one) in a program without a window (hardware_rendering.bas) and with one
// (hardware_rendering_window.bas): _DISPLAYORDER (every combination of its four arguments from 0 to 5), _GLRENDER,
// new_hardware_img with a buffer of pixels (the stub without a window, the real one with one) and _FREEIMAGE of the
// image, and with a window NPO2_texture_generate. The idle function is called only without a window: with one it
// belongs to the window's thread. What calls OpenGL needs that thread too and is left to the programs that draw.
// Every value was recorded from qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, by the same calls in a
// header built with it, except the lines marked as QB64Rust's own.
//
// For an image whose width is already a power of two and whose height is not (4 by 3, say), QB64pe's
// NPO2_texture_generate wrote one pixel past a buffer exactly the size of the result, for a corner that does not
// exist. Ours does not; the last checks give it such a buffer.

#include "check.h"
#include "qblist.h"

#include <cstdlib>
#include <string>

// new_hardware_img's flags. Our graphics.h defines them; QB64pe's libqb.cpp defines them for itself only.
#ifndef NEW_HARDWARE_IMG__BUFFER_CONTENT
#    define NEW_HARDWARE_IMG__BUFFER_CONTENT 1
#    define NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER 2
#endif

// What a console-only program compiles of hardware-rendering.cpp: _DISPLAYORDER, _GLRENDER and the idle function.
void sub__displayorder(int32 method1, int32 method2, int32 method3, int32 method4);
void sub__glrender(int32 method);
void GLUT_IDLE_FUNC();
extern int32 displayorder_screen;
extern int32 displayorder_hardware;
extern int32 displayorder_glrender;
extern int32 displayorder_hardware1;
// The hardware images, in both builds, and what _FREEIMAGE frees them with.
int32 new_hardware_img(int32 x, int32 y, uint32 *pixels, int32 flags);
hardware_img_struct *get_hardware_img(int32 handle);
extern list *hardware_img_handles;
extern int32 HARDWARE_IMG_HANDLE_OFFSET;
void sub__freeimage(int32_t i, int32_t passed);
#ifndef DEPENDENCY_CONSOLE_ONLY
// Only a program with a window has it.
uint32 *NPO2_texture_generate(int32 *px, int32 *py, uint32 *pixels);
extern uint32 *NPO2_buffer;
extern int32 NPO2_buffer_size_in_pixels;
#endif

namespace hardware_rendering_help {

// The display order: the place (1 to 4, 0 for none) of _SCREEN, _HARDWARE, _HARDWARE1 and _GLRENDER.
inline std::string order() {
    return std::to_string(displayorder_screen) + std::to_string(displayorder_hardware) +
           std::to_string(displayorder_hardware1) + std::to_string(displayorder_glrender);
}

// _DISPLAYORDER m1, m2, m3, m4 for every m2, m3 and m4 from 0 to 5, each from the order 1, 2, 3, 4: the error, or
// the order it set, one per call.
inline std::string orders_from(int32_t m1) {
    std::string s;
    for (int m2 = 0; m2 <= 5; m2++)
        for (int m3 = 0; m3 <= 5; m3++)
            for (int m4 = 0; m4 <= 5; m4++) {
                sub__displayorder(1, 2, 3, 4);
                sub__displayorder(m1, m2, m3, m4);
                int32_t e = libqb_test::take_error();
                s += e ? "e" + std::to_string(e) : order();
                s += m4 == 5 ? (m3 == 5 ? "\n" : "|") : " ";
            }
    return s;
}

// _GLRENDER method from the default order: the error and the order.
inline std::string glrender(int32_t method) {
    sub__displayorder(1, 2, 4, 3);
    sub__glrender(method);
    return "e" + std::to_string(libqb_test::take_error()) + " " + order();
}

// A pixel buffer of w by h pixels holding 1, 2, 3 and so on, from malloc, as new_hardware_img may keep or free it.
inline uint32 *pixels(int32_t w, int32_t h) {
    uint32 *p = (uint32 *)malloc(w * h * 4);
    for (int32_t i = 0; i < w * h; i++)
        p[i] = i + 1;
    return p;
}

// A hardware image's record: its size, its fields, and its buffer of pixels, which is "null", "kept" (the buffer
// given), or "copy" with the copy's pixels.
inline std::string image(int32_t handle, const uint32 *given) {
    auto h = (hardware_img_struct *)list_get(hardware_img_handles, handle);
    if (!h)
        return "none";
    std::string s = std::to_string(h->w) + "x" + std::to_string(h->h) + " texture " + std::to_string(h->texture_handle) +
                    " context " + std::to_string(h->dest_context_handle) + " depth " +
                    std::to_string(h->depthbuffer_handle) + " pending " + std::to_string(h->pending_commands) +
                    " remove " + std::to_string(h->remove) + " alpha_off " + std::to_string(h->alpha_disabled) +
                    " depth_mode " + std::to_string(h->depthbuffer_mode) + " valid " + std::to_string(h->valid) +
                    " po2 " + std::to_string(h->source_state.PO2_fix) + " wrap " +
                    std::to_string(h->source_state.texture_wrap) + " smooth " +
                    std::to_string(h->source_state.smooth_stretched) + "," +
                    std::to_string(h->source_state.smooth_shrunk) + " buffer ";
    if (!h->software_pixel_buffer)
        return s + "null";
    if (h->software_pixel_buffer == given)
        return s + "kept";
    s += "copy";
    for (int32_t i = 0; i < h->w * h->h; i++)
        s += " " + std::to_string(h->software_pixel_buffer[i]);
    return s;
}

#ifndef DEPENDENCY_CONSOLE_ONLY
// NPO2_texture_generate on a w by h image of pixels 1, 2, 3 and so on: the size it gives, whether it gave the same
// buffer back, and the pixels it wrote, row by row. Only the pixels it writes are shown: the image's own and one
// more column and row where it widened or heightened the image; the rest of the buffer holds what was there before.
inline std::string npo2(int32_t w, int32_t h) {
    uint32 *p = pixels(w, h);
    int32_t nx = w, ny = h;
    uint32 *out = NPO2_texture_generate(&nx, &ny, p);
    std::string s = std::to_string(nx) + "x" + std::to_string(ny) + (out == p ? " same" : " new");
    int32_t cols = w < nx ? w + 1 : w;
    int32_t rows = h < ny ? h + 1 : h;
    for (int32_t y = 0; y < rows; y++) {
        s += y ? " |" : ":";
        for (int32_t x = 0; x < cols; x++)
            s += " " + std::to_string(out[x + nx * y]);
    }
    free(p);
    return s;
}
#endif

} // namespace hardware_rendering_help
using namespace hardware_rendering_help;

namespace hardware_rendering_test {

using namespace libqb_test;

void check_displayorder() {
    // The default order: _SCREEN first, then _HARDWARE, _GLRENDER and _HARDWARE1.
    CHECK_TEXT("the default", order(), "1243");
    // _DISPLAYORDER with every first argument from 0 to 5 (1 _SCREEN, 2 _HARDWARE, 3 _HARDWARE1, 4 _GLRENDER).
    CHECK_TEXT("first 0", orders_from(0), "0000 4000 0400 0040 0004 0000|3000 e5 3400 3040 3004 3000|0300 4300 e5 0340 0304 0300|0030 4030 0430 e5 0034 0030|0003 4003 0403 0043 e5 0003|0000 4000 0400 0040 0004 e5\0122000 e5 2400 2040 2004 2000|e5 e5 e5 e5 e5 e5|2300 e5 e5 2340 2304 2300|2030 e5 2430 e5 2034 2030|2003 e5 2403 2043 e5 2003|2000 e5 2400 2040 2004 e5\0120200 4200 e5 0240 0204 0200|3200 e5 e5 3240 3204 3200|e5 e5 e5 e5 e5 e5|0230 4230 e5 e5 0234 0230|0203 4203 e5 0243 e5 0203|0200 4200 e5 0240 0204 e5\0120020 4020 0420 e5 0024 0020|3020 e5 3420 e5 3024 3020|0320 4320 e5 e5 0324 0320|e5 e5 e5 e5 e5 e5|0023 4023 0423 e5 e5 0023|0020 4020 0420 e5 0024 e5\0120002 4002 0402 0042 e5 0002|3002 e5 3402 3042 e5 3002|0302 4302 e5 0342 e5 0302|0032 4032 0432 e5 e5 0032|e5 e5 e5 e5 e5 e5|0002 4002 0402 0042 e5 e5\0120000 4000 0400 0040 0004 e5|3000 e5 3400 3040 3004 e5|0300 4300 e5 0340 0304 e5|0030 4030 0430 e5 0034 e5|0003 4003 0403 0043 e5 e5|e5 e5 e5 e5 e5 e5\012");
    CHECK_TEXT("first 1", orders_from(1), "1000 e5 1400 1040 1004 1000|e5 e5 e5 e5 e5 e5|1300 e5 e5 1340 1304 1300|1030 e5 1430 e5 1034 1030|1003 e5 1403 1043 e5 1003|1000 e5 1400 1040 1004 e5\012e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5\0121200 e5 e5 1240 1204 1200|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|1230 e5 e5 e5 1234 1230|1203 e5 e5 1243 e5 1203|1200 e5 e5 1240 1204 e5\0121020 e5 1420 e5 1024 1020|e5 e5 e5 e5 e5 e5|1320 e5 e5 e5 1324 1320|e5 e5 e5 e5 e5 e5|1023 e5 1423 e5 e5 1023|1020 e5 1420 e5 1024 e5\0121002 e5 1402 1042 e5 1002|e5 e5 e5 e5 e5 e5|1302 e5 e5 1342 e5 1302|1032 e5 1432 e5 e5 1032|e5 e5 e5 e5 e5 e5|1002 e5 1402 1042 e5 e5\0121000 e5 1400 1040 1004 e5|e5 e5 e5 e5 e5 e5|1300 e5 e5 1340 1304 e5|1030 e5 1430 e5 1034 e5|1003 e5 1403 1043 e5 e5|e5 e5 e5 e5 e5 e5\012");
    CHECK_TEXT("first 2", orders_from(2), "0100 4100 e5 0140 0104 0100|3100 e5 e5 3140 3104 3100|e5 e5 e5 e5 e5 e5|0130 4130 e5 e5 0134 0130|0103 4103 e5 0143 e5 0103|0100 4100 e5 0140 0104 e5\0122100 e5 e5 2140 2104 2100|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|2130 e5 e5 e5 2134 2130|2103 e5 e5 2143 e5 2103|2100 e5 e5 2140 2104 e5\012e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5\0120120 4120 e5 e5 0124 0120|3120 e5 e5 e5 3124 3120|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|0123 4123 e5 e5 e5 0123|0120 4120 e5 e5 0124 e5\0120102 4102 e5 0142 e5 0102|3102 e5 e5 3142 e5 3102|e5 e5 e5 e5 e5 e5|0132 4132 e5 e5 e5 0132|e5 e5 e5 e5 e5 e5|0102 4102 e5 0142 e5 e5\0120100 4100 e5 0140 0104 e5|3100 e5 e5 3140 3104 e5|e5 e5 e5 e5 e5 e5|0130 4130 e5 e5 0134 e5|0103 4103 e5 0143 e5 e5|e5 e5 e5 e5 e5 e5\012");
    CHECK_TEXT("first 3", orders_from(3), "0010 4010 0410 e5 0014 0010|3010 e5 3410 e5 3014 3010|0310 4310 e5 e5 0314 0310|e5 e5 e5 e5 e5 e5|0013 4013 0413 e5 e5 0013|0010 4010 0410 e5 0014 e5\0122010 e5 2410 e5 2014 2010|e5 e5 e5 e5 e5 e5|2310 e5 e5 e5 2314 2310|e5 e5 e5 e5 e5 e5|2013 e5 2413 e5 e5 2013|2010 e5 2410 e5 2014 e5\0120210 4210 e5 e5 0214 0210|3210 e5 e5 e5 3214 3210|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|0213 4213 e5 e5 e5 0213|0210 4210 e5 e5 0214 e5\012e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5\0120012 4012 0412 e5 e5 0012|3012 e5 3412 e5 e5 3012|0312 4312 e5 e5 e5 0312|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|0012 4012 0412 e5 e5 e5\0120010 4010 0410 e5 0014 e5|3010 e5 3410 e5 3014 e5|0310 4310 e5 e5 0314 e5|e5 e5 e5 e5 e5 e5|0013 4013 0413 e5 e5 e5|e5 e5 e5 e5 e5 e5\012");
    CHECK_TEXT("first 4", orders_from(4), "0001 4001 0401 0041 e5 0001|3001 e5 3401 3041 e5 3001|0301 4301 e5 0341 e5 0301|0031 4031 0431 e5 e5 0031|e5 e5 e5 e5 e5 e5|0001 4001 0401 0041 e5 e5\0122001 e5 2401 2041 e5 2001|e5 e5 e5 e5 e5 e5|2301 e5 e5 2341 e5 2301|2031 e5 2431 e5 e5 2031|e5 e5 e5 e5 e5 e5|2001 e5 2401 2041 e5 e5\0120201 4201 e5 0241 e5 0201|3201 e5 e5 3241 e5 3201|e5 e5 e5 e5 e5 e5|0231 4231 e5 e5 e5 0231|e5 e5 e5 e5 e5 e5|0201 4201 e5 0241 e5 e5\0120021 4021 0421 e5 e5 0021|3021 e5 3421 e5 e5 3021|0321 4321 e5 e5 e5 0321|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|0021 4021 0421 e5 e5 e5\012e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5\0120001 4001 0401 0041 e5 e5|3001 e5 3401 3041 e5 e5|0301 4301 e5 0341 e5 e5|0031 4031 0431 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5\012");
    CHECK_TEXT("first 5", orders_from(5), "0000 4000 0400 0040 0004 e5|3000 e5 3400 3040 3004 e5|0300 4300 e5 0340 0304 e5|0030 4030 0430 e5 0034 e5|0003 4003 0403 0043 e5 e5|e5 e5 e5 e5 e5 e5\0122000 e5 2400 2040 2004 e5|e5 e5 e5 e5 e5 e5|2300 e5 e5 2340 2304 e5|2030 e5 2430 e5 2034 e5|2003 e5 2403 2043 e5 e5|e5 e5 e5 e5 e5 e5\0120200 4200 e5 0240 0204 e5|3200 e5 e5 3240 3204 e5|e5 e5 e5 e5 e5 e5|0230 4230 e5 e5 0234 e5|0203 4203 e5 0243 e5 e5|e5 e5 e5 e5 e5 e5\0120020 4020 0420 e5 0024 e5|3020 e5 3420 e5 3024 e5|0320 4320 e5 e5 0324 e5|e5 e5 e5 e5 e5 e5|0023 4023 0423 e5 e5 e5|e5 e5 e5 e5 e5 e5\0120002 4002 0402 0042 e5 e5|3002 e5 3402 3042 e5 e5|0302 4302 e5 0342 e5 e5|0032 4032 0432 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5\012e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5|e5 e5 e5 e5 e5 e5\012");
    CHECK_TEXT("first -1", orders_from(-1), "0000 4000 0400 0040 0004 0000|3000 e5 3400 3040 3004 3000|0300 4300 e5 0340 0304 0300|0030 4030 0430 e5 0034 0030|0003 4003 0403 0043 e5 0003|0000 4000 0400 0040 0004 e5\0122000 e5 2400 2040 2004 2000|e5 e5 e5 e5 e5 e5|2300 e5 e5 2340 2304 2300|2030 e5 2430 e5 2034 2030|2003 e5 2403 2043 e5 2003|2000 e5 2400 2040 2004 e5\0120200 4200 e5 0240 0204 0200|3200 e5 e5 3240 3204 3200|e5 e5 e5 e5 e5 e5|0230 4230 e5 e5 0234 0230|0203 4203 e5 0243 e5 0203|0200 4200 e5 0240 0204 e5\0120020 4020 0420 e5 0024 0020|3020 e5 3420 e5 3024 3020|0320 4320 e5 e5 0324 0320|e5 e5 e5 e5 e5 e5|0023 4023 0423 e5 e5 0023|0020 4020 0420 e5 0024 e5\0120002 4002 0402 0042 e5 0002|3002 e5 3402 3042 e5 3002|0302 4302 e5 0342 e5 0302|0032 4032 0432 e5 e5 0032|e5 e5 e5 e5 e5 e5|0002 4002 0402 0042 e5 e5\0120000 4000 0400 0040 0004 e5|3000 e5 3400 3040 3004 e5|0300 4300 e5 0340 0304 e5|0030 4030 0430 e5 0034 e5|0003 4003 0403 0043 e5 e5|e5 e5 e5 e5 e5 e5\012");
}

void check_glrender() {
    // _GLRENDER _BEHIND (1), _ONTOP (2), _ONLY (3), and values it ignores.
    CHECK_TEXT("_GLRENDER 0", glrender(0), "e0 1243");
    CHECK_TEXT("_GLRENDER 1", glrender(1), "e0 2341");
    CHECK_TEXT("_GLRENDER 2", glrender(2), "e0 1243");
    CHECK_TEXT("_GLRENDER 3", glrender(3), "e0 0001");
    CHECK_TEXT("_GLRENDER 4", glrender(4), "e0 1243");
    CHECK_TEXT("_GLRENDER -1", glrender(-1), "e0 1243");
#ifdef DEPENDENCY_CONSOLE_ONLY
    // The idle function does nothing in a program without a window. With one it runs on the window's thread only.
    GLUT_IDLE_FUNC();
    CHECK_TEXT("after the idle function", order(), "1243");
#endif
    sub__displayorder(1, 2, 4, 3);
}

// The record a new hardware image with a buffer of pixels gets, and its handle for _FREEIMAGE. Without a window the
// stub keeps no pixels; with one the image keeps a copy, or the buffer itself.
void check_new_hardware_img() {
    const std::string fields = " texture 0 context 0 depth 0 pending 0 remove 0 alpha_off 0 depth_mode 1 valid 1 po2 0 "
                               "wrap -1 smooth -1,-1 buffer ";
#ifdef DEPENDENCY_CONSOLE_ONLY
    const std::string copy = "null", given_back = "null";
#else
    const std::string copy = "copy 1 2 3 4 5 6", given_back = "kept";
#endif
    uint32 *given = pixels(3, 2);
    int32_t copied = new_hardware_img(3, 2, given, NEW_HARDWARE_IMG__BUFFER_CONTENT | NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER);
    CHECK_TEXT("a copy of the buffer", image(copied, given), "3x2" + fields + copy);
    free(given);
    given = pixels(2, 2);
    int32_t kept = new_hardware_img(2, 2, given, NEW_HARDWARE_IMG__BUFFER_CONTENT);
    CHECK_TEXT("the buffer given", image(kept, given), "2x2" + fields + given_back);
    CHECK_INT("handles in turn", kept - copied, 1);

    // The handle a program sees, and _FREEIMAGE on it: the image is no longer valid at once, and a second
    // _FREEIMAGE of it is an error.
    int32_t handle = kept + HARDWARE_IMG_HANDLE_OFFSET;
    CHECK_INT("found by its handle", get_hardware_img(handle) != nullptr, 1);
    sub__freeimage(handle, 1);
    CHECK_INT("_FREEIMAGE", take_error(), 0);
    CHECK_INT("not found after _FREEIMAGE", get_hardware_img(handle) != nullptr, 0);
    sub__freeimage(handle, 1);
    CHECK_INT("_FREEIMAGE again", take_error(), 258);
    sub__freeimage(copied + HARDWARE_IMG_HANDLE_OFFSET, 1);
    take_error();
}

#ifndef DEPENDENCY_CONSOLE_ONLY
// NPO2_texture_generate: an image that is not a power of two each way is copied into the next sizes that are, with
// its last column and row repeated once past its edge. 5 by 3 runs first (see the top of this file).
void check_npo2() {
    CHECK_TEXT("5 by 3", npo2(5, 3), "8x4 new: 1 2 3 4 5 5 | 6 7 8 9 10 10 | 11 12 13 14 15 15 | 11 12 13 14 15 15");
    CHECK_TEXT("4 by 2", npo2(4, 2), "4x2 same: 1 2 3 4 | 5 6 7 8");
    CHECK_TEXT("3 by 2", npo2(3, 2), "4x2 new: 1 2 3 3 | 4 5 6 6");
    CHECK_TEXT("4 by 3", npo2(4, 3), "4x4 new: 1 2 3 4 | 5 6 7 8 | 9 10 11 12 | 9 10 11 12");
    CHECK_TEXT("3 by 3", npo2(3, 3), "4x4 new: 1 2 3 3 | 4 5 6 6 | 7 8 9 9 | 7 8 9 9");
    CHECK_TEXT("1 by 1", npo2(1, 1), "1x1 same: 1");
    CHECK_TEXT("1 by 5", npo2(1, 5), "1x8 new: 1 | 2 | 3 | 4 | 5 | 5");
    // QB64Rust's own: 4 by 3 into a buffer of exactly 16 pixels writes nothing past it. QB64pe wrote the 17th
    // pixel, a corner of a column the image does not have. The buffer is made one pixel longer to hold a mark.
    NPO2_buffer = (uint32 *)realloc(NPO2_buffer, 17 * 4);
    NPO2_buffer_size_in_pixels = 16;
    NPO2_buffer[16] = 0xDEADBEEF;
    CHECK_TEXT("4 by 3, exact buffer", npo2(4, 3), "4x4 new: 1 2 3 4 | 5 6 7 8 | 9 10 11 12 | 9 10 11 12");
    CHECK_INT("4 by 3, pixel past the buffer", (int64_t)NPO2_buffer[16], (int64_t)0xDEADBEEF);
}
#endif

} // namespace hardware_rendering_test

int32_t hardware_rendering_tests() {
    using namespace hardware_rendering_test;
    check_displayorder();
    check_glrender();
    check_new_hardware_img();
#ifdef DEPENDENCY_CONSOLE_ONLY
    return finish("hardware_rendering");
#else
    check_npo2();
    return finish("hardware_rendering_window");
#endif
}
