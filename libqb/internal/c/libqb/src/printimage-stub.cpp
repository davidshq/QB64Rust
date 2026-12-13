// _PRINTIMAGE without the printer: LPRINT's code in text-output.cpp and libqb.cpp calls sub__printimage in every
// program, and build.mk links this object into a program built without DEP_PRINTER, in place of printimage.o.
// It does nothing, as QB64pe's stub in libqb-cpp\screen-capture.cpp did (QB64Rust, OpenSpec change
// libqb-flags-out, D4).

#include "printer.h"

#include <cstdint>

void sub__printimage(int32_t i) {
    (void)i;
    return;
}
