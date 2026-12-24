// Tests of STR$ (libqb/internal/c/libqb/src/qbs_str.cpp): qbs_str for each type, as generated code calls it and as
// PRINT uses it. The values follow from the code's own rules and were confirmed by a run before its static variables
// became locals.

#include "check.h"

#include <cmath>
#include <string>

namespace qbs_str_test {
using namespace libqb_test;

void integers() {
    CHECK_TEXT("_INTEGER64", text(qbs_str((int64_t)-9007199254740993LL)), "-9007199254740993");
    CHECK_TEXT("_UNSIGNED _INTEGER64", text(qbs_str((uint64_t)18446744073709551615ULL)), " 18446744073709551615");
    CHECK_TEXT("LONG", text(qbs_str((int32_t)-70000)), "-70000");
    CHECK_TEXT("_UNSIGNED LONG", text(qbs_str((uint32_t)4294967295U)), " 4294967295");
    CHECK_TEXT("INTEGER", text(qbs_str((int16_t)12)), " 12");
    CHECK_TEXT("_UNSIGNED INTEGER", text(qbs_str((uint16_t)65535)), " 65535");
    CHECK_TEXT("_BYTE", text(qbs_str((int8_t)-128)), "-128");
    CHECK_TEXT("_UNSIGNED _BYTE", text(qbs_str((uint8_t)200)), " 200");
}

void singles() {
    struct Case {
        float value;
        const char *want;
    };
    const Case cases[] = {
        {0.0f, " 0"},           {1.0f, " 1"},           {-1.5f, "-1.5"},         {0.5f, " .5"},
        {-0.25f, "-.25"},       {123456.0f, " 123456"}, {1234567.0f, " 1234567"}, {12345678.0f, " 1.234568E+07"},
        {0.1f, " .1"},          {0.0000001f, " .0000001"}, {1.25e-7f, " 1.25E-07"}, {1e10f, " 1E+10"},
        {-3.4028235e38f, "-3.402823E+38"}, {1.5e-30f, " 1.5E-30"}, {3.14159274f, " 3.141593"},
    };
    for (const Case &c : cases)
        CHECK_TEXT("SINGLE", text(qbs_str(c.value)), c.want);
}

void doubles() {
    struct Case {
        double value;
        const char *want;
    };
    const Case cases[] = {
        {0.0, " 0"},          {1.0, " 1"},         {-2.5, "-2.5"},          {0.125, " .125"},
        {0.1, " .1"},         {1e15, " 1000000000000000"}, {1e16, " 1D+16"}, {-1.5e100, "-1.5D+100"},
        {2.5e-9, " .0000000025"}, {2.5e-20, " 2.5D-20"}, {1.5e-200, " 1.5D-200"}, {1.0 / 3.0, " .3333333333333333"},
        {123456789.125, " 123456789.125"}, {1.7976931348623157e308, " 1.797693134862316D+308"},
        {0.3 - 0.1, " .2"}, {2.0 / 3.0, " .6666666666666666"},
    };
    for (const Case &c : cases)
        CHECK_TEXT("DOUBLE", text(qbs_str(c.value)), c.want);
    CHECK_TEXT("_FLOAT", text(qbs_str((long double)0.75L)), " .75");
}

// An infinity or a NaN is the word and its sign alone (DIVERGENCES-QB64PE.md D-010). A long number goes first each
// time: QB64pe's text then went on with the remains of that number, as the measured " INF<NUL>...D<NUL>..." did.
void nonfinite() {
    const double inf = INFINITY;
    const double nan = std::nan("");
    struct Case {
        double value;
        const char *want;
    };
    const Case cases[] = {{inf, " INF"}, {-inf, "-INF"}, {nan, " NAN"}, {-nan, "-NAN"}};
    for (const Case &c : cases) {
        text(qbs_str(-1.797693134862315e308));
        CHECK_TEXT("DOUBLE", text(qbs_str(c.value)), c.want);
        text(qbs_str(-3.402823e38f));
        CHECK_TEXT("SINGLE", text(qbs_str((float)c.value)), c.want);
        text(qbs_str(-1.797693134862315e308));
        CHECK_TEXT("_FLOAT", text(qbs_str((long double)c.value)), c.want);
    }
    CHECK_TEXT("a _FLOAT beyond DOUBLE's range", text(qbs_str(1e400L)), " INF");
}

} // namespace qbs_str_test

int32_t qbs_str_tests() {
    qbs_str_test::integers();
    qbs_str_test::singles();
    qbs_str_test::doubles();
    qbs_str_test::nonfinite();
    return libqb_test::finish("qbs_str");
}
