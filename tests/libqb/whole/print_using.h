// Tests of PRINT USING (libqb/internal/c/libqb/src/print-using.cpp): print_using and print_using_single, _double,
// _float, _integer64 and _uinteger64, called as generated code calls them. Each case's text was recorded from
// qb64pe.exe (the parity target, 16f629784e) on 2026-12-10 or 2026-12-21, from the same PRINT USING statement in
// BASIC.

#include "check.h"

#include <cfloat>
#include <limits>
#include <vector>

namespace print_using_test {

using namespace libqb_test;

// One value of a PRINT USING list, of the BASIC type that picks the function generated code calls.
struct item {
    enum kind_t { single_k, double_k, float_k, integer64_k, uinteger64_k, string_k } kind;
    float s;
    double d;
    long double f;
    int64_t i;
    uint64_t u;
    const char *t;
};

item pu_single(float v) {
    item it{item::single_k};
    it.s = v;
    return it;
}
item pu_double(double v) {
    item it{item::double_k};
    it.d = v;
    return it;
}
item pu_float(long double v) {
    item it{item::float_k};
    it.f = v;
    return it;
}
item pu_integer64(int64_t v) {
    item it{item::integer64_k};
    it.i = v;
    return it;
}
item pu_uinteger64(uint64_t v) {
    item it{item::uinteger64_k};
    it.u = v;
    return it;
}
item pu_string(const char *v) {
    item it{item::string_k};
    it.t = v;
    return it;
}

// A format, its values, the text PRINT USING makes of them, and the error it raises (0 for none).
struct pu_case {
    const char *format;
    std::vector<item> items;
    const char *want;
    int32_t error;
};

// The text one PRINT USING statement makes and the error it leaves, called as generated code calls it: the position
// starts at 0, each call returns the next, and the list stops at the first error.
std::string run(const pu_case &c, int32_t &error) {
    qbs *format = string_of(c.format);
    qbs *out = qbs_new(0, 0);
    int32_t pos = 0;
    for (const item &it : c.items) {
        switch (it.kind) {
        case item::single_k:
            pos = print_using_single(format, it.s, pos, out);
            break;
        case item::double_k:
            pos = print_using_double(format, it.d, pos, out);
            break;
        case item::float_k:
            pos = print_using_float(format, it.f, pos, out);
            break;
        case item::integer64_k:
            pos = print_using_integer64(format, it.i, pos, out);
            break;
        case item::uinteger64_k:
            pos = print_using_uinteger64(format, it.u, pos, out);
            break;
        case item::string_k: {
            qbs *s = string_of(it.t);
            pos = print_using(format, pos, out, s);
            qbs_free(s);
            break;
        }
        }
        if (is_error_pending())
            break;
    }
    error = take_error();
    std::string got = text(out);
    qbs_free(out);
    qbs_free(format);
    return got;
}

// Numbers, strings, literal text and a format used again: what PRINT USING prints.
const pu_case output_cases[] = {
    {"###", {pu_integer64(5)}, "  5"},
    {"###", {pu_integer64(-5)}, " -5"},
    {"###", {pu_integer64(12345)}, "%12345"},
    {"##.##", {pu_double(3.14159)}, " 3.14"},
    {"##.##", {pu_double(-0.5)}, "-0.50"},
    {"#.##", {pu_double(9.999)}, "%10.00"},
    {"+###", {pu_integer64(5), pu_integer64(-5)}, "+  5-  5"},
    {"###-", {pu_integer64(-5), pu_integer64(5)}, "  5-  5 "},
    {"###+", {pu_integer64(-5), pu_integer64(5)}, "  5-  5+"},
    {"**###", {pu_integer64(12)}, "***12"},
    {"**#", {pu_integer64(-5)}, "*-5"},
    {"$$###", {pu_integer64(12)}, "  $12"},
    {"$$#.##", {pu_double(-1.5)}, "-$1.50"},
    {"**$##.##", {pu_double(1.5)}, "***$1.50"},
    {"#,###,###", {pu_integer64(1234567)}, "1,234,567"},
    {"###,.##", {pu_double(1234.5)}, "%1,234.50"},
    {"##.##^^^^", {pu_double(12345.678)}, " 1.23D+04"},
    {"##.##^^^^^", {pu_double(1.5e-120)}, " 1.50D-120"},
    {"+.##^^^^", {pu_double(-0.000123)}, "-.12D-03"},
    {"#.#",
     {pu_double(1e300)},
     "%1000000000000000052504760255204420248704468581108159154915854115511802457988908195786371375080447864043704443"
     "832883878176942523235360430575644792184786706982848387200926575803737830233794788090059368953234970799945081119"
     "038967640880074652742780142494579259000000000000000000000000000000000000000000000.0"},
    {".##", {pu_double(0.555)}, ".56"},
    {"###.##", {pu_single(1.005f)}, "  1.00"},
    {"###.##", {pu_single(-123.456f)}, "%-123.46"},
    {"##.###", {pu_float(2.5L)}, " 2.500"},
    {"##.###", {pu_float(-0.0005L)}, "-0.000"},
    {"#####", {pu_uinteger64(18446744073709551615ULL)}, "%18446744073709551615"},
    {"######################", {pu_uinteger64(18446744073709551615ULL)}, "  18446744073709551615"},
    {"######################", {pu_integer64(-9223372036854775807LL)}, "  -9223372036854775807"},
    {"###.##", {pu_double(0)}, "  0.00"},
    {"## ", {pu_double(0.5), pu_double(1.5), pu_double(2.5), pu_double(-0.5)}, " 1  2  3 -1 "},
    {"!", {pu_string("hello")}, "h"},
    {"&", {pu_string("hello")}, "hello"},
    {"&", {pu_string("")}, ""},
    {"\\  \\", {pu_string("hello")}, "hell"},
    {"\\  \\", {pu_string("ab")}, "ab  "},
    {"\\\\", {pu_string("hello")}, "he"},
    {"[&]", {pu_string("x")}, "[x]"},
    {"Value: ### units", {pu_integer64(42)}, "Value:  42 units"},
    {"_#_&##", {pu_integer64(5)}, "#& 5"},
    {"## ", {pu_integer64(1), pu_integer64(2), pu_integer64(3)}, " 1  2  3 "},
    {"& is #;", {pu_string("a"), pu_integer64(1), pu_string("b"), pu_integer64(2)}, "a is 1;b is 2;"},
    {"## & ##.#", {pu_integer64(7), pu_string("z"), pu_double(2.25)}, " 7 z  2.3"},
    {"#.###", {pu_double(0.0005), pu_double(0.0015)}, "0.0010.002"},
    {"##.##", {pu_single(99.995f), pu_double(99.995)}, "%100.00%100.00"},
    {"$##.##", {pu_double(1.5)}, "$ 1.50"},
    {"**$##.##", {pu_double(-1.5)}, "**-$1.50"},
    {"+.##", {pu_double(0.5)}, "+.50"},
    {".##", {pu_double(-0.5)}, "%-.50"},
    {".#", {pu_double(5.5)}, "%5.5"},
    {"#", {pu_double(0.4)}, "0"},
    {"#.#", {pu_double(0.04)}, "0.0"},
    {"#.##", {pu_double(0.001)}, "0.00"},
    {"##.##^^^^", {pu_double(0)}, " 0.00D+00"},
    {"#.#^^^^", {pu_double(9.96)}, "0.1D+02"},
    {"##.##^^^^", {pu_double(99999.9)}, " 1.00D+05"},
    {"#.##^^^^", {pu_double(9.999)}, "0.10D+02"},
    {"#.##^^^^", {pu_double(-1.5)}, "-.15D+01"},
    {"#^^^^", {pu_double(-1)}, "%-1D+00"},
    {".##^^^^", {pu_double(-5)}, "-.5D+01"},
    {"#.#^^^",
     {pu_double(1e100)},
     "%10000000000000000159028911097599180468360808563945281389781327557747838772170381060813469985856815104.0^^^"},
    {"##^^^^", {pu_double(1e-150)}, "% 1D-150"},
    {"+#.#^^^^", {pu_double(0.000001)}, "+1.0D-06"},
    {"##.##^^^^", {pu_float(12345.678L)}, " 1.23F+04"},
    {"#", {pu_float(123456789.125L)}, "%123456789"},
    {"##.##", {pu_float(-2.5L)}, "-2.50"},
    {"##.##", {pu_integer64(99), pu_single(-0.005f)}, "99.00-0.00"},
    {",##", {pu_integer64(5)}, ", 5"},
    {"#.", {pu_double(2.5)}, "3."},
    {"$$,###.##", {pu_double(-1234.5)}, "%-$1,234.50"},
    {"**,###.##", {pu_double(1234.5)}, "*1,234.50"},
    // Recorded on 2026-12-21, for the paths the cases above did not reach.
    {". #", {pu_integer64(5)}, ". 5"},
    {".#^^^^", {pu_double(5)}, " 5D+00"},
    {".##", {pu_integer64(0)}, ".00"},
    {"$$##^^^^", {pu_double(12.5)}, "$ 13D+00"},
    {"###.##^^^^", {pu_integer64(5)}, " 50.00E-01"},
    {"+###^^^^", {pu_integer64(12)}, "+120E-01"},
    {"##.##^^^^", {pu_double(12355)}, " 1.24D+04"},
    {"##.##^^^^", {pu_double(-12355)}, "-1.24D+04"},
    {"**$##^^^^", {pu_double(3)}, "$ 300D-02"},
    {"#.##^^^^", {pu_uinteger64(18446744073709551615ULL)}, "0.18E+20"},
    {"##,##^^^^", {pu_integer64(1234)}, " 1234E+00"},
    {"##.##^^^^-", {pu_single(-0.000125f)}, "12.50E-05-"},
    {"###.#^^^^^", {pu_float(99.96L)}, " 10.0F+001"},
};

// Formats that raise an error, and the text printed before it. In order: the empty format prints the "!" of the
// format before it, which print_using keeps in its static locals.
const pu_case error_cases[] = {
    {"abc", {pu_integer64(5)}, "abc", 5},
    {"###", {pu_string("x")}, "", 13},
    {"!", {pu_integer64(5)}, "", 13},
    {"", {pu_integer64(5)}, "!", 5},
    {"abc", {pu_string("x")}, "abc", 5},
    {"x##", {pu_integer64(5), pu_string("y")}, "x 5x", 13},
    {"##.##^^", {pu_double(5)}, " 5.00^^", 0},
    {"_", {pu_integer64(5)}, "_", 5},
    {"\\ab", {pu_string("x")}, "\\ab", 5},
    {"\\", {pu_string("x")}, "\\", 5},
    {"^^^^", {pu_integer64(5)}, "^^^^", 5},
    {"+", {pu_integer64(5)}, "+", 5},
    // Recorded on 2026-12-21: a format of only a point, and numbers that are not finite.
    {".", {pu_integer64(5)}, ".", 5},
    {"##.##", {pu_single(std::numeric_limits<float>::infinity())}, "", 5},
    {"##.##", {pu_single(std::numeric_limits<float>::quiet_NaN())}, "", 5},
    {"##.##", {pu_double(std::numeric_limits<double>::infinity())}, "", 5},
    {"##.##", {pu_float(std::numeric_limits<long double>::infinity())}, "", 5},
};

void check_cases(const char *group, const pu_case *cases, size_t count) {
    for (size_t n = 0; n < count; n++) {
        const pu_case &c = cases[n];
        int32_t error = 0;
        std::string got = run(c, error);
        std::string name = std::string(group) + " case " + std::to_string(n + 1) + " " + quoted(c.format);
        CHECK_TEXT(name.c_str(), got, c.want);
        CHECK_INT(name.c_str(), error, c.error);
    }
}

// A _FLOAT whose digits passed QB64pe's buffer of 1,024 bytes, which crashed qb64pe.exe: QB64Rust's own values
// (DIVERGENCES-QB64PE.md D-111). Skipped where a long double is no wider than a double, as on macOS on Arm.
void check_huge_float() {
#if LDBL_MAX_10_EXP >= 4932
    const pu_case cases[] = {
        {"#.#^^^^", {pu_float(1e1000L)}, "%0.1F+1001"},
        {"##.##^^^^", {pu_float(-1e4000L)}, "%-1.00F+4000"},
        {"#.#^^^^", {pu_float(LDBL_MAX)}, "%0.1F+4933"},
    };
    check_cases("huge _FLOAT", cases, sizeof(cases) / sizeof(*cases));
    // "#" prints every digit: a % for the field too small, then the 4,933 digits of the largest _FLOAT.
    for (long double v : {LDBL_MAX, -LDBL_MAX}) {
        int32_t error = 0;
        std::string got = run({"#", {pu_float(v)}, "", 0}, error);
        std::string sign = v < 0 ? "-" : "";
        CHECK_INT("huge _FLOAT: \"#\" error", error, 0);
        CHECK_INT("huge _FLOAT: \"#\" length", (int64_t)got.size(), (int64_t)(1 + sign.size() + 4933));
        CHECK_TEXT("huge _FLOAT: \"#\" first digits", got.substr(0, 21 + sign.size()),
                   "%" + sign + "11897314953572317650");
    }
#endif
}

// A call made while an error is pending prints nothing and returns 0, as generated code relies on.
void check_pending_error() {
    qbs *format = string_of("###");
    qbs *out = qbs_new(0, 0);
    error(5);
    CHECK_INT("pending error: position", print_using_double(format, 1.0, 0, out), 0);
    CHECK_INT("pending error: position", print_using_integer64(format, 1, 0, out), 0);
    CHECK_INT("pending error: position", print_using_uinteger64(format, 1, 0, out), 0);
    CHECK_INT("pending error: position", print_using_single(format, 1.0f, 0, out), 0);
    CHECK_INT("pending error: position", print_using_float(format, 1.0L, 0, out), 0);
    qbs *s = string_of("x");
    CHECK_INT("pending error: position", print_using(format, 0, out, s), 0);
    CHECK_TEXT("pending error: text", text(out), "");
    CHECK_INT("pending error: error", take_error(), 5);
    qbs_free(s);
    qbs_free(out);
    qbs_free(format);
}

} // namespace print_using_test

int32_t print_using_tests() {
    using namespace print_using_test;
    check_cases("output", output_cases, sizeof(output_cases) / sizeof(*output_cases));
    check_cases("error", error_cases, sizeof(error_cases) / sizeof(*error_cases));
    check_huge_float();
    check_pending_error();
    return libqb_test::finish("print_using");
}
