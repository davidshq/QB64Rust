// Tests of INPUT (libqb/internal/c/libqb/src/input.cpp): qbs_input, called as generated code calls it, for every
// kind of variable, from the console's standard input (a file) and from typed keys on text and graphics images; and
// hexoct2uint64, which reads INPUT's &H, &O and &B numbers. Every value was recorded from qb64pe.exe (the parity
// target, 16f629784e) on 2026-12-12, by the same calls in a header built with it, except the lines marked as
// QB64Rust's own, and WINDOWS_OR's second values: a number that ends in its E, such as 1e, which Windows' sscanf does
// not read and Linux's reads as 1.

#include "check.h"

#include "graphics.h"
#include "keyboard.h"

#include <cstdio>
#include <cstring>
#include <string>

// The INPUT statement's variables, which generated code fills before it calls qbs_input (libqb.cpp holds them).
extern void *qbs_input_variableoffsets[257];
extern int32 qbs_input_variabletypes[257];
void qbs_input(int32 numvariables, uint8 newline);
int32 hexoct2uint64(qbs *h);
extern uint64 hexoct2uint64_value;
extern uint32 rnd_seed; // RND's seed (libqb.cpp)
int32 func__dest();
void sub__dest(int32 i);
int32 func__source();
void sub__source(int32 i);
void sub__keyclear(int32 buf, int32 passed);

namespace input_help {

// The kinds of variable, as generated code writes their types: the size in bits, ISFLOAT, ISUNSIGNED, ISSTRING;
// LINE INPUT adds 512 to a string's type.
const int32_t K_BYTE = 8, K_UBYTE = 8 + ISUNSIGNED, K_INTEGER = 16, K_UINTEGER = 16 + ISUNSIGNED, K_LONG = 32,
              K_ULONG = 32 + ISUNSIGNED, K_INT64 = 64, K_UINT64 = 64 + ISUNSIGNED, K_SINGLE = 32 + ISFLOAT,
              K_DOUBLE = 64 + ISFLOAT, K_FLOAT = 256 + ISFLOAT, K_STRING = ISSTRING, K_LINE = ISSTRING + 512;
// A fixed-length string of 4 is a STRING whose qbs is fixed; the tests mark it with this type of their own.
const int32_t K_FIXED4 = -4;

// The file the tests give INPUT as its standard input; removed at the end.
inline const char *stdin_file() {
    return "libqb_input_test.txt";
}

// The storage of each variable.
alignas(16) uint8_t store[3][16];
qbs *strings[3];
qbs *fixed[3];
uint8_t fixed_chr[3][4];

// Points INPUT's variable n (1 to 3) at storage of the given kind, cleared to 0x55 bytes so that a value INPUT
// leaves alone shows.
inline void set_variable(int n, int32_t kind) {
    memset(store[n - 1], 0x55, 16);
    if (!strings[n - 1])
        strings[n - 1] = qbs_new(0, 0);
    if (!fixed[n - 1])
        fixed[n - 1] = qbs_new_fixed(fixed_chr[n - 1], 4, 0);
    qbs_set(strings[n - 1], qbs_new_txt("old"));
    memcpy(fixed_chr[n - 1], "oldx", 4);
    if (kind == K_FIXED4) {
        qbs_input_variabletypes[n] = ISSTRING;
        qbs_input_variableoffsets[n] = fixed[n - 1];
    } else if (kind & ISSTRING) {
        qbs_input_variabletypes[n] = kind;
        qbs_input_variableoffsets[n] = strings[n - 1];
    } else {
        qbs_input_variabletypes[n] = kind;
        qbs_input_variableoffsets[n] = store[n - 1];
    }
}

// The value of variable n of the given kind, as text: a number in decimal (a float also as its bytes in hex), a
// string in quotes.
inline std::string value_of(int n, int32_t kind) {
    char b[96];
    const uint8_t *p = store[n - 1];
    if (kind == K_FIXED4)
        return "\"" + std::string((const char *)fixed_chr[n - 1], 4) + "\"";
    if (kind & ISSTRING)
        return "\"" + std::string((const char *)strings[n - 1]->chr, strings[n - 1]->len) + "\"";
    if (kind & ISFLOAT) {
        int bytes = (kind & 511) == 256 ? 10 : (kind & 511) / 8;
        double d = bytes == 4 ? (double)*(const float *)p : bytes == 8 ? *(const double *)p : (double)*(const long double *)p;
        int k = snprintf(b, sizeof b, "%.17g/", d);
        for (int i = bytes - 1; i >= 0; i--)
            k += snprintf(b + k, sizeof b - k, "%02X", p[i]);
        return b;
    }
    int bits = kind & 511;
    uint64_t u = 0;
    memcpy(&u, p, bits / 8);
    if (kind & ISUNSIGNED) {
        snprintf(b, sizeof b, "%llu", (unsigned long long)u);
    } else {
        int64_t s = (int64_t)(u << (64 - bits)) >> (64 - bits);
        snprintf(b, sizeof b, "%lld", (long long)s);
    }
    return b;
}

// Makes text, then three lines of n values of 7 (one for each variable), the standard input; INPUT reads it as it
// reads a file or a pipe. A line INPUT rejects is asked for again, so the lines of 7 show how often that happened.
inline void feed(const std::string &text, int n) {
    FILE *f = fopen(stdin_file(), "wb");
    fwrite(text.data(), 1, text.size(), f);
    std::string spare = "7";
    for (int i = 1; i < n; i++)
        spare += ",7";
    for (int i = 0; i < 3; i++)
        fputs((spare + "\n").c_str(), f);
    fclose(f);
    freopen(stdin_file(), "rb", stdin);
}

// How many of the three lines of "7" INPUT left unread.
inline int lines_left() {
    int n = 0, c;
    while ((c = fgetc(stdin)) != EOF)
        if (c == '\n')
            n++;
    return n;
}

// INPUT of variables of the given kinds (one to three, 0 for none) from the console, given text as its standard
// input: the error, the values and the lines of "7" left.
inline std::string input_console(const std::string &text, int32_t k1, int32_t k2 = 0, int32_t k3 = 0) {
    int32_t kinds[3] = {k1, k2, k3};
    int n = 0;
    for (int i = 0; i < 3; i++)
        if (kinds[i])
            set_variable(++n, kinds[i]);
    feed(text, n);
    qbs_input(n, 1);
    std::string out = "e" + std::to_string(libqb_test::take_error());
    for (int i = 1; i <= n; i++)
        out += " " + value_of(i, kinds[i - 1]);
    return out + " left" + std::to_string(lines_left());
}

// INPUT as input_console does, but with text alone as the standard input (no spare lines): the error and the values.
inline std::string input_raw(const std::string &text, int32_t k1, int32_t k2 = 0) {
    int32_t kinds[2] = {k1, k2};
    int n = k2 ? 2 : 1;
    for (int i = 0; i < n; i++)
        set_variable(i + 1, kinds[i]);
    FILE *f = fopen(stdin_file(), "wb");
    fwrite(text.data(), 1, text.size(), f);
    fclose(f);
    freopen(stdin_file(), "rb", stdin);
    qbs_input(n, 1);
    std::string out = "e" + std::to_string(libqb_test::take_error());
    for (int i = 1; i <= n; i++)
        out += " " + value_of(i, kinds[i - 1]);
    return out;
}

// Presses the keys of text, as a typist would (a byte each; 0 followed by a byte is an extended key).
inline void press(const std::string &text) {
    for (size_t i = 0; i < text.size(); i++) {
        uint32_t k = (uint8_t)text[i];
        if (k == 0 && i + 1 < text.size())
            k = (uint32_t)(uint8_t)text[++i] << 8;
        keyboard_keydown(k);
        keyboard_keyup(k);
    }
}

// Row y (from 1) of the text image the page is, without trailing spaces.
inline std::string text_row(int y) {
    std::string s;
    if (!write_page->text)
        return s;
    uint8_t *p = write_page->offset + (y - 1) * write_page->width * 2;
    for (int x = 0; x < write_page->width; x++)
        s += (char)p[x * 2];
    while (!s.empty() && s.back() == ' ')
        s.pop_back();
    return s;
}

// INPUT of one variable of the given kind on a new image of the given mode (0 text, 13, 256 or 32), typing keys: the
// error, the value, the cursor's column after it, and the first two rows if it is a text image.
// The keyboard buffer holds 15 keys, so keys has at most 15; the cursor starts at column start_x of row 1.
inline std::string input_keys(int32_t mode, const std::string &keys, int32_t kind, uint8_t newline = 1,
                              int32_t start_x = 1) {
    int32_t old_dest = func__dest(), old_source = func__source();
    int32_t h = mode == 0 ? func__newimage(80, 25, 0, 1) : func__newimage(320, 200, mode, 1);
    sub__dest(h);
    sub__keyclear(0, 0);
    set_variable(1, kind);
    write_page->cursor_x = start_x;
    press(keys);
    qbs_input(1, newline);
    std::string out = "e" + std::to_string(libqb_test::take_error()) + " " + value_of(1, kind);
    out += " x" + std::to_string(write_page->cursor_x) + " y" + std::to_string(write_page->cursor_y);
    if (write_page->text)
        out += " [" + text_row(1) + "|" + text_row(2) + "]";
    sub__dest(old_dest);
    sub__source(old_source);
    sub__freeimage(h, 1);
    return out;
}

// hexoct2uint64 of text: its result and the value it found.
inline std::string hexoct(const std::string &text) {
    qbs *s = qbs_new_txt_len(text.data(), (int32_t)text.size());
    int32_t r = hexoct2uint64(s);
    return std::to_string(r) + " " + std::to_string((unsigned long long)hexoct2uint64_value);
}

} // namespace input_help
using namespace input_help;

