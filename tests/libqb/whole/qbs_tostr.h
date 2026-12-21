// Tests of _TOSTR$ (libqb/internal/c/libqb/src/qbs__tostr.cpp): qbs__tostr for each type, as generated code calls
// it. The values follow from the code's own rules: C's "%G" with 7, 16 or 19 digits, or with the digits passed,
// 1 to that many, and the exponent's E written D for a DOUBLE and F for a _FLOAT.

#include "check.h"

#include <cmath>
#include <string>

namespace qbs_tostr_test {
using namespace libqb_test;

// The text of a temporary string, which it then frees.
inline std::string taken(qbs *s) {
    std::string t = text(s);
    qbs_free(s);
    return t;
}

void integers() {
    CHECK_TEXT("_INTEGER64 lowest", taken(qbs__tostr((int64_t)INT64_MIN, 0, 0)), "-9223372036854775808");
    CHECK_TEXT("_INTEGER64 highest", taken(qbs__tostr((int64_t)INT64_MAX, 0, 0)), "9223372036854775807");
    CHECK_TEXT("LONG lowest", taken(qbs__tostr((int32_t)INT32_MIN, 0, 0)), "-2147483648");
    CHECK_TEXT("LONG 0", taken(qbs__tostr((int32_t)0, 0, 0)), "0");
    CHECK_TEXT("INTEGER lowest", taken(qbs__tostr((int16_t)-32768, 0, 0)), "-32768");
    CHECK_TEXT("INTEGER 12", taken(qbs__tostr((int16_t)12, 0, 0)), "12");
    CHECK_TEXT("_BYTE lowest", taken(qbs__tostr((int8_t)-128, 0, 0)), "-128");
    CHECK_TEXT("_BYTE highest", taken(qbs__tostr((int8_t)127, 0, 0)), "127");
    CHECK_TEXT("_UNSIGNED _INTEGER64 highest", taken(qbs__tostr((uint64_t)UINT64_MAX, 0, 0)),
               "18446744073709551615");
    CHECK_TEXT("_UNSIGNED LONG highest", taken(qbs__tostr((uint32_t)UINT32_MAX, 0, 0)), "4294967295");
    CHECK_TEXT("_UNSIGNED INTEGER highest", taken(qbs__tostr((uint16_t)65535, 0, 0)), "65535");
    CHECK_TEXT("_UNSIGNED _BYTE highest", taken(qbs__tostr((uint8_t)255, 0, 0)), "255");
    // The digits mean nothing to an integer, passed or not.
    CHECK_TEXT("LONG with 2 digits", taken(qbs__tostr((int32_t)123456, 2, 1)), "123456");
    CHECK_TEXT("_UNSIGNED _BYTE with -1 digits", taken(qbs__tostr((uint8_t)7, -1, 1)), "7");
    CHECK_INT("an integer with -1 digits: no error", take_error(), 0);
}

void singles() {
    CHECK_TEXT("SINGLE 0", taken(qbs__tostr(0.0f, 0, 0)), "0");
    CHECK_TEXT("SINGLE 0.1", taken(qbs__tostr(0.1f, 0, 0)), "0.1");
    CHECK_TEXT("SINGLE -1.5", taken(qbs__tostr(-1.5f, 0, 0)), "-1.5");
    CHECK_TEXT("SINGLE 1/3", taken(qbs__tostr(1.0f / 3.0f, 0, 0)), "0.3333333");
    CHECK_TEXT("SINGLE 12345678", taken(qbs__tostr(12345678.0f, 0, 0)), "1.234568E+07");
    CHECK_TEXT("SINGLE 1E-20", taken(qbs__tostr(1e-20f, 0, 0)), "1E-20");
    CHECK_TEXT("SINGLE infinity", taken(qbs__tostr(INFINITY, 0, 0)), "INF");
    CHECK_TEXT("SINGLE with 3 digits", taken(qbs__tostr(3.14159f, 3, 1)), "3.14");
    CHECK_TEXT("SINGLE with 1 digit", taken(qbs__tostr(3.14159f, 1, 1)), "3");
    CHECK_TEXT("SINGLE with 0 digits: as 1", taken(qbs__tostr(3.14159f, 0, 1)), "3");
    CHECK_TEXT("SINGLE with 20 digits: as 7", taken(qbs__tostr(1.0f / 3.0f, 20, 1)), "0.3333333");
    CHECK_INT("SINGLE: no error", take_error(), 0);
    CHECK_TEXT("SINGLE with -1 digits", taken(qbs__tostr(3.14159f, -1, 1)), "");
    CHECK_INT("SINGLE with -1 digits: the error", take_error(), 5);
}

void doubles() {
    CHECK_TEXT("DOUBLE 0.1", taken(qbs__tostr(0.1, 0, 0)), "0.1");
    CHECK_TEXT("DOUBLE 1/3", taken(qbs__tostr(1.0 / 3.0, 0, 0)), "0.3333333333333333");
    CHECK_TEXT("DOUBLE 2^53", taken(qbs__tostr(9007199254740992.0, 0, 0)), "9007199254740992");
    CHECK_TEXT("DOUBLE 1E+100", taken(qbs__tostr(1e100, 0, 0)), "1D+100");
    CHECK_TEXT("DOUBLE -2.5E-300", taken(qbs__tostr(-2.5e-300, 0, 0)), "-2.5D-300");
    CHECK_TEXT("DOUBLE minus infinity", taken(qbs__tostr(-(double)INFINITY, 0, 0)), "-INF");
    CHECK_TEXT("DOUBLE with 4 digits", taken(qbs__tostr(2.0 / 3.0, 4, 1)), "0.6667");
    CHECK_TEXT("DOUBLE with 2 digits, an exponent", taken(qbs__tostr(123456.0, 2, 1)), "1.2D+05");
    CHECK_TEXT("DOUBLE with 0 digits: as 1", taken(qbs__tostr(2.0 / 3.0, 0, 1)), "0.7");
    CHECK_TEXT("DOUBLE with 99 digits: as 16", taken(qbs__tostr(1.0 / 3.0, 99, 1)), "0.3333333333333333");
    CHECK_INT("DOUBLE: no error", take_error(), 0);
    CHECK_TEXT("DOUBLE with -5 digits", taken(qbs__tostr(1.0, -5, 1)), "");
    CHECK_INT("DOUBLE with -5 digits: the error", take_error(), 5);
}

void floats() {
    CHECK_TEXT("_FLOAT 0.5", taken(qbs__tostr(0.5L, 0, 0)), "0.5");
    CHECK_TEXT("_FLOAT 1/3", taken(qbs__tostr(1.0L / 3.0L, 0, 0)), "0.3333333333333333333");
    CHECK_TEXT("_FLOAT 1E+1000", taken(qbs__tostr(1e1000L, 0, 0)), "1F+1000");
    CHECK_TEXT("_FLOAT -1E-4000", taken(qbs__tostr(-1e-4000L, 0, 0)), "-1F-4000");
    CHECK_TEXT("_FLOAT with 5 digits", taken(qbs__tostr(1.0L / 7.0L, 5, 1)), "0.14286");
    CHECK_TEXT("_FLOAT with 0 digits: as 1", taken(qbs__tostr(1.0L / 7.0L, 0, 1)), "0.1");
    CHECK_TEXT("_FLOAT with 30 digits: as 19", taken(qbs__tostr(1.0L / 3.0L, 30, 1)), "0.3333333333333333333");
    CHECK_INT("_FLOAT: no error", take_error(), 0);
    CHECK_TEXT("_FLOAT with -1 digits", taken(qbs__tostr(1.0L, -1, 1)), "");
    CHECK_INT("_FLOAT with -1 digits: the error", take_error(), 5);
}

} // namespace qbs_tostr_test

int32_t qbs_tostr_tests() {
    qbs_tostr_test::integers();
    qbs_tostr_test::singles();
    qbs_tostr_test::doubles();
    qbs_tostr_test::floats();
    return libqb_test::finish("qbs_tostr");
}
