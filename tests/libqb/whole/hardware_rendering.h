// Tests of the part of hardware rendering (libqb/internal/c/libqb-cpp/hardware-rendering.cpp) that a program without a
// window compiles: _DISPLAYORDER (every combination of its four arguments from 0 to 5), _GLRENDER and the idle
// function. The OpenGL renderer itself is compiled only into programs with a window. Every value was recorded from
// qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, by the same calls in a header built with it.

#include "check.h"

#include <string>

// What a console-only program compiles of hardware-rendering.cpp: _DISPLAYORDER, _GLRENDER and the idle function.
void sub__displayorder(int32 method1, int32 method2, int32 method3, int32 method4);
void sub__glrender(int32 method);
void GLUT_IDLE_FUNC();
extern int32 displayorder_screen;
extern int32 displayorder_hardware;
extern int32 displayorder_glrender;
extern int32 displayorder_hardware1;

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
    // The idle function does nothing in a program without a window.
    GLUT_IDLE_FUNC();
    CHECK_TEXT("after the idle function", order(), "1243");
    sub__displayorder(1, 2, 4, 3);
}

} // namespace hardware_rendering_test

int32_t hardware_rendering_tests() {
    using namespace hardware_rendering_test;
    check_displayorder();
    check_glrender();
    return finish("hardware_rendering");
}
