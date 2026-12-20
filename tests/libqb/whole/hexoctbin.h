// Tests of HEX$, OCT$ and _BIN$ (libqb/internal/c/libqb/src/hexoctbin.cpp), called as generated code calls them: with
// the width of the argument's type for a negative number, and through the _float forms for SINGLE, DOUBLE and _FLOAT.
// The values follow from the code's own rules and were confirmed by a run before its static variables became locals.

#include "check.h"

#include <string>

namespace hexoctbin_test {
using namespace libqb_test;

// One call: its text, and the error it left as "!<number>" after it.
inline std::string result(qbs *s) {
    std::string t = text(s);
    int32_t e = take_error();
    return e ? t + "!" + std::to_string(e) : t;
}

void integers() {
    CHECK_TEXT("HEX$(0)", result(func_hex(0, 4)), "0");
    CHECK_TEXT("HEX$(1)", result(func_hex(1, 4)), "1");
    CHECK_TEXT("HEX$(255)", result(func_hex(255, 4)), "FF");
    CHECK_TEXT("HEX$(40000&)", result(func_hex(40000, 8)), "9C40");
    CHECK_TEXT("HEX$(-1%)", result(func_hex(-1, 4)), "FFFF");
    CHECK_TEXT("HEX$(-1&)", result(func_hex(-1, 8)), "FFFFFFFF");
    CHECK_TEXT("HEX$(-1) as a byte", result(func_hex(-1, 2)), "FF");
    CHECK_TEXT("HEX$(-32768%)", result(func_hex(-32768, 4)), "8000");
    // Does not fit the width given: the next of 4, 8 and 16 digits.
    CHECK_TEXT("HEX$(-200) in 2 digits", result(func_hex(-200, 2)), "FF38");
    CHECK_TEXT("HEX$(-32769) in 4 digits", result(func_hex(-32769, 4)), "FFFF7FFF");
    CHECK_TEXT("HEX$(-2147483649) in 8 digits", result(func_hex(-2147483649LL, 8)), "FFFFFFFF7FFFFFFF");
    CHECK_TEXT("HEX$ of the smallest _INTEGER64", result(func_hex(INT64_MIN, 16)), "8000000000000000");
    CHECK_TEXT("HEX$ of the largest _INTEGER64", result(func_hex(INT64_MAX, 16)), "7FFFFFFFFFFFFFFF");

    CHECK_TEXT("OCT$(0)", result(func_oct(0, 16)), "0");
    CHECK_TEXT("OCT$(7)", result(func_oct(7, 16)), "7");
    CHECK_TEXT("OCT$(8)", result(func_oct(8, 16)), "10");
    CHECK_TEXT("OCT$(511)", result(func_oct(511, 16)), "777");
    CHECK_TEXT("OCT$(-1%)", result(func_oct(-1, 16)), "177777");
    CHECK_TEXT("OCT$(-1&)", result(func_oct(-1, 32)), "37777777777");
    CHECK_TEXT("OCT$(-1) in 64 bits", result(func_oct(-1, 64)), "1777777777777777777777");
    CHECK_TEXT("OCT$(-200) in 8 bits", result(func_oct(-200, 8)), "177470");
    CHECK_TEXT("OCT$(-32769) in 16 bits", result(func_oct(-32769, 16)), "37777677777");
    CHECK_TEXT("OCT$ of the smallest _INTEGER64", result(func_oct(INT64_MIN, 32)), "1000000000000000000000");

    CHECK_TEXT("_BIN$(0)", result(func__bin(0, 16)), "0");
    CHECK_TEXT("_BIN$(5)", result(func__bin(5, 16)), "101");
    CHECK_TEXT("_BIN$(256)", result(func__bin(256, 16)), "100000000");
    CHECK_TEXT("_BIN$(-1) in 8 bits", result(func__bin(-1, 8)), "11111111");
    CHECK_TEXT("_BIN$(-2%)", result(func__bin(-2, 16)), "1111111111111110");
    CHECK_TEXT("_BIN$(-200) in 8 bits", result(func__bin(-200, 8)), "1111111100111000");
    CHECK_TEXT("_BIN$(-32769) in 16 bits", result(func__bin(-32769, 16)), "11111111111111110111111111111111");
    CHECK_TEXT("_BIN$ of the smallest _INTEGER64", result(func__bin(INT64_MIN, 32)), "1" + std::string(63, '0'));
}

void floats() {
    struct Case {
        const char *name;
        long double value;
        const char *hex, *oct, *bin;
    };
    const Case cases[] = {
        {"0", 0, "0", "0", "0"},
        {"2.5, rounded to even", 2.5L, "2", "2", "10"},
        {"3.5, rounded to even", 3.5L, "4", "4", "100"},
        {"-1", -1, "FFFFFFFF", "37777777777", "11111111111111111111111111111111"},
        {"-2.5", -2.5L, "FFFFFFFE", "37777777776", "11111111111111111111111111111110"},
        {"4294967296", 4294967296.0L, "100000000", "40000000000", "100000000000000000000000000000000"},
        {"too large", 1e19L, "!6", "!6", "!6"},
        {"too small", -1e19L, "!6", "!6", "!6"},
        {"1 after an overflow", 1, "1", "1", "1"},
    };
    for (const Case &c : cases) {
        std::string name = c.name;
        CHECK_TEXT(("HEX$ " + name).c_str(), result(func_hex_float(c.value)), c.hex);
        CHECK_TEXT(("OCT$ " + name).c_str(), result(func_oct_float(c.value)), c.oct);
        CHECK_TEXT(("_BIN$ " + name).c_str(), result(func__bin_float(c.value)), c.bin);
    }
}

} // namespace hexoctbin_test

int32_t hexoctbin_tests() {
    hexoctbin_test::integers();
    hexoctbin_test::floats();
    return libqb_test::finish("hexoctbin");
}
