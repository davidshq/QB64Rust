// QB64Rust's own test of libqb/internal/c/libqb/src/qb64rust-utf8.cpp: the UTF-8 encoder and the UTF-16 to UTF-8
// conversion that a UTF-8 program's console input goes through (OpenSpec change utf8-input, design D1, D4).

#include <stdint.h>
#include <string>

#include "test.h"
#include "qb64rust-utf8.h"

// The bytes qb64rust_utf8_put writes for one code point, as a string.
static std::string put(uint32_t cp) {
    uint8_t out[4];
    int32_t n = qb64rust_utf8_put(cp, out);
    return std::string((const char *)out, n);
}

// The UTF-8 of UTF-16 units, as a string.
static std::string from16(std::u16string s) {
    std::string out;
    qb64rust_utf16_to_utf8((const uint16_t *)s.data(), (int32_t)s.size(), out);
    return out;
}

// One to four bytes, and the code points that have none.
void test_utf8_put() {
    test_assert(put('a') == "a");
    test_assert(put(0xE9) == "\xC3\xA9");
    test_assert(put(0x6771) == "\xE6\x9D\xB1");
    test_assert(put(0x20AC) == "\xE2\x82\xAC");
    test_assert(put(0x1F600) == "\xF0\x9F\x98\x80");
    test_assert(put(0xD800) == "\xEF\xBF\xBD");
    test_assert(put(0x110000) == "\xEF\xBF\xBD");
}

// What the decoder reads back is what the encoder wrote.
void test_utf8_round_trip() {
    const uint32_t cps[] = {0, 0x7F, 0x80, 0x7FF, 0x800, 0xFFFF, 0x10000, 0x10FFFF};
    for (uint32_t cp : cps) {
        std::string s = put(cp);
        int32_t step = 0;
        test_assert_ints_with_name(s.c_str(), cp, qb64rust_utf8_next((const uint8_t *)s.data(), (int32_t)s.size(), 0, &step));
        test_assert_ints((int32_t)s.size(), step);
    }
}

// A line read from the console: ASCII, an accent, a character outside code page 437, a pair, a surrogate alone,
// and the line end.
void test_utf16_to_utf8() {
    test_assert(from16(u"abc") == "abc");
    test_assert(from16(u"José") == "Jos\xC3\xA9");
    test_assert(from16(u"東") == "\xE6\x9D\xB1");
    test_assert(from16(u"\U0001F600") == "\xF0\x9F\x98\x80");
    test_assert(from16(std::u16string(1, (char16_t)0xD83D) + u"a") == "\xEF\xBF\xBD" "a");
    test_assert(from16(std::u16string(1, (char16_t)0xDE00)) == "\xEF\xBF\xBD");
    test_assert(from16(u"a\r\nb\r") == "a\nb\r");
}

int main() {
    struct unit_test tests[] = {
        {test_utf8_put, "utf8-put"},
        {test_utf8_round_trip, "utf8-round-trip"},
        {test_utf16_to_utf8, "utf16-to-utf8"},
    };

    return run_tests("utf8", tests, sizeof(tests) / sizeof(*tests));
}