namespace input_test {

using namespace libqb_test;

void check_byte() {
    // INPUT of one BYTE from the console's standard input (each line ends with a newline).
    CHECK_TEXT("BYTE '0'", input_console("0\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE '1'", input_console("1\n", K_BYTE), "e0 1 left3");
    CHECK_TEXT("BYTE '-1'", input_console("-1\n", K_BYTE), "e0 -1 left3");
    CHECK_TEXT("BYTE '+5'", input_console("+5\n", K_BYTE), "e0 5 left3");
    CHECK_TEXT("BYTE '--5'", input_console("--5\n", K_BYTE), "e0 -5 left3");
    CHECK_TEXT("BYTE '-+5'", input_console("-+5\n", K_BYTE), "e0 -5 left3");
    CHECK_TEXT("BYTE '127'", input_console("127\n", K_BYTE), "e0 127 left3");
    CHECK_TEXT("BYTE '128'", input_console("128\n", K_BYTE), "e0 12 left3");
    CHECK_TEXT("BYTE '-128'", input_console("-128\n", K_BYTE), "e0 -128 left3");
    CHECK_TEXT("BYTE '-129'", input_console("-129\n", K_BYTE), "e0 -12 left3");
    CHECK_TEXT("BYTE '255'", input_console("255\n", K_BYTE), "e0 25 left3");
    CHECK_TEXT("BYTE '256'", input_console("256\n", K_BYTE), "e0 25 left3");
    CHECK_TEXT("BYTE '32767'", input_console("32767\n", K_BYTE), "e0 32 left3");
    CHECK_TEXT("BYTE '32768'", input_console("32768\n", K_BYTE), "e0 32 left3");
    CHECK_TEXT("BYTE '-32768'", input_console("-32768\n", K_BYTE), "e0 -32 left3");
    CHECK_TEXT("BYTE '-32769'", input_console("-32769\n", K_BYTE), "e0 -32 left3");
    CHECK_TEXT("BYTE '65535'", input_console("65535\n", K_BYTE), "e0 65 left3");
    CHECK_TEXT("BYTE '65536'", input_console("65536\n", K_BYTE), "e0 65 left3");
    CHECK_TEXT("BYTE '2147483647'", input_console("2147483647\n", K_BYTE), "e0 21 left3");
    CHECK_TEXT("BYTE '2147483648'", input_console("2147483648\n", K_BYTE), "e0 21 left3");
    CHECK_TEXT("BYTE '-2147483648'", input_console("-2147483648\n", K_BYTE), "e0 -21 left3");
    CHECK_TEXT("BYTE '-2147483649'", input_console("-2147483649\n", K_BYTE), "e0 -21 left3");
    CHECK_TEXT("BYTE '4294967295'", input_console("4294967295\n", K_BYTE), "e0 42 left3");
    CHECK_TEXT("BYTE '4294967296'", input_console("4294967296\n", K_BYTE), "e0 42 left3");
    CHECK_TEXT("BYTE '9223372036854775807'", input_console("9223372036854775807\n", K_BYTE), "e0 92 left3");
    CHECK_TEXT("BYTE '9223372036854775808'", input_console("9223372036854775808\n", K_BYTE), "e0 92 left3");
    CHECK_TEXT("BYTE '-9223372036854775808'", input_console("-9223372036854775808\n", K_BYTE), "e0 -92 left3");
    CHECK_TEXT("BYTE '-9223372036854775809'", input_console("-9223372036854775809\n", K_BYTE), "e0 -92 left3");
    CHECK_TEXT("BYTE '18446744073709551615'", input_console("18446744073709551615\n", K_BYTE), "e0 18 left3");
    CHECK_TEXT("BYTE '18446744073709551616'", input_console("18446744073709551616\n", K_BYTE), "e0 18 left3");
    CHECK_TEXT("BYTE '1.5'", input_console("1.5\n", K_BYTE), "e0 15 left3");
    CHECK_TEXT("BYTE '-2.5'", input_console("-2.5\n", K_BYTE), "e0 -25 left3");
    CHECK_TEXT("BYTE '1e3'", input_console("1e3\n", K_BYTE), "e0 13 left3");
    CHECK_TEXT("BYTE '1E2'", input_console("1E2\n", K_BYTE), "e0 12 left3");
    CHECK_TEXT("BYTE '1d2'", input_console("1d2\n", K_BYTE), "e0 12 left3");
    CHECK_TEXT("BYTE '1.5e'", input_console("1.5e\n", K_BYTE), "e0 15 left3");
    CHECK_TEXT("BYTE '&H7F'", input_console("&H7F\n", K_BYTE), "e0 127 left3");
    CHECK_TEXT("BYTE '&HFF'", input_console("&HFF\n", K_BYTE), "e0 -1 left3");
    CHECK_TEXT("BYTE '&H8000'", input_console("&H8000\n", K_BYTE), "e0 -128 left3");
    CHECK_TEXT("BYTE '&HFFFF'", input_console("&HFFFF\n", K_BYTE), "e0 -1 left3");
    CHECK_TEXT("BYTE '&HFFFFFFFF'", input_console("&HFFFFFFFF\n", K_BYTE), "e0 -1 left3");
    CHECK_TEXT("BYTE '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_BYTE), "e0 -1 left3");
    CHECK_TEXT("BYTE '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_BYTE), "e0 31 left3");
    CHECK_TEXT("BYTE '&O777'", input_console("&O777\n", K_BYTE), "e0 63 left3");
    CHECK_TEXT("BYTE '&B101'", input_console("&B101\n", K_BYTE), "e0 5 left3");
    CHECK_TEXT("BYTE '&HG'", input_console("&HG\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE '&'", input_console("&\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE 'abc'", input_console("abc\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE ''", input_console("\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE ' 12 '", input_console(" 12 \n", K_BYTE), "e0 12 left3");
    CHECK_TEXT("BYTE '1 2'", input_console("1 2\n", K_BYTE), "e0 12 left3");
    CHECK_TEXT("BYTE '12abc'", input_console("12abc\n", K_BYTE), "e0 12 left3");
    CHECK_TEXT("BYTE '.5'", input_console(".5\n", K_BYTE), "e0 5 left3");
    CHECK_TEXT("BYTE '00042'", input_console("00042\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE '-0'", input_console("-0\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE '&H00FF'", input_console("&H00FF\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE '&O0001'", input_console("&O0001\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE '&O377'", input_console("&O377\n", K_BYTE), "e0 -1 left3");
    CHECK_TEXT("BYTE '&B000000001'", input_console("&B000000001\n", K_BYTE), "e0 0 left3");
    CHECK_TEXT("BYTE '&B11111111'", input_console("&B11111111\n", K_BYTE), "e0 -1 left3");
}

void check_ubyte() {
    // INPUT of one UBYTE from the console's standard input (each line ends with a newline).
    CHECK_TEXT("UBYTE '0'", input_console("0\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE '1'", input_console("1\n", K_UBYTE), "e0 1 left3");
    CHECK_TEXT("UBYTE '-1'", input_console("-1\n", K_UBYTE), "e0 1 left3");
    CHECK_TEXT("UBYTE '+5'", input_console("+5\n", K_UBYTE), "e0 5 left3");
    CHECK_TEXT("UBYTE '--5'", input_console("--5\n", K_UBYTE), "e0 5 left3");
    CHECK_TEXT("UBYTE '-+5'", input_console("-+5\n", K_UBYTE), "e0 5 left3");
    CHECK_TEXT("UBYTE '127'", input_console("127\n", K_UBYTE), "e0 127 left3");
    CHECK_TEXT("UBYTE '128'", input_console("128\n", K_UBYTE), "e0 128 left3");
    CHECK_TEXT("UBYTE '-128'", input_console("-128\n", K_UBYTE), "e0 128 left3");
    CHECK_TEXT("UBYTE '-129'", input_console("-129\n", K_UBYTE), "e0 129 left3");
    CHECK_TEXT("UBYTE '255'", input_console("255\n", K_UBYTE), "e0 255 left3");
    CHECK_TEXT("UBYTE '256'", input_console("256\n", K_UBYTE), "e0 25 left3");
    CHECK_TEXT("UBYTE '32767'", input_console("32767\n", K_UBYTE), "e0 32 left3");
    CHECK_TEXT("UBYTE '32768'", input_console("32768\n", K_UBYTE), "e0 32 left3");
    CHECK_TEXT("UBYTE '-32768'", input_console("-32768\n", K_UBYTE), "e0 32 left3");
    CHECK_TEXT("UBYTE '-32769'", input_console("-32769\n", K_UBYTE), "e0 32 left3");
    CHECK_TEXT("UBYTE '65535'", input_console("65535\n", K_UBYTE), "e0 65 left3");
    CHECK_TEXT("UBYTE '65536'", input_console("65536\n", K_UBYTE), "e0 65 left3");
    CHECK_TEXT("UBYTE '2147483647'", input_console("2147483647\n", K_UBYTE), "e0 214 left3");
    CHECK_TEXT("UBYTE '2147483648'", input_console("2147483648\n", K_UBYTE), "e0 214 left3");
    CHECK_TEXT("UBYTE '-2147483648'", input_console("-2147483648\n", K_UBYTE), "e0 214 left3");
    CHECK_TEXT("UBYTE '-2147483649'", input_console("-2147483649\n", K_UBYTE), "e0 214 left3");
    CHECK_TEXT("UBYTE '4294967295'", input_console("4294967295\n", K_UBYTE), "e0 42 left3");
    CHECK_TEXT("UBYTE '4294967296'", input_console("4294967296\n", K_UBYTE), "e0 42 left3");
    CHECK_TEXT("UBYTE '9223372036854775807'", input_console("9223372036854775807\n", K_UBYTE), "e0 92 left3");
    CHECK_TEXT("UBYTE '9223372036854775808'", input_console("9223372036854775808\n", K_UBYTE), "e0 92 left3");
    CHECK_TEXT("UBYTE '-9223372036854775808'", input_console("-9223372036854775808\n", K_UBYTE), "e0 92 left3");
    CHECK_TEXT("UBYTE '-9223372036854775809'", input_console("-9223372036854775809\n", K_UBYTE), "e0 92 left3");
    CHECK_TEXT("UBYTE '18446744073709551615'", input_console("18446744073709551615\n", K_UBYTE), "e0 184 left3");
    CHECK_TEXT("UBYTE '18446744073709551616'", input_console("18446744073709551616\n", K_UBYTE), "e0 184 left3");
    CHECK_TEXT("UBYTE '1.5'", input_console("1.5\n", K_UBYTE), "e0 15 left3");
    CHECK_TEXT("UBYTE '-2.5'", input_console("-2.5\n", K_UBYTE), "e0 25 left3");
    CHECK_TEXT("UBYTE '1e3'", input_console("1e3\n", K_UBYTE), "e0 13 left3");
    CHECK_TEXT("UBYTE '1E2'", input_console("1E2\n", K_UBYTE), "e0 12 left3");
    CHECK_TEXT("UBYTE '1d2'", input_console("1d2\n", K_UBYTE), "e0 12 left3");
    CHECK_TEXT("UBYTE '1.5e'", input_console("1.5e\n", K_UBYTE), "e0 15 left3");
    CHECK_TEXT("UBYTE '&H7F'", input_console("&H7F\n", K_UBYTE), "e0 127 left3");
    CHECK_TEXT("UBYTE '&HFF'", input_console("&HFF\n", K_UBYTE), "e0 255 left3");
    CHECK_TEXT("UBYTE '&H8000'", input_console("&H8000\n", K_UBYTE), "e0 128 left3");
    CHECK_TEXT("UBYTE '&HFFFF'", input_console("&HFFFF\n", K_UBYTE), "e0 255 left3");
    CHECK_TEXT("UBYTE '&HFFFFFFFF'", input_console("&HFFFFFFFF\n", K_UBYTE), "e0 255 left3");
    CHECK_TEXT("UBYTE '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_UBYTE), "e0 255 left3");
    CHECK_TEXT("UBYTE '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_UBYTE), "e0 31 left3");
    CHECK_TEXT("UBYTE '&O777'", input_console("&O777\n", K_UBYTE), "e0 63 left3");
    CHECK_TEXT("UBYTE '&B101'", input_console("&B101\n", K_UBYTE), "e0 5 left3");
    CHECK_TEXT("UBYTE '&HG'", input_console("&HG\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE '&'", input_console("&\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE 'abc'", input_console("abc\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE ''", input_console("\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE ' 12 '", input_console(" 12 \n", K_UBYTE), "e0 12 left3");
    CHECK_TEXT("UBYTE '1 2'", input_console("1 2\n", K_UBYTE), "e0 12 left3");
    CHECK_TEXT("UBYTE '12abc'", input_console("12abc\n", K_UBYTE), "e0 12 left3");
    CHECK_TEXT("UBYTE '.5'", input_console(".5\n", K_UBYTE), "e0 5 left3");
    CHECK_TEXT("UBYTE '00042'", input_console("00042\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE '-0'", input_console("-0\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE '&H00FF'", input_console("&H00FF\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE '&O0001'", input_console("&O0001\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE '&O377'", input_console("&O377\n", K_UBYTE), "e0 255 left3");
    CHECK_TEXT("UBYTE '&B000000001'", input_console("&B000000001\n", K_UBYTE), "e0 0 left3");
    CHECK_TEXT("UBYTE '&B11111111'", input_console("&B11111111\n", K_UBYTE), "e0 255 left3");
}

void check_integer() {
    // INPUT of one INTEGER from the console's standard input (each line ends with a newline).
    CHECK_TEXT("INTEGER '0'", input_console("0\n", K_INTEGER), "e0 0 left3");
    CHECK_TEXT("INTEGER '1'", input_console("1\n", K_INTEGER), "e0 1 left3");
    CHECK_TEXT("INTEGER '-1'", input_console("-1\n", K_INTEGER), "e0 -1 left3");
    CHECK_TEXT("INTEGER '+5'", input_console("+5\n", K_INTEGER), "e0 5 left3");
    CHECK_TEXT("INTEGER '--5'", input_console("--5\n", K_INTEGER), "e0 -5 left3");
    CHECK_TEXT("INTEGER '-+5'", input_console("-+5\n", K_INTEGER), "e0 -5 left3");
    CHECK_TEXT("INTEGER '127'", input_console("127\n", K_INTEGER), "e0 127 left3");
    CHECK_TEXT("INTEGER '128'", input_console("128\n", K_INTEGER), "e0 128 left3");
    CHECK_TEXT("INTEGER '-128'", input_console("-128\n", K_INTEGER), "e0 -128 left3");
    CHECK_TEXT("INTEGER '-129'", input_console("-129\n", K_INTEGER), "e0 -129 left3");
    CHECK_TEXT("INTEGER '255'", input_console("255\n", K_INTEGER), "e0 255 left3");
    CHECK_TEXT("INTEGER '256'", input_console("256\n", K_INTEGER), "e0 256 left3");
    CHECK_TEXT("INTEGER '32767'", input_console("32767\n", K_INTEGER), "e0 32767 left3");
    CHECK_TEXT("INTEGER '32768'", input_console("32768\n", K_INTEGER), "e0 3276 left3");
    CHECK_TEXT("INTEGER '-32768'", input_console("-32768\n", K_INTEGER), "e0 -32768 left3");
    CHECK_TEXT("INTEGER '-32769'", input_console("-32769\n", K_INTEGER), "e0 -3276 left3");
    CHECK_TEXT("INTEGER '65535'", input_console("65535\n", K_INTEGER), "e0 6553 left3");
    CHECK_TEXT("INTEGER '65536'", input_console("65536\n", K_INTEGER), "e0 6553 left3");
    CHECK_TEXT("INTEGER '2147483647'", input_console("2147483647\n", K_INTEGER), "e0 21474 left3");
    CHECK_TEXT("INTEGER '2147483648'", input_console("2147483648\n", K_INTEGER), "e0 21474 left3");
    CHECK_TEXT("INTEGER '-2147483648'", input_console("-2147483648\n", K_INTEGER), "e0 -21474 left3");
    CHECK_TEXT("INTEGER '-2147483649'", input_console("-2147483649\n", K_INTEGER), "e0 -21474 left3");
    CHECK_TEXT("INTEGER '4294967295'", input_console("4294967295\n", K_INTEGER), "e0 4294 left3");
    CHECK_TEXT("INTEGER '4294967296'", input_console("4294967296\n", K_INTEGER), "e0 4294 left3");
    CHECK_TEXT("INTEGER '9223372036854775807'", input_console("9223372036854775807\n", K_INTEGER), "e0 9223 left3");
    CHECK_TEXT("INTEGER '9223372036854775808'", input_console("9223372036854775808\n", K_INTEGER), "e0 9223 left3");
    CHECK_TEXT("INTEGER '-9223372036854775808'", input_console("-9223372036854775808\n", K_INTEGER), "e0 -9223 left3");
    CHECK_TEXT("INTEGER '-9223372036854775809'", input_console("-9223372036854775809\n", K_INTEGER), "e0 -9223 left3");
    CHECK_TEXT("INTEGER '18446744073709551615'", input_console("18446744073709551615\n", K_INTEGER), "e0 18446 left3");
    CHECK_TEXT("INTEGER '18446744073709551616'", input_console("18446744073709551616\n", K_INTEGER), "e0 18446 left3");
    CHECK_TEXT("INTEGER '1.5'", input_console("1.5\n", K_INTEGER), "e0 15 left3");
    CHECK_TEXT("INTEGER '-2.5'", input_console("-2.5\n", K_INTEGER), "e0 -25 left3");
    CHECK_TEXT("INTEGER '1e3'", input_console("1e3\n", K_INTEGER), "e0 13 left3");
    CHECK_TEXT("INTEGER '1E2'", input_console("1E2\n", K_INTEGER), "e0 12 left3");
    CHECK_TEXT("INTEGER '1d2'", input_console("1d2\n", K_INTEGER), "e0 12 left3");
    CHECK_TEXT("INTEGER '1.5e'", input_console("1.5e\n", K_INTEGER), "e0 15 left3");
    CHECK_TEXT("INTEGER '&H7F'", input_console("&H7F\n", K_INTEGER), "e0 127 left3");
    CHECK_TEXT("INTEGER '&HFF'", input_console("&HFF\n", K_INTEGER), "e0 255 left3");
    CHECK_TEXT("INTEGER '&H8000'", input_console("&H8000\n", K_INTEGER), "e0 -32768 left3");
    CHECK_TEXT("INTEGER '&HFFFF'", input_console("&HFFFF\n", K_INTEGER), "e0 -1 left3");
    CHECK_TEXT("INTEGER '&HFFFFFFFF'", input_console("&HFFFFFFFF\n", K_INTEGER), "e0 -1 left3");
    CHECK_TEXT("INTEGER '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_INTEGER), "e0 -1 left3");
    CHECK_TEXT("INTEGER '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_INTEGER), "e0 8191 left3");
    CHECK_TEXT("INTEGER '&O777'", input_console("&O777\n", K_INTEGER), "e0 511 left3");
    CHECK_TEXT("INTEGER '&B101'", input_console("&B101\n", K_INTEGER), "e0 5 left3");
    CHECK_TEXT("INTEGER '&HG'", input_console("&HG\n", K_INTEGER), "e0 0 left3");
    CHECK_TEXT("INTEGER '&'", input_console("&\n", K_INTEGER), "e0 0 left3");
    CHECK_TEXT("INTEGER 'abc'", input_console("abc\n", K_INTEGER), "e0 0 left3");
    CHECK_TEXT("INTEGER ''", input_console("\n", K_INTEGER), "e0 0 left3");
    CHECK_TEXT("INTEGER ' 12 '", input_console(" 12 \n", K_INTEGER), "e0 12 left3");
    CHECK_TEXT("INTEGER '1 2'", input_console("1 2\n", K_INTEGER), "e0 12 left3");
    CHECK_TEXT("INTEGER '12abc'", input_console("12abc\n", K_INTEGER), "e0 12 left3");
    CHECK_TEXT("INTEGER '.5'", input_console(".5\n", K_INTEGER), "e0 5 left3");
    CHECK_TEXT("INTEGER '00042'", input_console("00042\n", K_INTEGER), "e0 0 left3");
    CHECK_TEXT("INTEGER '-0'", input_console("-0\n", K_INTEGER), "e0 0 left3");
    CHECK_TEXT("INTEGER '&H00FF'", input_console("&H00FF\n", K_INTEGER), "e0 255 left3");
    CHECK_TEXT("INTEGER '&O0001'", input_console("&O0001\n", K_INTEGER), "e0 1 left3");
    CHECK_TEXT("INTEGER '&O377'", input_console("&O377\n", K_INTEGER), "e0 255 left3");
    CHECK_TEXT("INTEGER '&B000000001'", input_console("&B000000001\n", K_INTEGER), "e0 1 left3");
    CHECK_TEXT("INTEGER '&B11111111'", input_console("&B11111111\n", K_INTEGER), "e0 255 left3");
}

void check_uinteger() {
    // INPUT of one UINTEGER from the console's standard input (each line ends with a newline).
    CHECK_TEXT("UINTEGER '0'", input_console("0\n", K_UINTEGER), "e0 0 left3");
    CHECK_TEXT("UINTEGER '1'", input_console("1\n", K_UINTEGER), "e0 1 left3");
    CHECK_TEXT("UINTEGER '-1'", input_console("-1\n", K_UINTEGER), "e0 1 left3");
    CHECK_TEXT("UINTEGER '+5'", input_console("+5\n", K_UINTEGER), "e0 5 left3");
    CHECK_TEXT("UINTEGER '--5'", input_console("--5\n", K_UINTEGER), "e0 5 left3");
    CHECK_TEXT("UINTEGER '-+5'", input_console("-+5\n", K_UINTEGER), "e0 5 left3");
    CHECK_TEXT("UINTEGER '127'", input_console("127\n", K_UINTEGER), "e0 127 left3");
    CHECK_TEXT("UINTEGER '128'", input_console("128\n", K_UINTEGER), "e0 128 left3");
    CHECK_TEXT("UINTEGER '-128'", input_console("-128\n", K_UINTEGER), "e0 128 left3");
    CHECK_TEXT("UINTEGER '-129'", input_console("-129\n", K_UINTEGER), "e0 129 left3");
    CHECK_TEXT("UINTEGER '255'", input_console("255\n", K_UINTEGER), "e0 255 left3");
    CHECK_TEXT("UINTEGER '256'", input_console("256\n", K_UINTEGER), "e0 256 left3");
    CHECK_TEXT("UINTEGER '32767'", input_console("32767\n", K_UINTEGER), "e0 32767 left3");
    CHECK_TEXT("UINTEGER '32768'", input_console("32768\n", K_UINTEGER), "e0 32768 left3");
    CHECK_TEXT("UINTEGER '-32768'", input_console("-32768\n", K_UINTEGER), "e0 32768 left3");
    CHECK_TEXT("UINTEGER '-32769'", input_console("-32769\n", K_UINTEGER), "e0 32769 left3");
    CHECK_TEXT("UINTEGER '65535'", input_console("65535\n", K_UINTEGER), "e0 65535 left3");
    CHECK_TEXT("UINTEGER '65536'", input_console("65536\n", K_UINTEGER), "e0 6553 left3");
    CHECK_TEXT("UINTEGER '2147483647'", input_console("2147483647\n", K_UINTEGER), "e0 21474 left3");
    CHECK_TEXT("UINTEGER '2147483648'", input_console("2147483648\n", K_UINTEGER), "e0 21474 left3");
    CHECK_TEXT("UINTEGER '-2147483648'", input_console("-2147483648\n", K_UINTEGER), "e0 21474 left3");
    CHECK_TEXT("UINTEGER '-2147483649'", input_console("-2147483649\n", K_UINTEGER), "e0 21474 left3");
    CHECK_TEXT("UINTEGER '4294967295'", input_console("4294967295\n", K_UINTEGER), "e0 42949 left3");
    CHECK_TEXT("UINTEGER '4294967296'", input_console("4294967296\n", K_UINTEGER), "e0 42949 left3");
    CHECK_TEXT("UINTEGER '9223372036854775807'", input_console("9223372036854775807\n", K_UINTEGER), "e0 9223 left3");
    CHECK_TEXT("UINTEGER '9223372036854775808'", input_console("9223372036854775808\n", K_UINTEGER), "e0 9223 left3");
    CHECK_TEXT("UINTEGER '-9223372036854775808'", input_console("-9223372036854775808\n", K_UINTEGER), "e0 9223 left3");
    CHECK_TEXT("UINTEGER '-9223372036854775809'", input_console("-9223372036854775809\n", K_UINTEGER), "e0 9223 left3");
    CHECK_TEXT("UINTEGER '18446744073709551615'", input_console("18446744073709551615\n", K_UINTEGER), "e0 18446 left3");
    CHECK_TEXT("UINTEGER '18446744073709551616'", input_console("18446744073709551616\n", K_UINTEGER), "e0 18446 left3");
    CHECK_TEXT("UINTEGER '1.5'", input_console("1.5\n", K_UINTEGER), "e0 15 left3");
    CHECK_TEXT("UINTEGER '-2.5'", input_console("-2.5\n", K_UINTEGER), "e0 25 left3");
    CHECK_TEXT("UINTEGER '1e3'", input_console("1e3\n", K_UINTEGER), "e0 13 left3");
    CHECK_TEXT("UINTEGER '1E2'", input_console("1E2\n", K_UINTEGER), "e0 12 left3");
    CHECK_TEXT("UINTEGER '1d2'", input_console("1d2\n", K_UINTEGER), "e0 12 left3");
    CHECK_TEXT("UINTEGER '1.5e'", input_console("1.5e\n", K_UINTEGER), "e0 15 left3");
    CHECK_TEXT("UINTEGER '&H7F'", input_console("&H7F\n", K_UINTEGER), "e0 127 left3");
    CHECK_TEXT("UINTEGER '&HFF'", input_console("&HFF\n", K_UINTEGER), "e0 255 left3");
    CHECK_TEXT("UINTEGER '&H8000'", input_console("&H8000\n", K_UINTEGER), "e0 32768 left3");
    CHECK_TEXT("UINTEGER '&HFFFF'", input_console("&HFFFF\n", K_UINTEGER), "e0 65535 left3");
    CHECK_TEXT("UINTEGER '&HFFFFFFFF'", input_console("&HFFFFFFFF\n", K_UINTEGER), "e0 65535 left3");
    CHECK_TEXT("UINTEGER '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_UINTEGER), "e0 65535 left3");
    CHECK_TEXT("UINTEGER '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_UINTEGER), "e0 8191 left3");
    CHECK_TEXT("UINTEGER '&O777'", input_console("&O777\n", K_UINTEGER), "e0 511 left3");
    CHECK_TEXT("UINTEGER '&B101'", input_console("&B101\n", K_UINTEGER), "e0 5 left3");
    CHECK_TEXT("UINTEGER '&HG'", input_console("&HG\n", K_UINTEGER), "e0 0 left3");
    CHECK_TEXT("UINTEGER '&'", input_console("&\n", K_UINTEGER), "e0 0 left3");
    CHECK_TEXT("UINTEGER 'abc'", input_console("abc\n", K_UINTEGER), "e0 0 left3");
    CHECK_TEXT("UINTEGER ''", input_console("\n", K_UINTEGER), "e0 0 left3");
    CHECK_TEXT("UINTEGER ' 12 '", input_console(" 12 \n", K_UINTEGER), "e0 12 left3");
    CHECK_TEXT("UINTEGER '1 2'", input_console("1 2\n", K_UINTEGER), "e0 12 left3");
    CHECK_TEXT("UINTEGER '12abc'", input_console("12abc\n", K_UINTEGER), "e0 12 left3");
    CHECK_TEXT("UINTEGER '.5'", input_console(".5\n", K_UINTEGER), "e0 5 left3");
    CHECK_TEXT("UINTEGER '00042'", input_console("00042\n", K_UINTEGER), "e0 0 left3");
    CHECK_TEXT("UINTEGER '-0'", input_console("-0\n", K_UINTEGER), "e0 0 left3");
    CHECK_TEXT("UINTEGER '&H00FF'", input_console("&H00FF\n", K_UINTEGER), "e0 255 left3");
    CHECK_TEXT("UINTEGER '&O0001'", input_console("&O0001\n", K_UINTEGER), "e0 1 left3");
    CHECK_TEXT("UINTEGER '&O377'", input_console("&O377\n", K_UINTEGER), "e0 255 left3");
    CHECK_TEXT("UINTEGER '&B000000001'", input_console("&B000000001\n", K_UINTEGER), "e0 1 left3");
    CHECK_TEXT("UINTEGER '&B11111111'", input_console("&B11111111\n", K_UINTEGER), "e0 255 left3");
}

void check_long() {
    // INPUT of one LONG from the console's standard input (each line ends with a newline).
    CHECK_TEXT("LONG '0'", input_console("0\n", K_LONG), "e0 0 left3");
    CHECK_TEXT("LONG '1'", input_console("1\n", K_LONG), "e0 1 left3");
    CHECK_TEXT("LONG '-1'", input_console("-1\n", K_LONG), "e0 -1 left3");
    CHECK_TEXT("LONG '+5'", input_console("+5\n", K_LONG), "e0 5 left3");
    CHECK_TEXT("LONG '--5'", input_console("--5\n", K_LONG), "e0 -5 left3");
    CHECK_TEXT("LONG '-+5'", input_console("-+5\n", K_LONG), "e0 -5 left3");
    CHECK_TEXT("LONG '127'", input_console("127\n", K_LONG), "e0 127 left3");
    CHECK_TEXT("LONG '128'", input_console("128\n", K_LONG), "e0 128 left3");
    CHECK_TEXT("LONG '-128'", input_console("-128\n", K_LONG), "e0 -128 left3");
    CHECK_TEXT("LONG '-129'", input_console("-129\n", K_LONG), "e0 -129 left3");
    CHECK_TEXT("LONG '255'", input_console("255\n", K_LONG), "e0 255 left3");
    CHECK_TEXT("LONG '256'", input_console("256\n", K_LONG), "e0 256 left3");
    CHECK_TEXT("LONG '32767'", input_console("32767\n", K_LONG), "e0 32767 left3");
    CHECK_TEXT("LONG '32768'", input_console("32768\n", K_LONG), "e0 32768 left3");
    CHECK_TEXT("LONG '-32768'", input_console("-32768\n", K_LONG), "e0 -32768 left3");
    CHECK_TEXT("LONG '-32769'", input_console("-32769\n", K_LONG), "e0 -32769 left3");
    CHECK_TEXT("LONG '65535'", input_console("65535\n", K_LONG), "e0 65535 left3");
    CHECK_TEXT("LONG '65536'", input_console("65536\n", K_LONG), "e0 65536 left3");
    CHECK_TEXT("LONG '2147483647'", input_console("2147483647\n", K_LONG), "e0 2147483647 left3");
    CHECK_TEXT("LONG '2147483648'", input_console("2147483648\n", K_LONG), "e0 214748364 left3");
    CHECK_TEXT("LONG '-2147483648'", input_console("-2147483648\n", K_LONG), "e0 -2147483648 left3");
    CHECK_TEXT("LONG '-2147483649'", input_console("-2147483649\n", K_LONG), "e0 -214748364 left3");
    CHECK_TEXT("LONG '4294967295'", input_console("4294967295\n", K_LONG), "e0 429496729 left3");
    CHECK_TEXT("LONG '4294967296'", input_console("4294967296\n", K_LONG), "e0 429496729 left3");
    CHECK_TEXT("LONG '9223372036854775807'", input_console("9223372036854775807\n", K_LONG), "e0 922337203 left3");
    CHECK_TEXT("LONG '9223372036854775808'", input_console("9223372036854775808\n", K_LONG), "e0 922337203 left3");
    CHECK_TEXT("LONG '-9223372036854775808'", input_console("-9223372036854775808\n", K_LONG), "e0 -922337203 left3");
    CHECK_TEXT("LONG '-9223372036854775809'", input_console("-9223372036854775809\n", K_LONG), "e0 -922337203 left3");
    CHECK_TEXT("LONG '18446744073709551615'", input_console("18446744073709551615\n", K_LONG), "e0 1844674407 left3");
    CHECK_TEXT("LONG '18446744073709551616'", input_console("18446744073709551616\n", K_LONG), "e0 1844674407 left3");
    CHECK_TEXT("LONG '1.5'", input_console("1.5\n", K_LONG), "e0 15 left3");
    CHECK_TEXT("LONG '-2.5'", input_console("-2.5\n", K_LONG), "e0 -25 left3");
    CHECK_TEXT("LONG '1e3'", input_console("1e3\n", K_LONG), "e0 13 left3");
    CHECK_TEXT("LONG '1E2'", input_console("1E2\n", K_LONG), "e0 12 left3");
    CHECK_TEXT("LONG '1d2'", input_console("1d2\n", K_LONG), "e0 12 left3");
    CHECK_TEXT("LONG '1.5e'", input_console("1.5e\n", K_LONG), "e0 15 left3");
    CHECK_TEXT("LONG '&H7F'", input_console("&H7F\n", K_LONG), "e0 127 left3");
    CHECK_TEXT("LONG '&HFF'", input_console("&HFF\n", K_LONG), "e0 255 left3");
    CHECK_TEXT("LONG '&H8000'", input_console("&H8000\n", K_LONG), "e0 32768 left3");
    CHECK_TEXT("LONG '&HFFFF'", input_console("&HFFFF\n", K_LONG), "e0 65535 left3");
    CHECK_TEXT("LONG '&HFFFFFFFF'", input_console("&HFFFFFFFF\n", K_LONG), "e0 -1 left3");
    CHECK_TEXT("LONG '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_LONG), "e0 -1 left3");
    CHECK_TEXT("LONG '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_LONG), "e0 536870911 left3");
    CHECK_TEXT("LONG '&O777'", input_console("&O777\n", K_LONG), "e0 511 left3");
    CHECK_TEXT("LONG '&B101'", input_console("&B101\n", K_LONG), "e0 5 left3");
    CHECK_TEXT("LONG '&HG'", input_console("&HG\n", K_LONG), "e0 0 left3");
    CHECK_TEXT("LONG '&'", input_console("&\n", K_LONG), "e0 0 left3");
    CHECK_TEXT("LONG 'abc'", input_console("abc\n", K_LONG), "e0 0 left3");
    CHECK_TEXT("LONG ''", input_console("\n", K_LONG), "e0 0 left3");
    CHECK_TEXT("LONG ' 12 '", input_console(" 12 \n", K_LONG), "e0 12 left3");
    CHECK_TEXT("LONG '1 2'", input_console("1 2\n", K_LONG), "e0 12 left3");
    CHECK_TEXT("LONG '12abc'", input_console("12abc\n", K_LONG), "e0 12 left3");
    CHECK_TEXT("LONG '.5'", input_console(".5\n", K_LONG), "e0 5 left3");
    CHECK_TEXT("LONG '00042'", input_console("00042\n", K_LONG), "e0 0 left3");
    CHECK_TEXT("LONG '-0'", input_console("-0\n", K_LONG), "e0 0 left3");
    CHECK_TEXT("LONG '&H00FF'", input_console("&H00FF\n", K_LONG), "e0 255 left3");
    CHECK_TEXT("LONG '&O0001'", input_console("&O0001\n", K_LONG), "e0 1 left3");
    CHECK_TEXT("LONG '&O377'", input_console("&O377\n", K_LONG), "e0 255 left3");
    CHECK_TEXT("LONG '&B000000001'", input_console("&B000000001\n", K_LONG), "e0 1 left3");
    CHECK_TEXT("LONG '&B11111111'", input_console("&B11111111\n", K_LONG), "e0 255 left3");
}

void check_ulong() {
    // INPUT of one ULONG from the console's standard input (each line ends with a newline).
    CHECK_TEXT("ULONG '0'", input_console("0\n", K_ULONG), "e0 0 left3");
    CHECK_TEXT("ULONG '1'", input_console("1\n", K_ULONG), "e0 1 left3");
    CHECK_TEXT("ULONG '-1'", input_console("-1\n", K_ULONG), "e0 1 left3");
    CHECK_TEXT("ULONG '+5'", input_console("+5\n", K_ULONG), "e0 5 left3");
    CHECK_TEXT("ULONG '--5'", input_console("--5\n", K_ULONG), "e0 5 left3");
    CHECK_TEXT("ULONG '-+5'", input_console("-+5\n", K_ULONG), "e0 5 left3");
    CHECK_TEXT("ULONG '127'", input_console("127\n", K_ULONG), "e0 127 left3");
    CHECK_TEXT("ULONG '128'", input_console("128\n", K_ULONG), "e0 128 left3");
    CHECK_TEXT("ULONG '-128'", input_console("-128\n", K_ULONG), "e0 128 left3");
    CHECK_TEXT("ULONG '-129'", input_console("-129\n", K_ULONG), "e0 129 left3");
    CHECK_TEXT("ULONG '255'", input_console("255\n", K_ULONG), "e0 255 left3");
    CHECK_TEXT("ULONG '256'", input_console("256\n", K_ULONG), "e0 256 left3");
    CHECK_TEXT("ULONG '32767'", input_console("32767\n", K_ULONG), "e0 32767 left3");
    CHECK_TEXT("ULONG '32768'", input_console("32768\n", K_ULONG), "e0 32768 left3");
    CHECK_TEXT("ULONG '-32768'", input_console("-32768\n", K_ULONG), "e0 32768 left3");
    CHECK_TEXT("ULONG '-32769'", input_console("-32769\n", K_ULONG), "e0 32769 left3");
    CHECK_TEXT("ULONG '65535'", input_console("65535\n", K_ULONG), "e0 65535 left3");
    CHECK_TEXT("ULONG '65536'", input_console("65536\n", K_ULONG), "e0 65536 left3");
    CHECK_TEXT("ULONG '2147483647'", input_console("2147483647\n", K_ULONG), "e0 2147483647 left3");
    CHECK_TEXT("ULONG '2147483648'", input_console("2147483648\n", K_ULONG), "e0 2147483648 left3");
    CHECK_TEXT("ULONG '-2147483648'", input_console("-2147483648\n", K_ULONG), "e0 2147483648 left3");
    CHECK_TEXT("ULONG '-2147483649'", input_console("-2147483649\n", K_ULONG), "e0 2147483649 left3");
    CHECK_TEXT("ULONG '4294967295'", input_console("4294967295\n", K_ULONG), "e0 4294967295 left3");
    CHECK_TEXT("ULONG '4294967296'", input_console("4294967296\n", K_ULONG), "e0 429496729 left3");
    CHECK_TEXT("ULONG '9223372036854775807'", input_console("9223372036854775807\n", K_ULONG), "e0 922337203 left3");
    CHECK_TEXT("ULONG '9223372036854775808'", input_console("9223372036854775808\n", K_ULONG), "e0 922337203 left3");
    CHECK_TEXT("ULONG '-9223372036854775808'", input_console("-9223372036854775808\n", K_ULONG), "e0 922337203 left3");
    CHECK_TEXT("ULONG '-9223372036854775809'", input_console("-9223372036854775809\n", K_ULONG), "e0 922337203 left3");
    CHECK_TEXT("ULONG '18446744073709551615'", input_console("18446744073709551615\n", K_ULONG), "e0 1844674407 left3");
    CHECK_TEXT("ULONG '18446744073709551616'", input_console("18446744073709551616\n", K_ULONG), "e0 1844674407 left3");
    CHECK_TEXT("ULONG '1.5'", input_console("1.5\n", K_ULONG), "e0 15 left3");
    CHECK_TEXT("ULONG '-2.5'", input_console("-2.5\n", K_ULONG), "e0 25 left3");
    CHECK_TEXT("ULONG '1e3'", input_console("1e3\n", K_ULONG), "e0 13 left3");
    CHECK_TEXT("ULONG '1E2'", input_console("1E2\n", K_ULONG), "e0 12 left3");
    CHECK_TEXT("ULONG '1d2'", input_console("1d2\n", K_ULONG), "e0 12 left3");
    CHECK_TEXT("ULONG '1.5e'", input_console("1.5e\n", K_ULONG), "e0 15 left3");
    CHECK_TEXT("ULONG '&H7F'", input_console("&H7F\n", K_ULONG), "e0 127 left3");
    CHECK_TEXT("ULONG '&HFF'", input_console("&HFF\n", K_ULONG), "e0 255 left3");
    CHECK_TEXT("ULONG '&H8000'", input_console("&H8000\n", K_ULONG), "e0 32768 left3");
    CHECK_TEXT("ULONG '&HFFFF'", input_console("&HFFFF\n", K_ULONG), "e0 65535 left3");
    CHECK_TEXT("ULONG '&HFFFFFFFF'", input_console("&HFFFFFFFF\n", K_ULONG), "e0 4294967295 left3");
    CHECK_TEXT("ULONG '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_ULONG), "e0 4294967295 left3");
    CHECK_TEXT("ULONG '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_ULONG), "e0 536870911 left3");
    CHECK_TEXT("ULONG '&O777'", input_console("&O777\n", K_ULONG), "e0 511 left3");
    CHECK_TEXT("ULONG '&B101'", input_console("&B101\n", K_ULONG), "e0 5 left3");
    CHECK_TEXT("ULONG '&HG'", input_console("&HG\n", K_ULONG), "e0 0 left3");
    CHECK_TEXT("ULONG '&'", input_console("&\n", K_ULONG), "e0 0 left3");
    CHECK_TEXT("ULONG 'abc'", input_console("abc\n", K_ULONG), "e0 0 left3");
    CHECK_TEXT("ULONG ''", input_console("\n", K_ULONG), "e0 0 left3");
    CHECK_TEXT("ULONG ' 12 '", input_console(" 12 \n", K_ULONG), "e0 12 left3");
    CHECK_TEXT("ULONG '1 2'", input_console("1 2\n", K_ULONG), "e0 12 left3");
    CHECK_TEXT("ULONG '12abc'", input_console("12abc\n", K_ULONG), "e0 12 left3");
    CHECK_TEXT("ULONG '.5'", input_console(".5\n", K_ULONG), "e0 5 left3");
    CHECK_TEXT("ULONG '00042'", input_console("00042\n", K_ULONG), "e0 0 left3");
    CHECK_TEXT("ULONG '-0'", input_console("-0\n", K_ULONG), "e0 0 left3");
    CHECK_TEXT("ULONG '&H00FF'", input_console("&H00FF\n", K_ULONG), "e0 255 left3");
    CHECK_TEXT("ULONG '&O0001'", input_console("&O0001\n", K_ULONG), "e0 1 left3");
    CHECK_TEXT("ULONG '&O377'", input_console("&O377\n", K_ULONG), "e0 255 left3");
    CHECK_TEXT("ULONG '&B000000001'", input_console("&B000000001\n", K_ULONG), "e0 1 left3");
    CHECK_TEXT("ULONG '&B11111111'", input_console("&B11111111\n", K_ULONG), "e0 255 left3");
}

void check_int64() {
    // INPUT of one INT64 from the console's standard input (each line ends with a newline).
    CHECK_TEXT("INT64 '0'", input_console("0\n", K_INT64), "e0 0 left3");
    CHECK_TEXT("INT64 '1'", input_console("1\n", K_INT64), "e0 1 left3");
    CHECK_TEXT("INT64 '-1'", input_console("-1\n", K_INT64), "e0 -1 left3");
    CHECK_TEXT("INT64 '+5'", input_console("+5\n", K_INT64), "e0 5 left3");
    CHECK_TEXT("INT64 '--5'", input_console("--5\n", K_INT64), "e0 -5 left3");
    CHECK_TEXT("INT64 '-+5'", input_console("-+5\n", K_INT64), "e0 -5 left3");
    CHECK_TEXT("INT64 '127'", input_console("127\n", K_INT64), "e0 127 left3");
    CHECK_TEXT("INT64 '128'", input_console("128\n", K_INT64), "e0 128 left3");
    CHECK_TEXT("INT64 '-128'", input_console("-128\n", K_INT64), "e0 -128 left3");
    CHECK_TEXT("INT64 '-129'", input_console("-129\n", K_INT64), "e0 -129 left3");
    CHECK_TEXT("INT64 '255'", input_console("255\n", K_INT64), "e0 255 left3");
    CHECK_TEXT("INT64 '256'", input_console("256\n", K_INT64), "e0 256 left3");
    CHECK_TEXT("INT64 '32767'", input_console("32767\n", K_INT64), "e0 32767 left3");
    CHECK_TEXT("INT64 '32768'", input_console("32768\n", K_INT64), "e0 32768 left3");
    CHECK_TEXT("INT64 '-32768'", input_console("-32768\n", K_INT64), "e0 -32768 left3");
    CHECK_TEXT("INT64 '-32769'", input_console("-32769\n", K_INT64), "e0 -32769 left3");
    CHECK_TEXT("INT64 '65535'", input_console("65535\n", K_INT64), "e0 65535 left3");
    CHECK_TEXT("INT64 '65536'", input_console("65536\n", K_INT64), "e0 65536 left3");
    CHECK_TEXT("INT64 '2147483647'", input_console("2147483647\n", K_INT64), "e0 2147483647 left3");
    CHECK_TEXT("INT64 '2147483648'", input_console("2147483648\n", K_INT64), "e0 2147483648 left3");
    CHECK_TEXT("INT64 '-2147483648'", input_console("-2147483648\n", K_INT64), "e0 -2147483648 left3");
    CHECK_TEXT("INT64 '-2147483649'", input_console("-2147483649\n", K_INT64), "e0 -2147483649 left3");
    CHECK_TEXT("INT64 '4294967295'", input_console("4294967295\n", K_INT64), "e0 4294967295 left3");
    CHECK_TEXT("INT64 '4294967296'", input_console("4294967296\n", K_INT64), "e0 4294967296 left3");
    CHECK_TEXT("INT64 '9223372036854775807'", input_console("9223372036854775807\n", K_INT64), "e0 9223372036854775807 left3");
    CHECK_TEXT("INT64 '9223372036854775808'", input_console("9223372036854775808\n", K_INT64), "e0 922337203685477580 left3");
    CHECK_TEXT("INT64 '-9223372036854775808'", input_console("-9223372036854775808\n", K_INT64), "e0 -9223372036854775808 left3");
    CHECK_TEXT("INT64 '-9223372036854775809'", input_console("-9223372036854775809\n", K_INT64), "e0 -922337203685477580 left3");
    CHECK_TEXT("INT64 '18446744073709551615'", input_console("18446744073709551615\n", K_INT64), "e0 1844674407370955161 left3");
    CHECK_TEXT("INT64 '18446744073709551616'", input_console("18446744073709551616\n", K_INT64), "e0 1844674407370955161 left3");
    CHECK_TEXT("INT64 '1.5'", input_console("1.5\n", K_INT64), "e0 15 left3");
    CHECK_TEXT("INT64 '-2.5'", input_console("-2.5\n", K_INT64), "e0 -25 left3");
    CHECK_TEXT("INT64 '1e3'", input_console("1e3\n", K_INT64), "e0 13 left3");
    CHECK_TEXT("INT64 '1E2'", input_console("1E2\n", K_INT64), "e0 12 left3");
    CHECK_TEXT("INT64 '1d2'", input_console("1d2\n", K_INT64), "e0 12 left3");
    CHECK_TEXT("INT64 '1.5e'", input_console("1.5e\n", K_INT64), "e0 15 left3");
    CHECK_TEXT("INT64 '&HG'", input_console("&HG\n", K_INT64), "e0 0 left3");
    CHECK_TEXT("INT64 '&'", input_console("&\n", K_INT64), "e0 0 left3");
    CHECK_TEXT("INT64 'abc'", input_console("abc\n", K_INT64), "e0 0 left3");
    CHECK_TEXT("INT64 ''", input_console("\n", K_INT64), "e0 0 left3");
    CHECK_TEXT("INT64 ' 12 '", input_console(" 12 \n", K_INT64), "e0 12 left3");
    CHECK_TEXT("INT64 '1 2'", input_console("1 2\n", K_INT64), "e0 12 left3");
    CHECK_TEXT("INT64 '12abc'", input_console("12abc\n", K_INT64), "e0 12 left3");
    CHECK_TEXT("INT64 '.5'", input_console(".5\n", K_INT64), "e0 5 left3");
    CHECK_TEXT("INT64 '00042'", input_console("00042\n", K_INT64), "e0 0 left3");
    CHECK_TEXT("INT64 '-0'", input_console("-0\n", K_INT64), "e0 0 left3");
    // QB64Rust's own: &H, &O and &B up to 64 bits. QB64pe compared them with a max it never set for a 64-bit
    // variable, so its limit was whatever the stack held.
    CHECK_TEXT("INT64 '&HFF'", input_console("&HFF\n", K_INT64), "e0 255 left3");
    CHECK_TEXT("INT64 '&H7FFFFFFFFFFFFFFF'", input_console("&H7FFFFFFFFFFFFFFF\n", K_INT64), "e0 9223372036854775807 left3");
    CHECK_TEXT("INT64 '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_INT64), "e0 -1 left3");
    CHECK_TEXT("INT64 '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_INT64), "e0 2305843009213693951 left3");
    CHECK_TEXT("INT64 '&O1777777777777777777777'", input_console("&O1777777777777777777777\n", K_INT64), "e0 -1 left3");
    CHECK_TEXT("INT64 '&B' and 64 ones", input_console("&B" + std::string(64, '1') + "\n", K_INT64), "e0 -1 left3");
    CHECK_TEXT("INT64 '&B' and 65 ones", input_console("&B" + std::string(65, '1') + "\n", K_INT64), "e0 -1 left3");
}

void check_uint64() {
    // INPUT of one UINT64 from the console's standard input (each line ends with a newline).
    CHECK_TEXT("UINT64 '0'", input_console("0\n", K_UINT64), "e0 0 left3");
    CHECK_TEXT("UINT64 '1'", input_console("1\n", K_UINT64), "e0 1 left3");
    CHECK_TEXT("UINT64 '-1'", input_console("-1\n", K_UINT64), "e0 1 left3");
    CHECK_TEXT("UINT64 '+5'", input_console("+5\n", K_UINT64), "e0 5 left3");
    CHECK_TEXT("UINT64 '--5'", input_console("--5\n", K_UINT64), "e0 5 left3");
    CHECK_TEXT("UINT64 '-+5'", input_console("-+5\n", K_UINT64), "e0 5 left3");
    CHECK_TEXT("UINT64 '127'", input_console("127\n", K_UINT64), "e0 127 left3");
    CHECK_TEXT("UINT64 '128'", input_console("128\n", K_UINT64), "e0 128 left3");
    CHECK_TEXT("UINT64 '-128'", input_console("-128\n", K_UINT64), "e0 128 left3");
    CHECK_TEXT("UINT64 '-129'", input_console("-129\n", K_UINT64), "e0 129 left3");
    CHECK_TEXT("UINT64 '255'", input_console("255\n", K_UINT64), "e0 255 left3");
    CHECK_TEXT("UINT64 '256'", input_console("256\n", K_UINT64), "e0 256 left3");
    CHECK_TEXT("UINT64 '32767'", input_console("32767\n", K_UINT64), "e0 32767 left3");
    CHECK_TEXT("UINT64 '32768'", input_console("32768\n", K_UINT64), "e0 32768 left3");
    CHECK_TEXT("UINT64 '-32768'", input_console("-32768\n", K_UINT64), "e0 32768 left3");
    CHECK_TEXT("UINT64 '-32769'", input_console("-32769\n", K_UINT64), "e0 32769 left3");
    CHECK_TEXT("UINT64 '65535'", input_console("65535\n", K_UINT64), "e0 65535 left3");
    CHECK_TEXT("UINT64 '65536'", input_console("65536\n", K_UINT64), "e0 65536 left3");
    CHECK_TEXT("UINT64 '2147483647'", input_console("2147483647\n", K_UINT64), "e0 2147483647 left3");
    CHECK_TEXT("UINT64 '2147483648'", input_console("2147483648\n", K_UINT64), "e0 2147483648 left3");
    CHECK_TEXT("UINT64 '-2147483648'", input_console("-2147483648\n", K_UINT64), "e0 2147483648 left3");
    CHECK_TEXT("UINT64 '-2147483649'", input_console("-2147483649\n", K_UINT64), "e0 2147483649 left3");
    CHECK_TEXT("UINT64 '4294967295'", input_console("4294967295\n", K_UINT64), "e0 4294967295 left3");
    CHECK_TEXT("UINT64 '4294967296'", input_console("4294967296\n", K_UINT64), "e0 4294967296 left3");
    CHECK_TEXT("UINT64 '9223372036854775807'", input_console("9223372036854775807\n", K_UINT64), "e0 9223372036854775807 left3");
    CHECK_TEXT("UINT64 '9223372036854775808'", input_console("9223372036854775808\n", K_UINT64), "e0 9223372036854775808 left3");
    CHECK_TEXT("UINT64 '-9223372036854775808'", input_console("-9223372036854775808\n", K_UINT64), "e0 9223372036854775808 left3");
    CHECK_TEXT("UINT64 '-9223372036854775809'", input_console("-9223372036854775809\n", K_UINT64), "e0 9223372036854775809 left3");
    CHECK_TEXT("UINT64 '18446744073709551615'", input_console("18446744073709551615\n", K_UINT64), "e0 18446744073709551615 left3");
    CHECK_TEXT("UINT64 '18446744073709551616'", input_console("18446744073709551616\n", K_UINT64), "e0 1844674407370955161 left3");
    CHECK_TEXT("UINT64 '1.5'", input_console("1.5\n", K_UINT64), "e0 15 left3");
    CHECK_TEXT("UINT64 '-2.5'", input_console("-2.5\n", K_UINT64), "e0 25 left3");
    CHECK_TEXT("UINT64 '1e3'", input_console("1e3\n", K_UINT64), "e0 13 left3");
    CHECK_TEXT("UINT64 '1E2'", input_console("1E2\n", K_UINT64), "e0 12 left3");
    CHECK_TEXT("UINT64 '1d2'", input_console("1d2\n", K_UINT64), "e0 12 left3");
    CHECK_TEXT("UINT64 '1.5e'", input_console("1.5e\n", K_UINT64), "e0 15 left3");
    CHECK_TEXT("UINT64 '&HG'", input_console("&HG\n", K_UINT64), "e0 0 left3");
    CHECK_TEXT("UINT64 '&'", input_console("&\n", K_UINT64), "e0 0 left3");
    CHECK_TEXT("UINT64 'abc'", input_console("abc\n", K_UINT64), "e0 0 left3");
    CHECK_TEXT("UINT64 ''", input_console("\n", K_UINT64), "e0 0 left3");
    CHECK_TEXT("UINT64 ' 12 '", input_console(" 12 \n", K_UINT64), "e0 12 left3");
    CHECK_TEXT("UINT64 '1 2'", input_console("1 2\n", K_UINT64), "e0 12 left3");
    CHECK_TEXT("UINT64 '12abc'", input_console("12abc\n", K_UINT64), "e0 12 left3");
    CHECK_TEXT("UINT64 '.5'", input_console(".5\n", K_UINT64), "e0 5 left3");
    CHECK_TEXT("UINT64 '00042'", input_console("00042\n", K_UINT64), "e0 0 left3");
    CHECK_TEXT("UINT64 '-0'", input_console("-0\n", K_UINT64), "e0 0 left3");
    // QB64Rust's own: &H, &O and &B up to 64 bits, as for INT64.
    CHECK_TEXT("UINT64 '&HFF'", input_console("&HFF\n", K_UINT64), "e0 255 left3");
    CHECK_TEXT("UINT64 '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_UINT64), "e0 18446744073709551615 left3");
    CHECK_TEXT("UINT64 '&H1FFFFFFFFFFFFFFFF'", input_console("&H1FFFFFFFFFFFFFFFF\n", K_UINT64), "e0 2305843009213693951 left3");
    CHECK_TEXT("UINT64 '&O1777777777777777777777'", input_console("&O1777777777777777777777\n", K_UINT64), "e0 18446744073709551615 left3");
    CHECK_TEXT("UINT64 '&B' and 64 ones", input_console("&B" + std::string(64, '1') + "\n", K_UINT64), "e0 18446744073709551615 left3");
}

void check_single() {
    // INPUT of one SINGLE from the console's standard input (each line ends with a newline).
    CHECK_TEXT("SINGLE '0'", input_console("0\n", K_SINGLE), "e0 0/00000000 left3");
    CHECK_TEXT("SINGLE '1'", input_console("1\n", K_SINGLE), "e0 1/3F800000 left3");
    CHECK_TEXT("SINGLE '-1'", input_console("-1\n", K_SINGLE), "e0 -1/BF800000 left3");
    CHECK_TEXT("SINGLE '1.5'", input_console("1.5\n", K_SINGLE), "e0 1.5/3FC00000 left3");
    CHECK_TEXT("SINGLE '-1.5'", input_console("-1.5\n", K_SINGLE), "e0 -1.5/BFC00000 left3");
    CHECK_TEXT("SINGLE '.5'", input_console(".5\n", K_SINGLE), "e0 0.5/3F000000 left3");
    CHECK_TEXT("SINGLE '-.5'", input_console("-.5\n", K_SINGLE), "e0 -0.5/BF000000 left3");
    CHECK_TEXT("SINGLE '5.'", input_console("5.\n", K_SINGLE), "e0 5/40A00000 left3");
    CHECK_TEXT("SINGLE '1e3'", input_console("1e3\n", K_SINGLE), "e0 1000/447A0000 left3");
    CHECK_TEXT("SINGLE '1E-3'", input_console("1E-3\n", K_SINGLE), "e0 0.0010000000474974513/3A83126F left3");
    CHECK_TEXT("SINGLE '1e+3'", input_console("1e+3\n", K_SINGLE), "e0 1000/447A0000 left3");
    CHECK_TEXT("SINGLE '1d5'", input_console("1d5\n", K_SINGLE), "e0 15/41700000 left3");
    CHECK_TEXT("SINGLE '1D-5'", input_console("1D-5\n", K_SINGLE), "e0 15/41700000 left3");
    CHECK_TEXT("SINGLE '1.5e'", input_console("1.5e\n", K_SINGLE), WINDOWS_OR("e0 0/00000000 left3", "e0 1.5/3FC00000 left3"));
    CHECK_TEXT("SINGLE '1e'", input_console("1e\n", K_SINGLE), WINDOWS_OR("e0 0/00000000 left3", "e0 1/3F800000 left3"));
    CHECK_TEXT("SINGLE '-1e-'", input_console("-1e-\n", K_SINGLE), WINDOWS_OR("e0 0/00000000 left3", "e0 -1/BF800000 left3"));
    CHECK_TEXT("SINGLE '3.402823E+38'", input_console("3.402823E+38\n", K_SINGLE), "e0 3.4028230607370965e+38/7F7FFFFD left3");
    CHECK_TEXT("SINGLE '3.402824E+38'", input_console("3.402824E+38\n", K_SINGLE), "e0 3402.823974609375/4554AD2F left3");
    CHECK_TEXT("SINGLE '-3.402823E+38'", input_console("-3.402823E+38\n", K_SINGLE), "e0 -3.4028230607370965e+38/FF7FFFFD left3");
    CHECK_TEXT("SINGLE '1.401298E-45'", input_console("1.401298E-45\n", K_SINGLE), "e0 1.4012984643248171e-45/00000001 left3");
    CHECK_TEXT("SINGLE '1E-46'", input_console("1E-46\n", K_SINGLE), "e0 9.9999997473787516e-05/38D1B717 left3");
    CHECK_TEXT("SINGLE '1.797693134862316D+308'", input_console("1.797693134862316D+308\n", K_SINGLE), "e0 1.797693133354187/3FE61ACF left3");
    CHECK_TEXT("SINGLE '1.8D+308'", input_console("1.8D+308\n", K_SINGLE), "e0 1.8308000564575195/3FEA57A8 left3");
    CHECK_TEXT("SINGLE '4.940656D-324'", input_console("4.940656D-324\n", K_SINGLE), "e0 4.9406561851501465/409E19DB left3");
    CHECK_TEXT("SINGLE '1D-330'", input_console("1D-330\n", K_SINGLE), "e0 1330/44A64000 left3");
    CHECK_TEXT("SINGLE '1.18973149535723176e+4932'", input_console("1.18973149535723176e+4932\n", K_SINGLE), "e0 11897.314453125/4639E542 left3");
    CHECK_TEXT("SINGLE '1e4933'", input_console("1e4933\n", K_SINGLE), "e0 10000/461C4000 left3");
    CHECK_TEXT("SINGLE '123456789012345678901234567890'", input_console("123456789012345678901234567890\n", K_SINGLE), "e0 1.2345678918272927e+29/6FC77488 left3");
    CHECK_TEXT("SINGLE '0.000000000000000000000000000001'", input_console("0.000000000000000000000000000001\n", K_SINGLE), "e0 1.0000000031710769e-30/0DA24260 left3");
    CHECK_TEXT("SINGLE '&H10'", input_console("&H10\n", K_SINGLE), "e0 16/41800000 left3");
    CHECK_TEXT("SINGLE '&B11'", input_console("&B11\n", K_SINGLE), "e0 3/40400000 left3");
    CHECK_TEXT("SINGLE 'abc'", input_console("abc\n", K_SINGLE), "e0 0/00000000 left3");
    CHECK_TEXT("SINGLE ''", input_console("\n", K_SINGLE), "e0 0/00000000 left3");
    CHECK_TEXT("SINGLE '1.2.3'", input_console("1.2.3\n", K_SINGLE), "e0 1.2300000190734863/3F9D70A4 left3");
    CHECK_TEXT("SINGLE '1e1e1'", input_console("1e1e1\n", K_SINGLE), "e0 99999997952/51BA43B7 left3");
    CHECK_TEXT("SINGLE ' 2.5 '", input_console(" 2.5 \n", K_SINGLE), "e0 2.5/40200000 left3");
    CHECK_TEXT("SINGLE '+.5'", input_console("+.5\n", K_SINGLE), "e0 0.5/3F000000 left3");
    CHECK_TEXT("SINGLE '-0'", input_console("-0\n", K_SINGLE), "e0 0/00000000 left3");
    CHECK_TEXT("SINGLE '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_SINGLE), "e0 1.8446744073709552e+19/5F800000 left3");
    CHECK_TEXT("SINGLE '&H8000000000000000'", input_console("&H8000000000000000\n", K_SINGLE), "e0 9.2233720368547758e+18/5F000000 left3");
    CHECK_TEXT("SINGLE '&H123456789'", input_console("&H123456789\n", K_SINGLE), "e0 4886718464/4F91A2B4 left3");
}

void check_double() {
    // INPUT of one DOUBLE from the console's standard input (each line ends with a newline).
    CHECK_TEXT("DOUBLE '0'", input_console("0\n", K_DOUBLE), "e0 0/0000000000000000 left3");
    CHECK_TEXT("DOUBLE '1'", input_console("1\n", K_DOUBLE), "e0 1/3FF0000000000000 left3");
    CHECK_TEXT("DOUBLE '-1'", input_console("-1\n", K_DOUBLE), "e0 -1/BFF0000000000000 left3");
    CHECK_TEXT("DOUBLE '1.5'", input_console("1.5\n", K_DOUBLE), "e0 1.5/3FF8000000000000 left3");
    CHECK_TEXT("DOUBLE '-1.5'", input_console("-1.5\n", K_DOUBLE), "e0 -1.5/BFF8000000000000 left3");
    CHECK_TEXT("DOUBLE '.5'", input_console(".5\n", K_DOUBLE), "e0 0.5/3FE0000000000000 left3");
    CHECK_TEXT("DOUBLE '-.5'", input_console("-.5\n", K_DOUBLE), "e0 -0.5/BFE0000000000000 left3");
    CHECK_TEXT("DOUBLE '5.'", input_console("5.\n", K_DOUBLE), "e0 5/4014000000000000 left3");
    CHECK_TEXT("DOUBLE '1e3'", input_console("1e3\n", K_DOUBLE), "e0 1000/408F400000000000 left3");
    CHECK_TEXT("DOUBLE '1E-3'", input_console("1E-3\n", K_DOUBLE), "e0 0.001/3F50624DD2F1A9FC left3");
    CHECK_TEXT("DOUBLE '1e+3'", input_console("1e+3\n", K_DOUBLE), "e0 1000/408F400000000000 left3");
    CHECK_TEXT("DOUBLE '1d5'", input_console("1d5\n", K_DOUBLE), "e0 100000/40F86A0000000000 left3");
    CHECK_TEXT("DOUBLE '1D-5'", input_console("1D-5\n", K_DOUBLE), "e0 1.0000000000000001e-05/3EE4F8B588E368F1 left3");
    CHECK_TEXT("DOUBLE '1.5e'", input_console("1.5e\n", K_DOUBLE), WINDOWS_OR("e0 0/0000000000000000 left3", "e0 1.5/3FF8000000000000 left3"));
    CHECK_TEXT("DOUBLE '1e'", input_console("1e\n", K_DOUBLE), WINDOWS_OR("e0 0/0000000000000000 left3", "e0 1/3FF0000000000000 left3"));
    CHECK_TEXT("DOUBLE '-1e-'", input_console("-1e-\n", K_DOUBLE), WINDOWS_OR("e0 0/0000000000000000 left3", "e0 -1/BFF0000000000000 left3"));
    CHECK_TEXT("DOUBLE '3.402823E+38'", input_console("3.402823E+38\n", K_DOUBLE), "e0 3.4028229999999999e+38/47EFFFFF966AD924 left3");
    CHECK_TEXT("DOUBLE '3.402824E+38'", input_console("3.402824E+38\n", K_DOUBLE), "e0 3.4028239999999999e+38/47F000001A184366 left3");
    CHECK_TEXT("DOUBLE '-3.402823E+38'", input_console("-3.402823E+38\n", K_DOUBLE), "e0 -3.4028229999999999e+38/C7EFFFFF966AD924 left3");
    CHECK_TEXT("DOUBLE '1.401298E-45'", input_console("1.401298E-45\n", K_DOUBLE), "e0 1.401298e-45/369FFFFF4E1B278A left3");
    CHECK_TEXT("DOUBLE '1E-46'", input_console("1E-46\n", K_DOUBLE), "e0 1e-46/366244CE242C5561 left3");
    CHECK_TEXT("DOUBLE '1.797693134862316D+308'", input_console("1.797693134862316D+308\n", K_DOUBLE), "e0 inf/7FF0000000000000 left3");
    CHECK_TEXT("DOUBLE '1.8D+308'", input_console("1.8D+308\n", K_DOUBLE), "e0 1.8000000000000001e+30/4636B81D1A43B206 left3");
    CHECK_TEXT("DOUBLE '4.940656D-324'", input_console("4.940656D-324\n", K_DOUBLE), "e0 4.9406564584124654e-324/0000000000000001 left3");
    CHECK_TEXT("DOUBLE '1D-330'", input_console("1D-330\n", K_DOUBLE), "e0 1.0000000000000001e-33/3914C4E977BA1F5C left3");
    CHECK_TEXT("DOUBLE '1.18973149535723176e+4932'", input_console("1.18973149535723176e+4932\n", K_DOUBLE), "e0 1.1897314953572311e+49/4A2047EC1B6D638E left3");
    CHECK_TEXT("DOUBLE '1e4933'", input_console("1e4933\n", K_DOUBLE), "e0 9.9999999999999995e+48/4A1B5E7E08CA3A8F left3");
    CHECK_TEXT("DOUBLE '123456789012345678901234567890'", input_console("123456789012345678901234567890\n", K_DOUBLE), "e0 1.2345678901234568e+29/45F8EE90FF6C373E left3");
    CHECK_TEXT("DOUBLE '0.000000000000000000000000000001'", input_console("0.000000000000000000000000000001\n", K_DOUBLE), "e0 1.0000000000000001e-30/39B4484BFEEBC2A0 left3");
    CHECK_TEXT("DOUBLE '&H10'", input_console("&H10\n", K_DOUBLE), "e0 16/4030000000000000 left3");
    CHECK_TEXT("DOUBLE '&B11'", input_console("&B11\n", K_DOUBLE), "e0 3/4008000000000000 left3");
    CHECK_TEXT("DOUBLE 'abc'", input_console("abc\n", K_DOUBLE), "e0 0/0000000000000000 left3");
    CHECK_TEXT("DOUBLE ''", input_console("\n", K_DOUBLE), "e0 0/0000000000000000 left3");
    CHECK_TEXT("DOUBLE '1.2.3'", input_console("1.2.3\n", K_DOUBLE), "e0 1.23/3FF3AE147AE147AE left3");
    CHECK_TEXT("DOUBLE '1e1e1'", input_console("1e1e1\n", K_DOUBLE), "e0 100000000000/42374876E8000000 left3");
    CHECK_TEXT("DOUBLE ' 2.5 '", input_console(" 2.5 \n", K_DOUBLE), "e0 2.5/4004000000000000 left3");
    CHECK_TEXT("DOUBLE '+.5'", input_console("+.5\n", K_DOUBLE), "e0 0.5/3FE0000000000000 left3");
    CHECK_TEXT("DOUBLE '-0'", input_console("-0\n", K_DOUBLE), "e0 0/0000000000000000 left3");
    CHECK_TEXT("DOUBLE '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_DOUBLE), "e0 1.8446744073709552e+19/43F0000000000000 left3");
    CHECK_TEXT("DOUBLE '&H8000000000000000'", input_console("&H8000000000000000\n", K_DOUBLE), "e0 9.2233720368547758e+18/43E0000000000000 left3");
    CHECK_TEXT("DOUBLE '&H123456789'", input_console("&H123456789\n", K_DOUBLE), "e0 4886718345/41F2345678900000 left3");
}

void check_float() {
    // INPUT of one FLOAT from the console's standard input (each line ends with a newline).
    CHECK_TEXT("FLOAT '0'", input_console("0\n", K_FLOAT), "e0 0/00000000000000000000 left3");
    CHECK_TEXT("FLOAT '1'", input_console("1\n", K_FLOAT), "e0 1/3FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '-1'", input_console("-1\n", K_FLOAT), "e0 -1/BFFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '1.5'", input_console("1.5\n", K_FLOAT), "e0 1.5/3FFFC000000000000000 left3");
    CHECK_TEXT("FLOAT '-1.5'", input_console("-1.5\n", K_FLOAT), "e0 -1.5/BFFFC000000000000000 left3");
    CHECK_TEXT("FLOAT '.5'", input_console(".5\n", K_FLOAT), "e0 0.5/3FFE8000000000000000 left3");
    CHECK_TEXT("FLOAT '-.5'", input_console("-.5\n", K_FLOAT), "e0 -0.5/BFFE8000000000000000 left3");
    CHECK_TEXT("FLOAT '5.'", input_console("5.\n", K_FLOAT), "e0 5/4001A000000000000000 left3");
    CHECK_TEXT("FLOAT '1e3'", input_console("1e3\n", K_FLOAT), "e0 1000/4008FA00000000000000 left3");
    CHECK_TEXT("FLOAT '1E-3'", input_console("1E-3\n", K_FLOAT), "e0 0.001/3FF583126E978D4FE000 left3");
    CHECK_TEXT("FLOAT '1e+3'", input_console("1e+3\n", K_FLOAT), "e0 1000/4008FA00000000000000 left3");
    CHECK_TEXT("FLOAT '1d5'", input_console("1d5\n", K_FLOAT), "e0 100000/400FC350000000000000 left3");
    CHECK_TEXT("FLOAT '1D-5'", input_console("1D-5\n", K_FLOAT), "e0 1.0000000000000001e-05/3FEEA7C5AC471B478800 left3");
    CHECK_TEXT("FLOAT '1.5e'", input_console("1.5e\n", K_FLOAT), "e0 1.5/3FFFC000000000000000 left3");
    CHECK_TEXT("FLOAT '1e'", input_console("1e\n", K_FLOAT), "e0 1/3FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '-1e-'", input_console("-1e-\n", K_FLOAT), "e0 -1/BFFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '3.402823E+38'", input_console("3.402823E+38\n", K_FLOAT), "e0 3.4028229999999999e+38/407EFFFFFCB356C92000 left3");
    CHECK_TEXT("FLOAT '3.402824E+38'", input_console("3.402824E+38\n", K_FLOAT), "e0 3.4028239999999999e+38/407F800000D0C21B3000 left3");
    CHECK_TEXT("FLOAT '-3.402823E+38'", input_console("-3.402823E+38\n", K_FLOAT), "e0 -3.4028229999999999e+38/C07EFFFFFCB356C92000 left3");
    CHECK_TEXT("FLOAT '1.401298E-45'", input_console("1.401298E-45\n", K_FLOAT), "e0 1.401298e-45/3F69FFFFFA70D93C5000 left3");
    CHECK_TEXT("FLOAT '1E-46'", input_console("1E-46\n", K_FLOAT), "e0 1e-46/3F669226712162AB0800 left3");
    CHECK_TEXT("FLOAT '1.797693134862316D+308'", input_console("1.797693134862316D+308\n", K_FLOAT), "e0 inf/7FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '1.8D+308'", input_console("1.8D+308\n", K_FLOAT), "e0 inf/7FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '4.940656D-324'", input_console("4.940656D-324\n", K_FLOAT), "e0 4.9406564584124654e-324/3BCD8000000000000000 left3");
    CHECK_TEXT("FLOAT '1D-330'", input_console("1D-330\n", K_FLOAT), "e0 0/00000000000000000000 left3");
    CHECK_TEXT("FLOAT '1.18973149535723176e+4932'", input_console("1.18973149535723176e+4932\n", K_FLOAT), "e0 inf/7FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '1e4933'", input_console("1e4933\n", K_FLOAT), "e0 inf/7FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT '123456789012345678901234567890'", input_console("123456789012345678901234567890\n", K_FLOAT), "e0 1.2345678901234568e+29/405FC77487FB61B9F000 left3");
    CHECK_TEXT("FLOAT '0.000000000000000000000000000001'", input_console("0.000000000000000000000000000001\n", K_FLOAT), "e0 1.0000000000000001e-30/3F9BA2425FF75E150000 left3");
    CHECK_TEXT("FLOAT '&H10'", input_console("&H10\n", K_FLOAT), "e0 16/40038000000000000000 left3");
    CHECK_TEXT("FLOAT '&B11'", input_console("&B11\n", K_FLOAT), "e0 3/4000C000000000000000 left3");
    CHECK_TEXT("FLOAT 'abc'", input_console("abc\n", K_FLOAT), "e0 0/00000000000000000000 left3");
    CHECK_TEXT("FLOAT ''", input_console("\n", K_FLOAT), "e0 0/00000000000000000000 left3");
    CHECK_TEXT("FLOAT '1.2.3'", input_console("1.2.3\n", K_FLOAT), "e0 1.23/3FFF9D70A3D70A3D7000 left3");
    CHECK_TEXT("FLOAT '1e1e1'", input_console("1e1e1\n", K_FLOAT), "e0 100000000000/4023BA43B74000000000 left3");
    CHECK_TEXT("FLOAT ' 2.5 '", input_console(" 2.5 \n", K_FLOAT), "e0 2.5/4000A000000000000000 left3");
    CHECK_TEXT("FLOAT '+.5'", input_console("+.5\n", K_FLOAT), "e0 0.5/3FFE8000000000000000 left3");
    CHECK_TEXT("FLOAT '-0'", input_console("-0\n", K_FLOAT), "e0 0/00000000000000000000 left3");
    CHECK_TEXT("FLOAT '&HFFFFFFFFFFFFFFFF'", input_console("&HFFFFFFFFFFFFFFFF\n", K_FLOAT), "e0 1.8446744073709552e+19/403EFFFFFFFFFFFFFFFF left3");
    CHECK_TEXT("FLOAT '&H8000000000000000'", input_console("&H8000000000000000\n", K_FLOAT), "e0 9.2233720368547758e+18/403E8000000000000000 left3");
    CHECK_TEXT("FLOAT '&H123456789'", input_console("&H123456789\n", K_FLOAT), "e0 4886718345/401F91A2B3C480000000 left3");
    // QB64Rust's own: 1,500 digits before and after the point, where QB64pe's code writes past a buffer of 1,024.
    std::string zeros(1499, '0');
    CHECK_TEXT("FLOAT 1500 digits", input_console("1" + zeros + "\n", K_FLOAT), "e0 inf/7FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT 1500 digits E-1499", input_console("1" + zeros + "E-1499\n", K_FLOAT), "e0 1/3FFF8000000000000000 left3");
    CHECK_TEXT("FLOAT 1500 digits after the point", input_console(".5" + zeros + "\n", K_FLOAT), "e0 0.5/3FFE8000000000000000 left3");
}

void check_string() {
    // INPUT of one STRING from the console's standard input (each line ends with a newline).
    CHECK_TEXT("STRING 'hello'", input_console("hello\n", K_STRING), "e0 \"hello\" left3");
    CHECK_TEXT("STRING ''", input_console("\n", K_STRING), "e0 \"\" left3");
    CHECK_TEXT("STRING '  lead'", input_console("  lead\n", K_STRING), "e0 \"  lead\" left3");
    CHECK_TEXT("STRING 'trail  '", input_console("trail  \n", K_STRING), "e0 \"trail  \" left3");
    CHECK_TEXT("STRING 'a,b'", input_console("a,b\n", K_STRING), "e0 \"ab\" left3");
    CHECK_TEXT("STRING '\"quoted\"'", input_console("\"quoted\"\n", K_STRING), "e0 \"quoted\" left3");
    CHECK_TEXT("STRING '\"a,b\"'", input_console("\"a,b\"\n", K_STRING), "e0 \"a,b\" left3");
    CHECK_TEXT("STRING '\"unterminated'", input_console("\"unterminated\n", K_STRING), "e0 \"unterminated\" left3");
    CHECK_TEXT("STRING '\"q\"x'", input_console("\"q\"x\n", K_STRING), "e0 \"q\" left3");
    CHECK_TEXT("STRING 'x\"q\"'", input_console("x\"q\"\n", K_STRING), "e0 \"x\"q\"\" left3");
    CHECK_TEXT("STRING '\"\"'", input_console("\"\"\n", K_STRING), "e0 \"\" left3");
    CHECK_TEXT("STRING 'abcdefgh'", input_console("abcdefgh\n", K_STRING), "e0 \"abcdefgh\" left3");
    CHECK_TEXT("STRING 'ab'", input_console("ab\n", K_STRING), "e0 \"ab\" left3");
    CHECK_TEXT("STRING 'tab\\there'", input_console("tab\there\n", K_STRING), "e0 \"tab     here\" left3");
    CHECK_TEXT("STRING '\"  spaced  \"'", input_console("\"  spaced  \"\n", K_STRING), "e0 \"  spaced  \" left3");
}

void check_fixed4() {
    // INPUT of one FIXED4 from the console's standard input (each line ends with a newline).
    CHECK_TEXT("FIXED4 'hello'", input_console("hello\n", K_FIXED4), "e0 \"hell\" left3");
    CHECK_TEXT("FIXED4 ''", input_console("\n", K_FIXED4), "e0 \"    \" left3");
    CHECK_TEXT("FIXED4 '  lead'", input_console("  lead\n", K_FIXED4), "e0 \"  le\" left3");
    CHECK_TEXT("FIXED4 'trail  '", input_console("trail  \n", K_FIXED4), "e0 \"trai\" left3");
    CHECK_TEXT("FIXED4 'a,b'", input_console("a,b\n", K_FIXED4), "e0 \"ab  \" left3");
    CHECK_TEXT("FIXED4 '\"quoted\"'", input_console("\"quoted\"\n", K_FIXED4), "e0 \"quot\" left3");
    CHECK_TEXT("FIXED4 '\"a,b\"'", input_console("\"a,b\"\n", K_FIXED4), "e0 \"a,b \" left3");
    CHECK_TEXT("FIXED4 '\"unterminated'", input_console("\"unterminated\n", K_FIXED4), "e0 \"unte\" left3");
    CHECK_TEXT("FIXED4 '\"q\"x'", input_console("\"q\"x\n", K_FIXED4), "e0 \"q   \" left3");
    CHECK_TEXT("FIXED4 'x\"q\"'", input_console("x\"q\"\n", K_FIXED4), "e0 \"x\"q\"\" left3");
    CHECK_TEXT("FIXED4 '\"\"'", input_console("\"\"\n", K_FIXED4), "e0 \"    \" left3");
    CHECK_TEXT("FIXED4 'abcdefgh'", input_console("abcdefgh\n", K_FIXED4), "e0 \"abcd\" left3");
    CHECK_TEXT("FIXED4 'ab'", input_console("ab\n", K_FIXED4), "e0 \"ab  \" left3");
    CHECK_TEXT("FIXED4 'tab\\there'", input_console("tab\there\n", K_FIXED4), "e0 \"tab \" left3");
    CHECK_TEXT("FIXED4 '\"  spaced  \"'", input_console("\"  spaced  \"\n", K_FIXED4), "e0 \"  sp\" left3");
}

void check_line() {
    // INPUT of one LINE from the console's standard input (each line ends with a newline).
    CHECK_TEXT("LINE 'hello'", input_console("hello\n", K_LINE), "e0 \"hello\" left3");
    CHECK_TEXT("LINE ''", input_console("\n", K_LINE), "e0 \"\" left3");
    CHECK_TEXT("LINE '  lead'", input_console("  lead\n", K_LINE), "e0 \"  lead\" left3");
    CHECK_TEXT("LINE 'trail  '", input_console("trail  \n", K_LINE), "e0 \"trail  \" left3");
    CHECK_TEXT("LINE 'a,b'", input_console("a,b\n", K_LINE), "e0 \"a,b\" left3");
    CHECK_TEXT("LINE '\"quoted\"'", input_console("\"quoted\"\n", K_LINE), "e0 \"\"quoted\"\" left3");
    CHECK_TEXT("LINE '\"a,b\"'", input_console("\"a,b\"\n", K_LINE), "e0 \"\"a,b\"\" left3");
    CHECK_TEXT("LINE '\"unterminated'", input_console("\"unterminated\n", K_LINE), "e0 \"\"unterminated\" left3");
    CHECK_TEXT("LINE '\"q\"x'", input_console("\"q\"x\n", K_LINE), "e0 \"\"q\"x\" left3");
    CHECK_TEXT("LINE 'x\"q\"'", input_console("x\"q\"\n", K_LINE), "e0 \"x\"q\"\" left3");
    CHECK_TEXT("LINE '\"\"'", input_console("\"\"\n", K_LINE), "e0 \"\"\"\" left3");
    CHECK_TEXT("LINE 'abcdefgh'", input_console("abcdefgh\n", K_LINE), "e0 \"abcdefgh\" left3");
    CHECK_TEXT("LINE 'ab'", input_console("ab\n", K_LINE), "e0 \"ab\" left3");
    CHECK_TEXT("LINE 'tab\\there'", input_console("tab\there\n", K_LINE), "e0 \"tab     here\" left3");
    CHECK_TEXT("LINE '\"  spaced  \"'", input_console("\"  spaced  \"\n", K_LINE), "e0 \"\"  spaced  \"\" left3");
}

void check_lists() {
    // INPUT of two or three variables: commas, too few and too many values, quotes.
    CHECK_TEXT("INTEGER, INTEGER '1,2'", input_console("1,2\n", K_INTEGER, K_INTEGER), "e0 1 2 left3");
    CHECK_TEXT("INTEGER, INTEGER '1'", input_console("1\n", K_INTEGER, K_INTEGER), "e0 1 0 left3");
    CHECK_TEXT("INTEGER, INTEGER '1,2,3'", input_console("1,2,3\n", K_INTEGER, K_INTEGER), "e0 1 23 left3");
    CHECK_TEXT("INTEGER, INTEGER '1,'", input_console("1,\n", K_INTEGER, K_INTEGER), "e0 1 0 left3");
    CHECK_TEXT("INTEGER, INTEGER ',2'", input_console(",2\n", K_INTEGER, K_INTEGER), "e0 0 2 left3");
    CHECK_TEXT("INTEGER, INTEGER ','", input_console(",\n", K_INTEGER, K_INTEGER), "e0 0 0 left3");
    CHECK_TEXT("INTEGER, STRING '5,hello'", input_console("5,hello\n", K_INTEGER, K_STRING), "e0 5 \"hello\" left3");
    CHECK_TEXT("INTEGER, STRING '5,\"a,b\"'", input_console("5,\"a,b\"\n", K_INTEGER, K_STRING), "e0 5 \"a,b\" left3");
    CHECK_TEXT("STRING, INTEGER '\"a,b\",5'", input_console("\"a,b\",5\n", K_STRING, K_INTEGER), "e0 \"a,b\" 5 left3");
    CHECK_TEXT("STRING, INTEGER '\"a\" ,5'", input_console("\"a\" ,5\n", K_STRING, K_INTEGER), "e0 \"a\" 5 left3");
    CHECK_TEXT("STRING, INTEGER '\"a\"x,5'", input_console("\"a\"x,5\n", K_STRING, K_INTEGER), "e0 \"a\" 5 left3");
    CHECK_TEXT("STRING, STRING, STRING 'x, y ,z'", input_console("x, y ,z\n", K_STRING, K_STRING, K_STRING), "e0 \"x\" \" y \" \"z\" left3");
    CHECK_TEXT("SINGLE, DOUBLE, LONG '1.5,2.5,3'", input_console("1.5,2.5,3\n", K_SINGLE, K_DOUBLE, K_LONG), "e0 1.5/3FC00000 2.5/4004000000000000 3 left3");
    CHECK_TEXT("STRING, FIXED4 '1,2'", input_console("1,2\n", K_STRING, K_FIXED4), "e0 \"1\" \"2   \" left3");
    CHECK_TEXT("FIXED4, FIXED4 'abcdef,ghijkl'", input_console("abcdef,ghijkl\n", K_FIXED4, K_FIXED4), "e0 \"abcd\" \"ghij\" left3");
    CHECK_TEXT("UBYTE, INTEGER, LONG '&HFF,&O17,&B11'", input_console("&HFF,&O17,&B11\n", K_UBYTE, K_INTEGER, K_LONG), "e0 255 15 3 left3");
    CHECK_TEXT("UBYTE, INTEGER '300,1'", input_console("300,1\n", K_UBYTE, K_INTEGER), "e0 30 1 left3");
    CHECK_TEXT("INTEGER, INTEGER, INTEGER '1,,3'", input_console("1,,3\n", K_INTEGER, K_INTEGER, K_INTEGER), "e0 1 0 3 left3");
    // The last line has no newline; a CR LF line end; nothing but a newline.
    // QB64Rust's own (utf8-input): a last line without a newline is taken as ended, and input that has
    // ended is error 62, Input past end of file; QB64pe waits for more forever (not recorded).
    CHECK_TEXT("no newline at the end", input_raw("12", K_INTEGER), "e0 12");
    CHECK_TEXT("no newline at the end of a list", input_raw("3,ab", K_LONG, K_STRING), "e0 3 \"ab\"");
    CHECK_TEXT("nothing left to read", input_raw("", K_INTEGER), "e62 0");
    CHECK_TEXT("nothing left to read into a string", input_raw("", K_STRING), "e62 \"\"");
    CHECK_TEXT("CR LF", input_console("12\r\n", K_INTEGER), "e0 12 left4");
    CHECK_TEXT("CR LF into a string", input_console("ab\r\n", K_STRING), "e0 \"ab\" left4");
}

void check_keys() {
    // INPUT on a text image and graphics images, from typed keys (the keyboard buffer).
    CHECK_TEXT("mode 0 INTEGER '12\\r'", input_keys(0, "12\r", K_INTEGER), "e0 12 x1 y2 [12|]");
    CHECK_TEXT("mode 0 INTEGER '1x2\\r'", input_keys(0, "1x2\r", K_INTEGER), "e0 12 x1 y2 [12|]");
    CHECK_TEXT("mode 0 INTEGER '12\\x083\\r'", input_keys(0, "12\b3\r", K_INTEGER), "e0 13 x1 y2 [13|]");
    CHECK_TEXT("mode 0 INTEGER '\\x08\\x085\\r'", input_keys(0, "\b\b5\r", K_INTEGER), "e0 5 x1 y2 [5|]");
    CHECK_TEXT("mode 0 INTEGER '99999\\r'", input_keys(0, "99999\r", K_INTEGER), "e0 9999 x1 y2 [9999|]");
    CHECK_TEXT("mode 0 INTEGER '-\\r'", input_keys(0, "-\r", K_INTEGER), "e0 0 x1 y2 [-|]");
    CHECK_TEXT("mode 0 INTEGER '&H\\r'", input_keys(0, "&H\r", K_INTEGER), "e0 0 x1 y2 [&H|]");
    CHECK_TEXT("mode 0 SINGLE '1.5\\r'", input_keys(0, "1.5\r", K_SINGLE), "e0 1.5/3FC00000 x1 y2 [1.5|]");
    CHECK_TEXT("mode 0 DOUBLE '1e\\r'", input_keys(0, "1e\r", K_DOUBLE), WINDOWS_OR("e0 0/0000000000000000 x1 y2 [1e|]", "e0 1/3FF0000000000000 x1 y2 [1e|]"));
    CHECK_TEXT("mode 0 STRING 'abc\\r'", input_keys(0, "abc\r", K_STRING), "e0 \"abc\" x1 y2 [abc|]");
    CHECK_TEXT("mode 0 STRING 'a,b\\r'", input_keys(0, "a,b\r", K_STRING), "e0 \"ab\" x1 y2 [ab|]");
    CHECK_TEXT("mode 0 LINE 'a,b\\r'", input_keys(0, "a,b\r", K_LINE), "e0 \"a,b\" x1 y2 [a,b|]");
    CHECK_TEXT("mode 0 STRING '\"q,r\"\\r'", input_keys(0, "\"q,r\"\r", K_STRING), "e0 \"q,r\" x1 y2 [\"q,r\"|]");
    CHECK_TEXT("mode 0 STRING 'ab\\tc\\r'", input_keys(0, "ab\tc\r", K_STRING), "e0 \"ab      c\" x1 y2 [ab      c|]");
    CHECK_TEXT("mode 0 FIXED4 'abcdef\\r'", input_keys(0, "abcdef\r", K_FIXED4), "e0 \"abcd\" x1 y2 [abcd|]");
    CHECK_TEXT("mode 0 STRING 'x\\x00Ky\\r'", input_keys(0, std::string("x\000Ky\r", 5), K_STRING), "e0 \"xy\" x1 y2 [xy|]");
    CHECK_TEXT("mode 0 STRING '\\x07a\\r'", input_keys(0, "\007a\r", K_STRING), "e0 \"a\" x1 y2 [a|]");
    CHECK_TEXT("mode 0 INTEGER '1,2\\r3\\r'", input_keys(0, "1,2\r3\r", K_INTEGER), "e0 12 x1 y2 [12|]");
    CHECK_TEXT("mode 0 STRING 'a\\x1db\\r'", input_keys(0, "a\035b\r", K_STRING), "e0 \"ab\" x1 y2 [ab|]");
    CHECK_TEXT("mode 0 STRING 'a\\x0bb\\x0cc\\r'", input_keys(0, "a\013b\014c\r", K_STRING), "e0 \"abc\" x1 y2 [abc|]");
    CHECK_TEXT("mode 0 STRING 'a\\x1c\\x1e\\x1fb\\r'", input_keys(0, "a\034\036\037b\r", K_STRING), "e0 \"ab\" x1 y2 [ab|]");
    CHECK_TEXT("mode 0 STRING 'a\\nb\\r'", input_keys(0, "a\nb\r", K_STRING), "e0 \"ab\" x1 y2 [ab|]");
    CHECK_TEXT("mode 0 STRING 'abc\\x08\\x08\\x08z\\r'", input_keys(0, "abc\b\b\bz\r", K_STRING), "e0 \"z\" x1 y2 [z|]");
    CHECK_TEXT("mode 13 INTEGER '12\\r'", input_keys(13, "12\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 13 INTEGER '1x2\\r'", input_keys(13, "1x2\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 13 INTEGER '12\\x083\\r'", input_keys(13, "12\b3\r", K_INTEGER), "e0 13 x1 y2");
    CHECK_TEXT("mode 13 INTEGER '\\x08\\x085\\r'", input_keys(13, "\b\b5\r", K_INTEGER), "e0 5 x1 y2");
    CHECK_TEXT("mode 13 INTEGER '99999\\r'", input_keys(13, "99999\r", K_INTEGER), "e0 9999 x1 y2");
    CHECK_TEXT("mode 13 INTEGER '-\\r'", input_keys(13, "-\r", K_INTEGER), "e0 0 x1 y2");
    CHECK_TEXT("mode 13 INTEGER '&H\\r'", input_keys(13, "&H\r", K_INTEGER), "e0 0 x1 y2");
    CHECK_TEXT("mode 13 SINGLE '1.5\\r'", input_keys(13, "1.5\r", K_SINGLE), "e0 1.5/3FC00000 x1 y2");
    CHECK_TEXT("mode 13 DOUBLE '1e\\r'", input_keys(13, "1e\r", K_DOUBLE), WINDOWS_OR("e0 0/0000000000000000 x1 y2", "e0 1/3FF0000000000000 x1 y2"));
    CHECK_TEXT("mode 13 STRING 'abc\\r'", input_keys(13, "abc\r", K_STRING), "e0 \"abc\" x1 y2");
    CHECK_TEXT("mode 13 STRING 'a,b\\r'", input_keys(13, "a,b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 13 LINE 'a,b\\r'", input_keys(13, "a,b\r", K_LINE), "e0 \"a,b\" x1 y2");
    CHECK_TEXT("mode 13 STRING '\"q,r\"\\r'", input_keys(13, "\"q,r\"\r", K_STRING), "e0 \"q,r\" x1 y2");
    CHECK_TEXT("mode 13 STRING 'ab\\tc\\r'", input_keys(13, "ab\tc\r", K_STRING), "e0 \"ab      c\" x1 y2");
    CHECK_TEXT("mode 13 FIXED4 'abcdef\\r'", input_keys(13, "abcdef\r", K_FIXED4), "e0 \"abcd\" x1 y2");
    CHECK_TEXT("mode 13 STRING 'x\\x00Ky\\r'", input_keys(13, std::string("x\000Ky\r", 5), K_STRING), "e0 \"xy\" x1 y2");
    CHECK_TEXT("mode 13 STRING '\\x07a\\r'", input_keys(13, "\007a\r", K_STRING), "e0 \"a\" x1 y2");
    CHECK_TEXT("mode 13 INTEGER '1,2\\r3\\r'", input_keys(13, "1,2\r3\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 13 STRING 'a\\x1db\\r'", input_keys(13, "a\035b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 13 STRING 'a\\x0bb\\x0cc\\r'", input_keys(13, "a\013b\014c\r", K_STRING), "e0 \"abc\" x1 y2");
    CHECK_TEXT("mode 13 STRING 'a\\x1c\\x1e\\x1fb\\r'", input_keys(13, "a\034\036\037b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 13 STRING 'a\\nb\\r'", input_keys(13, "a\nb\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 13 STRING 'abc\\x08\\x08\\x08z\\r'", input_keys(13, "abc\b\b\bz\r", K_STRING), "e0 \"z\" x1 y2");
    CHECK_TEXT("mode 256 INTEGER '12\\r'", input_keys(256, "12\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 256 INTEGER '1x2\\r'", input_keys(256, "1x2\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 256 INTEGER '12\\x083\\r'", input_keys(256, "12\b3\r", K_INTEGER), "e0 13 x1 y2");
    CHECK_TEXT("mode 256 INTEGER '\\x08\\x085\\r'", input_keys(256, "\b\b5\r", K_INTEGER), "e0 5 x1 y2");
    CHECK_TEXT("mode 256 INTEGER '99999\\r'", input_keys(256, "99999\r", K_INTEGER), "e0 9999 x1 y2");
    CHECK_TEXT("mode 256 INTEGER '-\\r'", input_keys(256, "-\r", K_INTEGER), "e0 0 x1 y2");
    CHECK_TEXT("mode 256 INTEGER '&H\\r'", input_keys(256, "&H\r", K_INTEGER), "e0 0 x1 y2");
    CHECK_TEXT("mode 256 SINGLE '1.5\\r'", input_keys(256, "1.5\r", K_SINGLE), "e0 1.5/3FC00000 x1 y2");
    CHECK_TEXT("mode 256 DOUBLE '1e\\r'", input_keys(256, "1e\r", K_DOUBLE), WINDOWS_OR("e0 0/0000000000000000 x1 y2", "e0 1/3FF0000000000000 x1 y2"));
    CHECK_TEXT("mode 256 STRING 'abc\\r'", input_keys(256, "abc\r", K_STRING), "e0 \"abc\" x1 y2");
    CHECK_TEXT("mode 256 STRING 'a,b\\r'", input_keys(256, "a,b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 256 LINE 'a,b\\r'", input_keys(256, "a,b\r", K_LINE), "e0 \"a,b\" x1 y2");
    CHECK_TEXT("mode 256 STRING '\"q,r\"\\r'", input_keys(256, "\"q,r\"\r", K_STRING), "e0 \"q,r\" x1 y2");
    CHECK_TEXT("mode 256 STRING 'ab\\tc\\r'", input_keys(256, "ab\tc\r", K_STRING), "e0 \"ab      c\" x1 y2");
    CHECK_TEXT("mode 256 FIXED4 'abcdef\\r'", input_keys(256, "abcdef\r", K_FIXED4), "e0 \"abcd\" x1 y2");
    CHECK_TEXT("mode 256 STRING 'x\\x00Ky\\r'", input_keys(256, std::string("x\000Ky\r", 5), K_STRING), "e0 \"xy\" x1 y2");
    CHECK_TEXT("mode 256 STRING '\\x07a\\r'", input_keys(256, "\007a\r", K_STRING), "e0 \"a\" x1 y2");
    CHECK_TEXT("mode 256 INTEGER '1,2\\r3\\r'", input_keys(256, "1,2\r3\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 256 STRING 'a\\x1db\\r'", input_keys(256, "a\035b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 256 STRING 'a\\x0bb\\x0cc\\r'", input_keys(256, "a\013b\014c\r", K_STRING), "e0 \"abc\" x1 y2");
    CHECK_TEXT("mode 256 STRING 'a\\x1c\\x1e\\x1fb\\r'", input_keys(256, "a\034\036\037b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 256 STRING 'a\\nb\\r'", input_keys(256, "a\nb\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 256 STRING 'abc\\x08\\x08\\x08z\\r'", input_keys(256, "abc\b\b\bz\r", K_STRING), "e0 \"z\" x1 y2");
    CHECK_TEXT("mode 32 INTEGER '12\\r'", input_keys(32, "12\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 32 INTEGER '1x2\\r'", input_keys(32, "1x2\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 32 INTEGER '12\\x083\\r'", input_keys(32, "12\b3\r", K_INTEGER), "e0 13 x1 y2");
    CHECK_TEXT("mode 32 INTEGER '\\x08\\x085\\r'", input_keys(32, "\b\b5\r", K_INTEGER), "e0 5 x1 y2");
    CHECK_TEXT("mode 32 INTEGER '99999\\r'", input_keys(32, "99999\r", K_INTEGER), "e0 9999 x1 y2");
    CHECK_TEXT("mode 32 INTEGER '-\\r'", input_keys(32, "-\r", K_INTEGER), "e0 0 x1 y2");
    CHECK_TEXT("mode 32 INTEGER '&H\\r'", input_keys(32, "&H\r", K_INTEGER), "e0 0 x1 y2");
    CHECK_TEXT("mode 32 SINGLE '1.5\\r'", input_keys(32, "1.5\r", K_SINGLE), "e0 1.5/3FC00000 x1 y2");
    CHECK_TEXT("mode 32 DOUBLE '1e\\r'", input_keys(32, "1e\r", K_DOUBLE), WINDOWS_OR("e0 0/0000000000000000 x1 y2", "e0 1/3FF0000000000000 x1 y2"));
    CHECK_TEXT("mode 32 STRING 'abc\\r'", input_keys(32, "abc\r", K_STRING), "e0 \"abc\" x1 y2");
    CHECK_TEXT("mode 32 STRING 'a,b\\r'", input_keys(32, "a,b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 32 LINE 'a,b\\r'", input_keys(32, "a,b\r", K_LINE), "e0 \"a,b\" x1 y2");
    CHECK_TEXT("mode 32 STRING '\"q,r\"\\r'", input_keys(32, "\"q,r\"\r", K_STRING), "e0 \"q,r\" x1 y2");
    CHECK_TEXT("mode 32 STRING 'ab\\tc\\r'", input_keys(32, "ab\tc\r", K_STRING), "e0 \"ab      c\" x1 y2");
    CHECK_TEXT("mode 32 FIXED4 'abcdef\\r'", input_keys(32, "abcdef\r", K_FIXED4), "e0 \"abcd\" x1 y2");
    CHECK_TEXT("mode 32 STRING 'x\\x00Ky\\r'", input_keys(32, std::string("x\000Ky\r", 5), K_STRING), "e0 \"xy\" x1 y2");
    CHECK_TEXT("mode 32 STRING '\\x07a\\r'", input_keys(32, "\007a\r", K_STRING), "e0 \"a\" x1 y2");
    CHECK_TEXT("mode 32 INTEGER '1,2\\r3\\r'", input_keys(32, "1,2\r3\r", K_INTEGER), "e0 12 x1 y2");
    CHECK_TEXT("mode 32 STRING 'a\\x1db\\r'", input_keys(32, "a\035b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 32 STRING 'a\\x0bb\\x0cc\\r'", input_keys(32, "a\013b\014c\r", K_STRING), "e0 \"abc\" x1 y2");
    CHECK_TEXT("mode 32 STRING 'a\\x1c\\x1e\\x1fb\\r'", input_keys(32, "a\034\036\037b\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 32 STRING 'a\\nb\\r'", input_keys(32, "a\nb\r", K_STRING), "e0 \"ab\" x1 y2");
    CHECK_TEXT("mode 32 STRING 'abc\\x08\\x08\\x08z\\r'", input_keys(32, "abc\b\b\bz\r", K_STRING), "e0 \"z\" x1 y2");
    CHECK_TEXT("no newline after it", input_keys(0, "5\r", K_INTEGER, 0), "e0 5 x2 y1 [5|]");
    CHECK_TEXT("a line wraps", input_keys(0, "wwwww\r", K_STRING, 1, 78), "e0 \"wwwww\" x1 y3 [                                                                             www|ww]");
    CHECK_TEXT("a line wraps, then backspace", input_keys(0, "wwwww\b\b\b\r", K_STRING, 1, 78), "e0 \"ww\" x1 y2 [                                                                             ww|]");
    CHECK_TEXT("a number wraps", input_keys(13, "123456\r", K_LONG, 1, 38), "e0 123456 x1 y3");
    // QB64Rust's own: &H typed into an INT64 and a UINT64 takes every digit up to 64 bits (QB64pe: as the stack held).
    CHECK_TEXT("mode 0 INT64 '&HFFFFFFFFFFF\\r'", input_keys(0, "&HFFFFFFFFFFF\r", K_INT64), "e0 17592186044415 x1 y2 [&HFFFFFFFFFFF|]");
    CHECK_TEXT("mode 0 UINT64 '&H123456789AB\\r'", input_keys(0, "&H123456789AB\r", K_UINT64), "e0 1250999896491 x1 y2 [&H123456789AB|]");
}

void check_hexoct() {
    // hexoct2uint64: 1 hex, 2 octal, 3 binary, 0 not a number; the value it found.
    CHECK_TEXT("hexoct ''", hexoct(""), "1 0");
    CHECK_TEXT("hexoct '&'", hexoct("&"), "1 0");
    CHECK_TEXT("hexoct 'x'", hexoct("x"), "0 0");
    CHECK_TEXT("hexoct '&H'", hexoct("&H"), "1 0");
    CHECK_TEXT("hexoct '&h1f'", hexoct("&h1f"), "1 31");
    CHECK_TEXT("hexoct '&O'", hexoct("&O"), "2 0");
    CHECK_TEXT("hexoct '&o17'", hexoct("&o17"), "2 15");
    CHECK_TEXT("hexoct '&B'", hexoct("&B"), "3 0");
    CHECK_TEXT("hexoct '&b101'", hexoct("&b101"), "3 5");
    CHECK_TEXT("hexoct '&X1'", hexoct("&X1"), "0 0");
    CHECK_TEXT("hexoct '&HFFFFFFFFFFFFFFFF'", hexoct("&HFFFFFFFFFFFFFFFF"), "1 18446744073709551615");
    CHECK_TEXT("hexoct '&H10000000000000000'", hexoct("&H10000000000000000"), "0 0");
    CHECK_TEXT("hexoct '&HG'", hexoct("&HG"), "0 0");
    CHECK_TEXT("hexoct '&O1777777777777777777777'", hexoct("&O1777777777777777777777"), "2 18446744073709551615");
    CHECK_TEXT("hexoct '&O2777777777777777777777'", hexoct("&O2777777777777777777777"), "0 0");
    CHECK_TEXT("hexoct '&O17777777777777777777777'", hexoct("&O17777777777777777777777"), "0 0");
    CHECK_TEXT("hexoct '&O8'", hexoct("&O8"), "0 0");
    CHECK_TEXT("hexoct '&B1111111111111111111111111111111111111111111111111111111111111111'", hexoct("&B1111111111111111111111111111111111111111111111111111111111111111"), "3 18446744073709551615");
    CHECK_TEXT("hexoct '&B11111111111111111111111111111111111111111111111111111111111111111'", hexoct("&B11111111111111111111111111111111111111111111111111111111111111111"), "0 0");
    CHECK_TEXT("hexoct '&B2'", hexoct("&B2"), "0 0");
    CHECK_TEXT("hexoct '&Hff'", hexoct("&Hff"), "1 255");
    // INPUT from the console printed what it read on standard output: end its line before the summary.
    remove(stdin_file()); fputs("\n", stdout); fflush(stdout);
}

// RANDOMIZE without a seed: the seed typed fills the middle 16 bits of RND's seed, and its low byte stays.
std::string randomize(const std::string &seed) {
    feed(seed, 1);
    rnd_seed = 0x555501AB;
    sub_randomize_prompt();
    return "e" + std::to_string(libqb_test::take_error()) + " " + std::to_string(rnd_seed);
}

void check_randomize() {
    const std::string line(1, 10);
    CHECK_TEXT("RANDOMIZE, 258 typed", randomize("258" + line), "e0 " + std::to_string(0x000102AB));
    CHECK_TEXT("RANDOMIZE, -1 typed", randomize("-1" + line), "e0 " + std::to_string(0x00FFFFAB));
    new_error = 5;
    CHECK_TEXT("RANDOMIZE with an error pending", randomize("3" + line), "e5 " + std::to_string(0x555501AB));
}

} // namespace input_test

int32_t input_tests() {
    using namespace input_test;
    check_byte();
    check_ubyte();
    check_integer();
    check_uinteger();
    check_long();
    check_ulong();
    check_int64();
    check_uint64();
    check_single();
    check_double();
    check_float();
    check_string();
    check_fixed4();
    check_line();
    check_lists();
    check_keys();
    check_randomize();
    check_hexoct();
    return finish("input");
}
