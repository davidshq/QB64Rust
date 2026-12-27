// Tests of files (libqb/internal/c/libqb/src/files.cpp): OPEN (and its GW-BASIC form), CLOSE, PRINT # and WRITE #,
// INPUT # and LINE INPUT #, and READ from DATA, called as generated code calls them, on a file in the working folder.
// Every value was recorded from qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, by the same calls in a
// header built with it. The five LINE INPUT # checks of blank lines, LF CR and CHR$(26) were recorded from a BASIC
// program built with it on 2026-12-22.

#include "check.h"

#include <cstdio>
#include <cstring>
#include <string>

// The functions of files.cpp the tests call are declared by the program (qbx.cpp), as generated code calls them.
// PRINT #'s TAB and SPC write to this file, set before each PRINT # (the program holds them).
extern int32 tab_spc_cr_size;
extern int32 tab_fileno;

namespace files_help {

// The type codes generated code gives READ and INPUT # for a numeric variable; the negative kinds are the tests' own,
// for the variables those functions do not take a type for.
const int32_t K_BYTE = 138412040, K_UBYTE = 406847496, K_INTEGER = 138412048, K_UINTEGER = 406847504,
              K_LONG = 138412064, K_ULONG = 406847520, K_SINGLE = 675282976, K_DOUBLE = 675283008,
              K_FLOAT = 675283200, K_BIT = 188743681, K_UBIT3 = 457179139, K_INT64 = -64, K_UINT64 = -65,
              K_STRING = -1, K_LINE = -2;

// The file the tests write and read, in the working folder; removed at the end.
inline const char *file_name() {
    return "libqb_files_test.txt";
}

inline qbs *name_qbs(const char *name) {
    return qbs_new_txt_len(name, (int32_t)strlen(name));
}

// Makes the file hold text, written with C's stdio.
inline void write_file(const std::string &text) {
    FILE *f = fopen(file_name(), "wb");
    fwrite(text.data(), 1, text.size(), f);
    fclose(f);
}

// The file's bytes, read with C's stdio once it is closed.
inline std::string file_text() {
    std::string s;
    FILE *f = fopen(file_name(), "rb");
    if (!f)
        return "(none)";
    int c;
    while ((c = fgetc(f)) != EOF)
        s += (char)c;
    fclose(f);
    return s;
}

// A long double as text: as a double, and for _FLOAT also its ten bytes in hex.
inline std::string number(long double v, int32_t kind) {
    char b[80];
    int k = snprintf(b, sizeof b, "%.17g", (double)v);
    if (kind == K_FLOAT) {
        const uint8_t *p = (const uint8_t *)&v;
        k += snprintf(b + k, sizeof b - k, "/");
        for (int i = 9; i >= 0; i--)
            k += snprintf(b + k, sizeof b - k, "%02X", p[i]);
    }
    return b;
}

// One item read into a variable of a kind, by the function generated code calls for it; from DATA if data is not
// NULL, else from file 1. The value as text, with the error it raised if any.
inline std::string read_one(int32_t kind, uint8_t *data, ptrszint *offset, ptrszint size) {
    std::string out;
    if (kind == K_STRING || kind == K_LINE) {
        qbs *s = qbs_new(0, 0);
        if (data)
            sub_read_string(data, offset, size, s);
        else if (kind == K_LINE)
            sub_file_line_input_string(1, s);
        else
            sub_file_input_string(1, s);
        out = "\"" + std::string((const char *)s->chr, s->len) + "\"";
    } else if (kind == K_INT64) {
        out = std::to_string((long long)(data ? func_read_int64(data, offset, size) : func_file_input_int64(1)));
    } else if (kind == K_UINT64) {
        out = std::to_string((unsigned long long)(data ? func_read_uint64(data, offset, size)
                                                       : func_file_input_uint64(1)));
    } else {
        out = number(data ? func_read_float(data, offset, size, kind) : func_file_input_float(1, kind), kind);
    }
    int32_t e = libqb_test::take_error();
    if (e)
        out += "!" + std::to_string(e);
    return out;
}

// READ of variables of the given kinds from DATA holding text: each value, then where READ stopped.
inline std::string read_data(const std::string &text, std::initializer_list<int32_t> kinds) {
    std::string bytes = text;
    ptrszint offset = 0;
    std::string out;
    for (int32_t k : kinds)
        out += read_one(k, (uint8_t *)bytes.data(), &offset, (ptrszint)bytes.size()) + " ";
    return out + "@" + std::to_string((long long)offset);
}

// INPUT # (or LINE INPUT #) from a file holding text, of variables of the given kinds: each value, then EOF.
inline std::string input_file(const std::string &text, std::initializer_list<int32_t> kinds) {
    write_file(text);
    sub_open(name_qbs(file_name()), 3, 0, 0, 1, 0, 0);
    std::string out;
    int32_t e = libqb_test::take_error();
    if (e)
        out = "open!" + std::to_string(e) + " ";
    for (int32_t k : kinds)
        out += read_one(k, NULL, NULL, 0) + " ";
    out += "eof" + std::to_string(func_eof(1));
    sub_close(1, 1);
    libqb_test::take_error();
    return out;
}

// PRINT # of an item: text, with PRINT #'s ; (0), , (extraspace 1, tab 1) or line end after it.
struct item {
    std::string text;
    int32_t extraspace, tab, newline;
};

// Opens the file for OUTPUT as #1, runs body, closes it and returns what it holds, with any error raised.
template <typename F> inline std::string print_file(F body) {
    sub_open(name_qbs(file_name()), 4, 0, 0, 1, 0, 0);
    tab_spc_cr_size = 2;
    tab_fileno = 1;
    body();
    tab_spc_cr_size = 1;
    int32_t e = libqb_test::take_error();
    sub_close(1, 1);
    libqb_test::take_error();
    return "e" + std::to_string(e) + " " + file_text();
}

// PRINT #1 of each item.
inline void print_items(std::initializer_list<item> items) {
    for (const item &i : items)
        sub_file_print(1, qbs_new_txt_len(i.text.data(), (int32_t)i.text.size()), i.extraspace, i.tab, i.newline);
}

// What a check notes besides the error (P adds to it).
std::string said;
inline void P(const std::string &s) {
    said += s;
}

// The error of a statement, run as a function.
template <typename F> inline int32_t error_of(F body) {
    body();
    return libqb_test::take_error();
}

} // namespace files_help
using namespace files_help;

namespace files_test {

using namespace libqb_test;

void check_read_numbers() {
    // READ of one value of each numeric kind from DATA holding a text: the value and where READ stopped.
    CHECK_TEXT("READ BYTE '1'", read_data("1", {K_BYTE}), "1 @1");
    CHECK_TEXT("READ UBYTE '1'", read_data("1", {K_UBYTE}), "1 @1");
    CHECK_TEXT("READ INTEGER '1'", read_data("1", {K_INTEGER}), "1 @1");
    CHECK_TEXT("READ UINTEGER '1'", read_data("1", {K_UINTEGER}), "1 @1");
    CHECK_TEXT("READ LONG '1'", read_data("1", {K_LONG}), "1 @1");
    CHECK_TEXT("READ ULONG '1'", read_data("1", {K_ULONG}), "1 @1");
    CHECK_TEXT("READ INT64 '1'", read_data("1", {K_INT64}), "1 @1");
    CHECK_TEXT("READ UINT64 '1'", read_data("1", {K_UINT64}), "1 @1");
    CHECK_TEXT("READ SINGLE '1'", read_data("1", {K_SINGLE}), "1 @1");
    CHECK_TEXT("READ DOUBLE '1'", read_data("1", {K_DOUBLE}), "1 @1");
    CHECK_TEXT("READ FLOAT '1'", read_data("1", {K_FLOAT}), "1/3FFF8000000000000000 @1");
    CHECK_TEXT("READ BIT '1'", read_data("1", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1'", read_data("1", {K_UBIT3}), "1 @1");
    CHECK_TEXT("READ BYTE '-1'", read_data("-1", {K_BYTE}), "-1 @2");
    CHECK_TEXT("READ UBYTE '-1'", read_data("-1", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '-1'", read_data("-1", {K_INTEGER}), "-1 @2");
    CHECK_TEXT("READ UINTEGER '-1'", read_data("-1", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '-1'", read_data("-1", {K_LONG}), "-1 @2");
    CHECK_TEXT("READ ULONG '-1'", read_data("-1", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '-1'", read_data("-1", {K_INT64}), "-1 @2");
    CHECK_TEXT("READ UINT64 '-1'", read_data("-1", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-1'", read_data("-1", {K_SINGLE}), "-1 @2");
    CHECK_TEXT("READ DOUBLE '-1'", read_data("-1", {K_DOUBLE}), "-1 @2");
    CHECK_TEXT("READ FLOAT '-1'", read_data("-1", {K_FLOAT}), "-1/BFFF8000000000000000 @2");
    CHECK_TEXT("READ BIT '-1'", read_data("-1", {K_BIT}), "-1 @2");
    CHECK_TEXT("READ UBIT3 '-1'", read_data("-1", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '0'", read_data("0", {K_BYTE}), "0 @1");
    CHECK_TEXT("READ UBYTE '0'", read_data("0", {K_UBYTE}), "0 @1");
    CHECK_TEXT("READ INTEGER '0'", read_data("0", {K_INTEGER}), "0 @1");
    CHECK_TEXT("READ UINTEGER '0'", read_data("0", {K_UINTEGER}), "0 @1");
    CHECK_TEXT("READ LONG '0'", read_data("0", {K_LONG}), "0 @1");
    CHECK_TEXT("READ ULONG '0'", read_data("0", {K_ULONG}), "0 @1");
    CHECK_TEXT("READ INT64 '0'", read_data("0", {K_INT64}), "0 @1");
    CHECK_TEXT("READ UINT64 '0'", read_data("0", {K_UINT64}), "0 @1");
    CHECK_TEXT("READ SINGLE '0'", read_data("0", {K_SINGLE}), "0 @1");
    CHECK_TEXT("READ DOUBLE '0'", read_data("0", {K_DOUBLE}), "0 @1");
    CHECK_TEXT("READ FLOAT '0'", read_data("0", {K_FLOAT}), "0/00000000000000000000 @1");
    CHECK_TEXT("READ BIT '0'", read_data("0", {K_BIT}), "0 @1");
    CHECK_TEXT("READ UBIT3 '0'", read_data("0", {K_UBIT3}), "0 @1");
    CHECK_TEXT("READ BYTE ' 5 '", read_data(" 5 ", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE ' 5 '", read_data(" 5 ", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER ' 5 '", read_data(" 5 ", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER ' 5 '", read_data(" 5 ", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG ' 5 '", read_data(" 5 ", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG ' 5 '", read_data(" 5 ", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 ' 5 '", read_data(" 5 ", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 ' 5 '", read_data(" 5 ", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE ' 5 '", read_data(" 5 ", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE ' 5 '", read_data(" 5 ", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT ' 5 '", read_data(" 5 ", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT ' 5 '", read_data(" 5 ", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 ' 5 '", read_data(" 5 ", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE '+3'", read_data("+3", {K_BYTE}), "3 @2");
    CHECK_TEXT("READ UBYTE '+3'", read_data("+3", {K_UBYTE}), "3 @2");
    CHECK_TEXT("READ INTEGER '+3'", read_data("+3", {K_INTEGER}), "3 @2");
    CHECK_TEXT("READ UINTEGER '+3'", read_data("+3", {K_UINTEGER}), "3 @2");
    CHECK_TEXT("READ LONG '+3'", read_data("+3", {K_LONG}), "3 @2");
    CHECK_TEXT("READ ULONG '+3'", read_data("+3", {K_ULONG}), "3 @2");
    CHECK_TEXT("READ INT64 '+3'", read_data("+3", {K_INT64}), "3 @2");
    CHECK_TEXT("READ UINT64 '+3'", read_data("+3", {K_UINT64}), "3 @2");
    CHECK_TEXT("READ SINGLE '+3'", read_data("+3", {K_SINGLE}), "3 @2");
    CHECK_TEXT("READ DOUBLE '+3'", read_data("+3", {K_DOUBLE}), "3 @2");
    CHECK_TEXT("READ FLOAT '+3'", read_data("+3", {K_FLOAT}), "3/4000C000000000000000 @2");
    CHECK_TEXT("READ BIT '+3'", read_data("+3", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '+3'", read_data("+3", {K_UBIT3}), "3 @2");
    CHECK_TEXT("READ BYTE '1.5'", read_data("1.5", {K_BYTE}), "2 @3");
    CHECK_TEXT("READ UBYTE '1.5'", read_data("1.5", {K_UBYTE}), "2 @3");
    CHECK_TEXT("READ INTEGER '1.5'", read_data("1.5", {K_INTEGER}), "2 @3");
    CHECK_TEXT("READ UINTEGER '1.5'", read_data("1.5", {K_UINTEGER}), "2 @3");
    CHECK_TEXT("READ LONG '1.5'", read_data("1.5", {K_LONG}), "2 @3");
    CHECK_TEXT("READ ULONG '1.5'", read_data("1.5", {K_ULONG}), "2 @3");
    CHECK_TEXT("READ INT64 '1.5'", read_data("1.5", {K_INT64}), "2 @3");
    CHECK_TEXT("READ UINT64 '1.5'", read_data("1.5", {K_UINT64}), "2 @3");
    CHECK_TEXT("READ SINGLE '1.5'", read_data("1.5", {K_SINGLE}), "1.5 @3");
    CHECK_TEXT("READ DOUBLE '1.5'", read_data("1.5", {K_DOUBLE}), "1.5 @3");
    CHECK_TEXT("READ FLOAT '1.5'", read_data("1.5", {K_FLOAT}), "1.5/3FFFC000000000000000 @3");
    CHECK_TEXT("READ BIT '1.5'", read_data("1.5", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1.5'", read_data("1.5", {K_UBIT3}), "2 @3");
    CHECK_TEXT("READ BYTE '2.5'", read_data("2.5", {K_BYTE}), "2 @3");
    CHECK_TEXT("READ UBYTE '2.5'", read_data("2.5", {K_UBYTE}), "2 @3");
    CHECK_TEXT("READ INTEGER '2.5'", read_data("2.5", {K_INTEGER}), "2 @3");
    CHECK_TEXT("READ UINTEGER '2.5'", read_data("2.5", {K_UINTEGER}), "2 @3");
    CHECK_TEXT("READ LONG '2.5'", read_data("2.5", {K_LONG}), "2 @3");
    CHECK_TEXT("READ ULONG '2.5'", read_data("2.5", {K_ULONG}), "2 @3");
    CHECK_TEXT("READ INT64 '2.5'", read_data("2.5", {K_INT64}), "3 @3");
    CHECK_TEXT("READ UINT64 '2.5'", read_data("2.5", {K_UINT64}), "3 @3");
    CHECK_TEXT("READ SINGLE '2.5'", read_data("2.5", {K_SINGLE}), "2.5 @3");
    CHECK_TEXT("READ DOUBLE '2.5'", read_data("2.5", {K_DOUBLE}), "2.5 @3");
    CHECK_TEXT("READ FLOAT '2.5'", read_data("2.5", {K_FLOAT}), "2.5/4000A000000000000000 @3");
    CHECK_TEXT("READ BIT '2.5'", read_data("2.5", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '2.5'", read_data("2.5", {K_UBIT3}), "2 @3");
    CHECK_TEXT("READ BYTE '-2.5'", read_data("-2.5", {K_BYTE}), "-2 @4");
    CHECK_TEXT("READ UBYTE '-2.5'", read_data("-2.5", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '-2.5'", read_data("-2.5", {K_INTEGER}), "-2 @4");
    CHECK_TEXT("READ UINTEGER '-2.5'", read_data("-2.5", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '-2.5'", read_data("-2.5", {K_LONG}), "-2 @4");
    CHECK_TEXT("READ ULONG '-2.5'", read_data("-2.5", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '-2.5'", read_data("-2.5", {K_INT64}), "-3 @4");
    CHECK_TEXT("READ UINT64 '-2.5'", read_data("-2.5", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-2.5'", read_data("-2.5", {K_SINGLE}), "-2.5 @4");
    CHECK_TEXT("READ DOUBLE '-2.5'", read_data("-2.5", {K_DOUBLE}), "-2.5 @4");
    CHECK_TEXT("READ FLOAT '-2.5'", read_data("-2.5", {K_FLOAT}), "-2.5/C000A000000000000000 @4");
    CHECK_TEXT("READ BIT '-2.5'", read_data("-2.5", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '-2.5'", read_data("-2.5", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '3.5'", read_data("3.5", {K_BYTE}), "4 @3");
    CHECK_TEXT("READ UBYTE '3.5'", read_data("3.5", {K_UBYTE}), "4 @3");
    CHECK_TEXT("READ INTEGER '3.5'", read_data("3.5", {K_INTEGER}), "4 @3");
    CHECK_TEXT("READ UINTEGER '3.5'", read_data("3.5", {K_UINTEGER}), "4 @3");
    CHECK_TEXT("READ LONG '3.5'", read_data("3.5", {K_LONG}), "4 @3");
    CHECK_TEXT("READ ULONG '3.5'", read_data("3.5", {K_ULONG}), "4 @3");
    CHECK_TEXT("READ INT64 '3.5'", read_data("3.5", {K_INT64}), "4 @3");
    CHECK_TEXT("READ UINT64 '3.5'", read_data("3.5", {K_UINT64}), "4 @3");
    CHECK_TEXT("READ SINGLE '3.5'", read_data("3.5", {K_SINGLE}), "3.5 @3");
    CHECK_TEXT("READ DOUBLE '3.5'", read_data("3.5", {K_DOUBLE}), "3.5 @3");
    CHECK_TEXT("READ FLOAT '3.5'", read_data("3.5", {K_FLOAT}), "3.5/4000E000000000000000 @3");
    CHECK_TEXT("READ BIT '3.5'", read_data("3.5", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '3.5'", read_data("3.5", {K_UBIT3}), "4 @3");
    CHECK_TEXT("READ BYTE '127'", read_data("127", {K_BYTE}), "127 @3");
    CHECK_TEXT("READ UBYTE '127'", read_data("127", {K_UBYTE}), "127 @3");
    CHECK_TEXT("READ INTEGER '127'", read_data("127", {K_INTEGER}), "127 @3");
    CHECK_TEXT("READ UINTEGER '127'", read_data("127", {K_UINTEGER}), "127 @3");
    CHECK_TEXT("READ LONG '127'", read_data("127", {K_LONG}), "127 @3");
    CHECK_TEXT("READ ULONG '127'", read_data("127", {K_ULONG}), "127 @3");
    CHECK_TEXT("READ INT64 '127'", read_data("127", {K_INT64}), "127 @3");
    CHECK_TEXT("READ UINT64 '127'", read_data("127", {K_UINT64}), "127 @3");
    CHECK_TEXT("READ SINGLE '127'", read_data("127", {K_SINGLE}), "127 @3");
    CHECK_TEXT("READ DOUBLE '127'", read_data("127", {K_DOUBLE}), "127 @3");
    CHECK_TEXT("READ FLOAT '127'", read_data("127", {K_FLOAT}), "127/4005FE00000000000000 @3");
    CHECK_TEXT("READ BIT '127'", read_data("127", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '127'", read_data("127", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '128'", read_data("128", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '128'", read_data("128", {K_UBYTE}), "128 @3");
    CHECK_TEXT("READ INTEGER '128'", read_data("128", {K_INTEGER}), "128 @3");
    CHECK_TEXT("READ UINTEGER '128'", read_data("128", {K_UINTEGER}), "128 @3");
    CHECK_TEXT("READ LONG '128'", read_data("128", {K_LONG}), "128 @3");
    CHECK_TEXT("READ ULONG '128'", read_data("128", {K_ULONG}), "128 @3");
    CHECK_TEXT("READ INT64 '128'", read_data("128", {K_INT64}), "128 @3");
    CHECK_TEXT("READ UINT64 '128'", read_data("128", {K_UINT64}), "128 @3");
    CHECK_TEXT("READ SINGLE '128'", read_data("128", {K_SINGLE}), "128 @3");
    CHECK_TEXT("READ DOUBLE '128'", read_data("128", {K_DOUBLE}), "128 @3");
    CHECK_TEXT("READ FLOAT '128'", read_data("128", {K_FLOAT}), "128/40068000000000000000 @3");
    CHECK_TEXT("READ BIT '128'", read_data("128", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '128'", read_data("128", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '-129'", read_data("-129", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '-129'", read_data("-129", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '-129'", read_data("-129", {K_INTEGER}), "-129 @4");
    CHECK_TEXT("READ UINTEGER '-129'", read_data("-129", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '-129'", read_data("-129", {K_LONG}), "-129 @4");
    CHECK_TEXT("READ ULONG '-129'", read_data("-129", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '-129'", read_data("-129", {K_INT64}), "-129 @4");
    CHECK_TEXT("READ UINT64 '-129'", read_data("-129", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-129'", read_data("-129", {K_SINGLE}), "-129 @4");
    CHECK_TEXT("READ DOUBLE '-129'", read_data("-129", {K_DOUBLE}), "-129 @4");
    CHECK_TEXT("READ FLOAT '-129'", read_data("-129", {K_FLOAT}), "-129/C0068100000000000000 @4");
    CHECK_TEXT("READ BIT '-129'", read_data("-129", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '-129'", read_data("-129", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '255'", read_data("255", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '255'", read_data("255", {K_UBYTE}), "255 @3");
    CHECK_TEXT("READ INTEGER '255'", read_data("255", {K_INTEGER}), "255 @3");
    CHECK_TEXT("READ UINTEGER '255'", read_data("255", {K_UINTEGER}), "255 @3");
    CHECK_TEXT("READ LONG '255'", read_data("255", {K_LONG}), "255 @3");
    CHECK_TEXT("READ ULONG '255'", read_data("255", {K_ULONG}), "255 @3");
    CHECK_TEXT("READ INT64 '255'", read_data("255", {K_INT64}), "255 @3");
    CHECK_TEXT("READ UINT64 '255'", read_data("255", {K_UINT64}), "255 @3");
    CHECK_TEXT("READ SINGLE '255'", read_data("255", {K_SINGLE}), "255 @3");
    CHECK_TEXT("READ DOUBLE '255'", read_data("255", {K_DOUBLE}), "255 @3");
    CHECK_TEXT("READ FLOAT '255'", read_data("255", {K_FLOAT}), "255/4006FF00000000000000 @3");
    CHECK_TEXT("READ BIT '255'", read_data("255", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '255'", read_data("255", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '256'", read_data("256", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '256'", read_data("256", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '256'", read_data("256", {K_INTEGER}), "256 @3");
    CHECK_TEXT("READ UINTEGER '256'", read_data("256", {K_UINTEGER}), "256 @3");
    CHECK_TEXT("READ LONG '256'", read_data("256", {K_LONG}), "256 @3");
    CHECK_TEXT("READ ULONG '256'", read_data("256", {K_ULONG}), "256 @3");
    CHECK_TEXT("READ INT64 '256'", read_data("256", {K_INT64}), "256 @3");
    CHECK_TEXT("READ UINT64 '256'", read_data("256", {K_UINT64}), "256 @3");
    CHECK_TEXT("READ SINGLE '256'", read_data("256", {K_SINGLE}), "256 @3");
    CHECK_TEXT("READ DOUBLE '256'", read_data("256", {K_DOUBLE}), "256 @3");
    CHECK_TEXT("READ FLOAT '256'", read_data("256", {K_FLOAT}), "256/40078000000000000000 @3");
    CHECK_TEXT("READ BIT '256'", read_data("256", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '256'", read_data("256", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '32767'", read_data("32767", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '32767'", read_data("32767", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '32767'", read_data("32767", {K_INTEGER}), "32767 @5");
    CHECK_TEXT("READ UINTEGER '32767'", read_data("32767", {K_UINTEGER}), "32767 @5");
    CHECK_TEXT("READ LONG '32767'", read_data("32767", {K_LONG}), "32767 @5");
    CHECK_TEXT("READ ULONG '32767'", read_data("32767", {K_ULONG}), "32767 @5");
    CHECK_TEXT("READ INT64 '32767'", read_data("32767", {K_INT64}), "32767 @5");
    CHECK_TEXT("READ UINT64 '32767'", read_data("32767", {K_UINT64}), "32767 @5");
    CHECK_TEXT("READ SINGLE '32767'", read_data("32767", {K_SINGLE}), "32767 @5");
    CHECK_TEXT("READ DOUBLE '32767'", read_data("32767", {K_DOUBLE}), "32767 @5");
    CHECK_TEXT("READ FLOAT '32767'", read_data("32767", {K_FLOAT}), "32767/400DFFFE000000000000 @5");
    CHECK_TEXT("READ BIT '32767'", read_data("32767", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '32767'", read_data("32767", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '32768'", read_data("32768", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '32768'", read_data("32768", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '32768'", read_data("32768", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '32768'", read_data("32768", {K_UINTEGER}), "32768 @5");
    CHECK_TEXT("READ LONG '32768'", read_data("32768", {K_LONG}), "32768 @5");
    CHECK_TEXT("READ ULONG '32768'", read_data("32768", {K_ULONG}), "32768 @5");
    CHECK_TEXT("READ INT64 '32768'", read_data("32768", {K_INT64}), "32768 @5");
    CHECK_TEXT("READ UINT64 '32768'", read_data("32768", {K_UINT64}), "32768 @5");
    CHECK_TEXT("READ SINGLE '32768'", read_data("32768", {K_SINGLE}), "32768 @5");
    CHECK_TEXT("READ DOUBLE '32768'", read_data("32768", {K_DOUBLE}), "32768 @5");
    CHECK_TEXT("READ FLOAT '32768'", read_data("32768", {K_FLOAT}), "32768/400E8000000000000000 @5");
    CHECK_TEXT("READ BIT '32768'", read_data("32768", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '32768'", read_data("32768", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '-32768'", read_data("-32768", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '-32768'", read_data("-32768", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '-32768'", read_data("-32768", {K_INTEGER}), "-32768 @6");
    CHECK_TEXT("READ UINTEGER '-32768'", read_data("-32768", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '-32768'", read_data("-32768", {K_LONG}), "-32768 @6");
    CHECK_TEXT("READ ULONG '-32768'", read_data("-32768", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '-32768'", read_data("-32768", {K_INT64}), "-32768 @6");
    CHECK_TEXT("READ UINT64 '-32768'", read_data("-32768", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-32768'", read_data("-32768", {K_SINGLE}), "-32768 @6");
    CHECK_TEXT("READ DOUBLE '-32768'", read_data("-32768", {K_DOUBLE}), "-32768 @6");
    CHECK_TEXT("READ FLOAT '-32768'", read_data("-32768", {K_FLOAT}), "-32768/C00E8000000000000000 @6");
    CHECK_TEXT("READ BIT '-32768'", read_data("-32768", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '-32768'", read_data("-32768", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '-32769'", read_data("-32769", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '-32769'", read_data("-32769", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '-32769'", read_data("-32769", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '-32769'", read_data("-32769", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '-32769'", read_data("-32769", {K_LONG}), "-32769 @6");
    CHECK_TEXT("READ ULONG '-32769'", read_data("-32769", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '-32769'", read_data("-32769", {K_INT64}), "-32769 @6");
    CHECK_TEXT("READ UINT64 '-32769'", read_data("-32769", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-32769'", read_data("-32769", {K_SINGLE}), "-32769 @6");
    CHECK_TEXT("READ DOUBLE '-32769'", read_data("-32769", {K_DOUBLE}), "-32769 @6");
    CHECK_TEXT("READ FLOAT '-32769'", read_data("-32769", {K_FLOAT}), "-32769/C00E8001000000000000 @6");
    CHECK_TEXT("READ BIT '-32769'", read_data("-32769", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '-32769'", read_data("-32769", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '65535'", read_data("65535", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '65535'", read_data("65535", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '65535'", read_data("65535", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '65535'", read_data("65535", {K_UINTEGER}), "65535 @5");
    CHECK_TEXT("READ LONG '65535'", read_data("65535", {K_LONG}), "65535 @5");
    CHECK_TEXT("READ ULONG '65535'", read_data("65535", {K_ULONG}), "65535 @5");
    CHECK_TEXT("READ INT64 '65535'", read_data("65535", {K_INT64}), "65535 @5");
    CHECK_TEXT("READ UINT64 '65535'", read_data("65535", {K_UINT64}), "65535 @5");
    CHECK_TEXT("READ SINGLE '65535'", read_data("65535", {K_SINGLE}), "65535 @5");
    CHECK_TEXT("READ DOUBLE '65535'", read_data("65535", {K_DOUBLE}), "65535 @5");
    CHECK_TEXT("READ FLOAT '65535'", read_data("65535", {K_FLOAT}), "65535/400EFFFF000000000000 @5");
    CHECK_TEXT("READ BIT '65535'", read_data("65535", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '65535'", read_data("65535", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '65536'", read_data("65536", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '65536'", read_data("65536", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '65536'", read_data("65536", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '65536'", read_data("65536", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '65536'", read_data("65536", {K_LONG}), "65536 @5");
    CHECK_TEXT("READ ULONG '65536'", read_data("65536", {K_ULONG}), "65536 @5");
    CHECK_TEXT("READ INT64 '65536'", read_data("65536", {K_INT64}), "65536 @5");
    CHECK_TEXT("READ UINT64 '65536'", read_data("65536", {K_UINT64}), "65536 @5");
    CHECK_TEXT("READ SINGLE '65536'", read_data("65536", {K_SINGLE}), "65536 @5");
    CHECK_TEXT("READ DOUBLE '65536'", read_data("65536", {K_DOUBLE}), "65536 @5");
    CHECK_TEXT("READ FLOAT '65536'", read_data("65536", {K_FLOAT}), "65536/400F8000000000000000 @5");
    CHECK_TEXT("READ BIT '65536'", read_data("65536", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '65536'", read_data("65536", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '2147483647'", read_data("2147483647", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '2147483647'", read_data("2147483647", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '2147483647'", read_data("2147483647", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '2147483647'", read_data("2147483647", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '2147483647'", read_data("2147483647", {K_LONG}), "2147483647 @10");
    CHECK_TEXT("READ ULONG '2147483647'", read_data("2147483647", {K_ULONG}), "2147483647 @10");
    CHECK_TEXT("READ INT64 '2147483647'", read_data("2147483647", {K_INT64}), "2147483647 @10");
    CHECK_TEXT("READ UINT64 '2147483647'", read_data("2147483647", {K_UINT64}), "2147483647 @10");
    CHECK_TEXT("READ SINGLE '2147483647'", read_data("2147483647", {K_SINGLE}), "2147483647 @10");
    CHECK_TEXT("READ DOUBLE '2147483647'", read_data("2147483647", {K_DOUBLE}), "2147483647 @10");
    CHECK_TEXT("READ FLOAT '2147483647'", read_data("2147483647", {K_FLOAT}), "2147483647/401DFFFFFFFE00000000 @10");
    CHECK_TEXT("READ BIT '2147483647'", read_data("2147483647", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '2147483647'", read_data("2147483647", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '2147483648'", read_data("2147483648", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '2147483648'", read_data("2147483648", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '2147483648'", read_data("2147483648", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '2147483648'", read_data("2147483648", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '2147483648'", read_data("2147483648", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '2147483648'", read_data("2147483648", {K_ULONG}), "2147483648 @10");
    CHECK_TEXT("READ INT64 '2147483648'", read_data("2147483648", {K_INT64}), "2147483648 @10");
    CHECK_TEXT("READ UINT64 '2147483648'", read_data("2147483648", {K_UINT64}), "2147483648 @10");
    CHECK_TEXT("READ SINGLE '2147483648'", read_data("2147483648", {K_SINGLE}), "2147483648 @10");
    CHECK_TEXT("READ DOUBLE '2147483648'", read_data("2147483648", {K_DOUBLE}), "2147483648 @10");
    CHECK_TEXT("READ FLOAT '2147483648'", read_data("2147483648", {K_FLOAT}), "2147483648/401E8000000000000000 @10");
    CHECK_TEXT("READ BIT '2147483648'", read_data("2147483648", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '2147483648'", read_data("2147483648", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '-2147483649'", read_data("-2147483649", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '-2147483649'", read_data("-2147483649", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '-2147483649'", read_data("-2147483649", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '-2147483649'", read_data("-2147483649", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '-2147483649'", read_data("-2147483649", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '-2147483649'", read_data("-2147483649", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '-2147483649'", read_data("-2147483649", {K_INT64}), "-2147483649 @11");
    CHECK_TEXT("READ UINT64 '-2147483649'", read_data("-2147483649", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-2147483649'", read_data("-2147483649", {K_SINGLE}), "-2147483649 @11");
    CHECK_TEXT("READ DOUBLE '-2147483649'", read_data("-2147483649", {K_DOUBLE}), "-2147483649 @11");
    CHECK_TEXT("READ FLOAT '-2147483649'", read_data("-2147483649", {K_FLOAT}), "-2147483649/C01E8000000100000000 @11");
    CHECK_TEXT("READ BIT '-2147483649'", read_data("-2147483649", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '-2147483649'", read_data("-2147483649", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '4294967295'", read_data("4294967295", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '4294967295'", read_data("4294967295", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '4294967295'", read_data("4294967295", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '4294967295'", read_data("4294967295", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '4294967295'", read_data("4294967295", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '4294967295'", read_data("4294967295", {K_ULONG}), "4294967295 @10");
    CHECK_TEXT("READ INT64 '4294967295'", read_data("4294967295", {K_INT64}), "4294967295 @10");
    CHECK_TEXT("READ UINT64 '4294967295'", read_data("4294967295", {K_UINT64}), "4294967295 @10");
    CHECK_TEXT("READ SINGLE '4294967295'", read_data("4294967295", {K_SINGLE}), "4294967295 @10");
    CHECK_TEXT("READ DOUBLE '4294967295'", read_data("4294967295", {K_DOUBLE}), "4294967295 @10");
    CHECK_TEXT("READ FLOAT '4294967295'", read_data("4294967295", {K_FLOAT}), "4294967295/401EFFFFFFFF00000000 @10");
    CHECK_TEXT("READ BIT '4294967295'", read_data("4294967295", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '4294967295'", read_data("4294967295", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '4294967296'", read_data("4294967296", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '4294967296'", read_data("4294967296", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '4294967296'", read_data("4294967296", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '4294967296'", read_data("4294967296", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '4294967296'", read_data("4294967296", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '4294967296'", read_data("4294967296", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '4294967296'", read_data("4294967296", {K_INT64}), "4294967296 @10");
    CHECK_TEXT("READ UINT64 '4294967296'", read_data("4294967296", {K_UINT64}), "4294967296 @10");
    CHECK_TEXT("READ SINGLE '4294967296'", read_data("4294967296", {K_SINGLE}), "4294967296 @10");
    CHECK_TEXT("READ DOUBLE '4294967296'", read_data("4294967296", {K_DOUBLE}), "4294967296 @10");
    CHECK_TEXT("READ FLOAT '4294967296'", read_data("4294967296", {K_FLOAT}), "4294967296/401F8000000000000000 @10");
    CHECK_TEXT("READ BIT '4294967296'", read_data("4294967296", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '4294967296'", read_data("4294967296", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '9223372036854775807'", read_data("9223372036854775807", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '9223372036854775807'", read_data("9223372036854775807", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '9223372036854775807'", read_data("9223372036854775807", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '9223372036854775807'", read_data("9223372036854775807", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '9223372036854775807'", read_data("9223372036854775807", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '9223372036854775807'", read_data("9223372036854775807", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '9223372036854775807'", read_data("9223372036854775807", {K_INT64}), "9223372036854775807 @19");
    CHECK_TEXT("READ UINT64 '9223372036854775807'", read_data("9223372036854775807", {K_UINT64}), "9223372036854775807 @19");
    CHECK_TEXT("READ SINGLE '9223372036854775807'", read_data("9223372036854775807", {K_SINGLE}), "9.2233720368547758e+18 @19");
    CHECK_TEXT("READ DOUBLE '9223372036854775807'", read_data("9223372036854775807", {K_DOUBLE}), "9.2233720368547758e+18 @19");
    CHECK_TEXT("READ FLOAT '9223372036854775807'", read_data("9223372036854775807", {K_FLOAT}), "9.2233720368547758e+18/403E8000000000000000 @19");
    CHECK_TEXT("READ BIT '9223372036854775807'", read_data("9223372036854775807", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '9223372036854775807'", read_data("9223372036854775807", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '9223372036854775808'", read_data("9223372036854775808", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '9223372036854775808'", read_data("9223372036854775808", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '9223372036854775808'", read_data("9223372036854775808", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '9223372036854775808'", read_data("9223372036854775808", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '9223372036854775808'", read_data("9223372036854775808", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '9223372036854775808'", read_data("9223372036854775808", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '9223372036854775808'", read_data("9223372036854775808", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '9223372036854775808'", read_data("9223372036854775808", {K_UINT64}), "9223372036854775808 @19");
    CHECK_TEXT("READ SINGLE '9223372036854775808'", read_data("9223372036854775808", {K_SINGLE}), "9.2233720368547758e+18 @19");
    CHECK_TEXT("READ DOUBLE '9223372036854775808'", read_data("9223372036854775808", {K_DOUBLE}), "9.2233720368547758e+18 @19");
    CHECK_TEXT("READ FLOAT '9223372036854775808'", read_data("9223372036854775808", {K_FLOAT}), "9.2233720368547758e+18/403E8000000000000000 @19");
    CHECK_TEXT("READ BIT '9223372036854775808'", read_data("9223372036854775808", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '9223372036854775808'", read_data("9223372036854775808", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '-9223372036854775809'", read_data("-9223372036854775809", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '-9223372036854775809'", read_data("-9223372036854775809", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '-9223372036854775809'", read_data("-9223372036854775809", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '-9223372036854775809'", read_data("-9223372036854775809", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '-9223372036854775809'", read_data("-9223372036854775809", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '-9223372036854775809'", read_data("-9223372036854775809", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '-9223372036854775809'", read_data("-9223372036854775809", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '-9223372036854775809'", read_data("-9223372036854775809", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-9223372036854775809'", read_data("-9223372036854775809", {K_SINGLE}), "-9.2233720368547758e+18 @20");
    CHECK_TEXT("READ DOUBLE '-9223372036854775809'", read_data("-9223372036854775809", {K_DOUBLE}), "-9.2233720368547758e+18 @20");
    CHECK_TEXT("READ FLOAT '-9223372036854775809'", read_data("-9223372036854775809", {K_FLOAT}), "-9.2233720368547758e+18/C03E8000000000000000 @20");
    CHECK_TEXT("READ BIT '-9223372036854775809'", read_data("-9223372036854775809", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '-9223372036854775809'", read_data("-9223372036854775809", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '18446744073709551615'", read_data("18446744073709551615", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '18446744073709551615'", read_data("18446744073709551615", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '18446744073709551615'", read_data("18446744073709551615", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '18446744073709551615'", read_data("18446744073709551615", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '18446744073709551615'", read_data("18446744073709551615", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '18446744073709551615'", read_data("18446744073709551615", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '18446744073709551615'", read_data("18446744073709551615", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '18446744073709551615'", read_data("18446744073709551615", {K_UINT64}), "18446744073709551615 @20");
    CHECK_TEXT("READ SINGLE '18446744073709551615'", read_data("18446744073709551615", {K_SINGLE}), "1.8446744073709552e+19 @20");
    CHECK_TEXT("READ DOUBLE '18446744073709551615'", read_data("18446744073709551615", {K_DOUBLE}), "1.8446744073709552e+19 @20");
    CHECK_TEXT("READ FLOAT '18446744073709551615'", read_data("18446744073709551615", {K_FLOAT}), "1.8446744073709552e+19/403F8000000000000000 @20");
    CHECK_TEXT("READ BIT '18446744073709551615'", read_data("18446744073709551615", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '18446744073709551615'", read_data("18446744073709551615", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '18446744073709551616'", read_data("18446744073709551616", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '18446744073709551616'", read_data("18446744073709551616", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '18446744073709551616'", read_data("18446744073709551616", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '18446744073709551616'", read_data("18446744073709551616", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '18446744073709551616'", read_data("18446744073709551616", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '18446744073709551616'", read_data("18446744073709551616", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '18446744073709551616'", read_data("18446744073709551616", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '18446744073709551616'", read_data("18446744073709551616", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '18446744073709551616'", read_data("18446744073709551616", {K_SINGLE}), "1.8446744073709552e+19 @20");
    CHECK_TEXT("READ DOUBLE '18446744073709551616'", read_data("18446744073709551616", {K_DOUBLE}), "1.8446744073709552e+19 @20");
    CHECK_TEXT("READ FLOAT '18446744073709551616'", read_data("18446744073709551616", {K_FLOAT}), "1.8446744073709552e+19/403F8000000000000000 @20");
    CHECK_TEXT("READ BIT '18446744073709551616'", read_data("18446744073709551616", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '18446744073709551616'", read_data("18446744073709551616", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '1e3'", read_data("1e3", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '1e3'", read_data("1e3", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '1e3'", read_data("1e3", {K_INTEGER}), "1000 @3");
    CHECK_TEXT("READ UINTEGER '1e3'", read_data("1e3", {K_UINTEGER}), "1000 @3");
    CHECK_TEXT("READ LONG '1e3'", read_data("1e3", {K_LONG}), "1000 @3");
    CHECK_TEXT("READ ULONG '1e3'", read_data("1e3", {K_ULONG}), "1000 @3");
    CHECK_TEXT("READ INT64 '1e3'", read_data("1e3", {K_INT64}), "1000 @3");
    CHECK_TEXT("READ UINT64 '1e3'", read_data("1e3", {K_UINT64}), "1000 @3");
    CHECK_TEXT("READ SINGLE '1e3'", read_data("1e3", {K_SINGLE}), "1000 @3");
    CHECK_TEXT("READ DOUBLE '1e3'", read_data("1e3", {K_DOUBLE}), "1000 @3");
    CHECK_TEXT("READ FLOAT '1e3'", read_data("1e3", {K_FLOAT}), "1000/4008FA00000000000000 @3");
    CHECK_TEXT("READ BIT '1e3'", read_data("1e3", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1e3'", read_data("1e3", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '1E-3'", read_data("1E-3", {K_BYTE}), "0 @4");
    CHECK_TEXT("READ UBYTE '1E-3'", read_data("1E-3", {K_UBYTE}), "0 @4");
    CHECK_TEXT("READ INTEGER '1E-3'", read_data("1E-3", {K_INTEGER}), "0 @4");
    CHECK_TEXT("READ UINTEGER '1E-3'", read_data("1E-3", {K_UINTEGER}), "0 @4");
    CHECK_TEXT("READ LONG '1E-3'", read_data("1E-3", {K_LONG}), "0 @4");
    CHECK_TEXT("READ ULONG '1E-3'", read_data("1E-3", {K_ULONG}), "0 @4");
    CHECK_TEXT("READ INT64 '1E-3'", read_data("1E-3", {K_INT64}), "0 @4");
    CHECK_TEXT("READ UINT64 '1E-3'", read_data("1E-3", {K_UINT64}), "0 @4");
    CHECK_TEXT("READ SINGLE '1E-3'", read_data("1E-3", {K_SINGLE}), "0.001 @4");
    CHECK_TEXT("READ DOUBLE '1E-3'", read_data("1E-3", {K_DOUBLE}), "0.001 @4");
    CHECK_TEXT("READ FLOAT '1E-3'", read_data("1E-3", {K_FLOAT}), "0.001/3FF583126E978D4FE000 @4");
    CHECK_TEXT("READ BIT '1E-3'", read_data("1E-3", {K_BIT}), "0 @4");
    CHECK_TEXT("READ UBIT3 '1E-3'", read_data("1E-3", {K_UBIT3}), "0 @4");
    CHECK_TEXT("READ BYTE '1d2'", read_data("1d2", {K_BYTE}), "100 @3");
    CHECK_TEXT("READ UBYTE '1d2'", read_data("1d2", {K_UBYTE}), "100 @3");
    CHECK_TEXT("READ INTEGER '1d2'", read_data("1d2", {K_INTEGER}), "100 @3");
    CHECK_TEXT("READ UINTEGER '1d2'", read_data("1d2", {K_UINTEGER}), "100 @3");
    CHECK_TEXT("READ LONG '1d2'", read_data("1d2", {K_LONG}), "100 @3");
    CHECK_TEXT("READ ULONG '1d2'", read_data("1d2", {K_ULONG}), "100 @3");
    CHECK_TEXT("READ INT64 '1d2'", read_data("1d2", {K_INT64}), "100 @3");
    CHECK_TEXT("READ UINT64 '1d2'", read_data("1d2", {K_UINT64}), "100 @3");
    CHECK_TEXT("READ SINGLE '1d2'", read_data("1d2", {K_SINGLE}), "100 @3");
    CHECK_TEXT("READ DOUBLE '1d2'", read_data("1d2", {K_DOUBLE}), "100 @3");
    CHECK_TEXT("READ FLOAT '1d2'", read_data("1d2", {K_FLOAT}), "100/4005C800000000000000 @3");
    CHECK_TEXT("READ BIT '1d2'", read_data("1d2", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1d2'", read_data("1d2", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '1D-2'", read_data("1D-2", {K_BYTE}), "0 @4");
    CHECK_TEXT("READ UBYTE '1D-2'", read_data("1D-2", {K_UBYTE}), "0 @4");
    CHECK_TEXT("READ INTEGER '1D-2'", read_data("1D-2", {K_INTEGER}), "0 @4");
    CHECK_TEXT("READ UINTEGER '1D-2'", read_data("1D-2", {K_UINTEGER}), "0 @4");
    CHECK_TEXT("READ LONG '1D-2'", read_data("1D-2", {K_LONG}), "0 @4");
    CHECK_TEXT("READ ULONG '1D-2'", read_data("1D-2", {K_ULONG}), "0 @4");
    CHECK_TEXT("READ INT64 '1D-2'", read_data("1D-2", {K_INT64}), "0 @4");
    CHECK_TEXT("READ UINT64 '1D-2'", read_data("1D-2", {K_UINT64}), "0 @4");
    CHECK_TEXT("READ SINGLE '1D-2'", read_data("1D-2", {K_SINGLE}), "0.01 @4");
    CHECK_TEXT("READ DOUBLE '1D-2'", read_data("1D-2", {K_DOUBLE}), "0.01 @4");
    CHECK_TEXT("READ FLOAT '1D-2'", read_data("1D-2", {K_FLOAT}), "0.01/3FF8A3D70A3D70A3D800 @4");
    CHECK_TEXT("READ BIT '1D-2'", read_data("1D-2", {K_BIT}), "0 @4");
    CHECK_TEXT("READ UBIT3 '1D-2'", read_data("1D-2", {K_UBIT3}), "0 @4");
    CHECK_TEXT("READ BYTE '1.5e'", read_data("1.5e", {K_BYTE}), "2 @4");
    CHECK_TEXT("READ UBYTE '1.5e'", read_data("1.5e", {K_UBYTE}), "2 @4");
    CHECK_TEXT("READ INTEGER '1.5e'", read_data("1.5e", {K_INTEGER}), "2 @4");
    CHECK_TEXT("READ UINTEGER '1.5e'", read_data("1.5e", {K_UINTEGER}), "2 @4");
    CHECK_TEXT("READ LONG '1.5e'", read_data("1.5e", {K_LONG}), "2 @4");
    CHECK_TEXT("READ ULONG '1.5e'", read_data("1.5e", {K_ULONG}), "2 @4");
    CHECK_TEXT("READ INT64 '1.5e'", read_data("1.5e", {K_INT64}), "2 @4");
    CHECK_TEXT("READ UINT64 '1.5e'", read_data("1.5e", {K_UINT64}), "2 @4");
    CHECK_TEXT("READ SINGLE '1.5e'", read_data("1.5e", {K_SINGLE}), "1.5 @4");
    CHECK_TEXT("READ DOUBLE '1.5e'", read_data("1.5e", {K_DOUBLE}), "1.5 @4");
    CHECK_TEXT("READ FLOAT '1.5e'", read_data("1.5e", {K_FLOAT}), "1.5/3FFFC000000000000000 @4");
    CHECK_TEXT("READ BIT '1.5e'", read_data("1.5e", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1.5e'", read_data("1.5e", {K_UBIT3}), "2 @4");
    CHECK_TEXT("READ BYTE '1e'", read_data("1e", {K_BYTE}), "1 @2");
    CHECK_TEXT("READ UBYTE '1e'", read_data("1e", {K_UBYTE}), "1 @2");
    CHECK_TEXT("READ INTEGER '1e'", read_data("1e", {K_INTEGER}), "1 @2");
    CHECK_TEXT("READ UINTEGER '1e'", read_data("1e", {K_UINTEGER}), "1 @2");
    CHECK_TEXT("READ LONG '1e'", read_data("1e", {K_LONG}), "1 @2");
    CHECK_TEXT("READ ULONG '1e'", read_data("1e", {K_ULONG}), "1 @2");
    CHECK_TEXT("READ INT64 '1e'", read_data("1e", {K_INT64}), "1 @2");
    CHECK_TEXT("READ UINT64 '1e'", read_data("1e", {K_UINT64}), "1 @2");
    CHECK_TEXT("READ SINGLE '1e'", read_data("1e", {K_SINGLE}), "1 @2");
    CHECK_TEXT("READ DOUBLE '1e'", read_data("1e", {K_DOUBLE}), "1 @2");
    CHECK_TEXT("READ FLOAT '1e'", read_data("1e", {K_FLOAT}), "1/3FFF8000000000000000 @2");
    CHECK_TEXT("READ BIT '1e'", read_data("1e", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1e'", read_data("1e", {K_UBIT3}), "1 @2");
    CHECK_TEXT("READ BYTE '.5'", read_data(".5", {K_BYTE}), "0 @2");
    CHECK_TEXT("READ UBYTE '.5'", read_data(".5", {K_UBYTE}), "0 @2");
    CHECK_TEXT("READ INTEGER '.5'", read_data(".5", {K_INTEGER}), "0 @2");
    CHECK_TEXT("READ UINTEGER '.5'", read_data(".5", {K_UINTEGER}), "0 @2");
    CHECK_TEXT("READ LONG '.5'", read_data(".5", {K_LONG}), "0 @2");
    CHECK_TEXT("READ ULONG '.5'", read_data(".5", {K_ULONG}), "0 @2");
    CHECK_TEXT("READ INT64 '.5'", read_data(".5", {K_INT64}), "1 @2");
    CHECK_TEXT("READ UINT64 '.5'", read_data(".5", {K_UINT64}), "1 @2");
    CHECK_TEXT("READ SINGLE '.5'", read_data(".5", {K_SINGLE}), "0.5 @2");
    CHECK_TEXT("READ DOUBLE '.5'", read_data(".5", {K_DOUBLE}), "0.5 @2");
    CHECK_TEXT("READ FLOAT '.5'", read_data(".5", {K_FLOAT}), "0.5/3FFE8000000000000000 @2");
    CHECK_TEXT("READ BIT '.5'", read_data(".5", {K_BIT}), "0 @2");
    CHECK_TEXT("READ UBIT3 '.5'", read_data(".5", {K_UBIT3}), "0 @2");
    CHECK_TEXT("READ BYTE '-.5'", read_data("-.5", {K_BYTE}), "0 @3");
    CHECK_TEXT("READ UBYTE '-.5'", read_data("-.5", {K_UBYTE}), "0 @3");
    CHECK_TEXT("READ INTEGER '-.5'", read_data("-.5", {K_INTEGER}), "0 @3");
    CHECK_TEXT("READ UINTEGER '-.5'", read_data("-.5", {K_UINTEGER}), "0 @3");
    CHECK_TEXT("READ LONG '-.5'", read_data("-.5", {K_LONG}), "0 @3");
    CHECK_TEXT("READ ULONG '-.5'", read_data("-.5", {K_ULONG}), "0 @3");
    CHECK_TEXT("READ INT64 '-.5'", read_data("-.5", {K_INT64}), "-1 @3");
    CHECK_TEXT("READ UINT64 '-.5'", read_data("-.5", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '-.5'", read_data("-.5", {K_SINGLE}), "-0.5 @3");
    CHECK_TEXT("READ DOUBLE '-.5'", read_data("-.5", {K_DOUBLE}), "-0.5 @3");
    CHECK_TEXT("READ FLOAT '-.5'", read_data("-.5", {K_FLOAT}), "-0.5/BFFE8000000000000000 @3");
    CHECK_TEXT("READ BIT '-.5'", read_data("-.5", {K_BIT}), "0 @3");
    CHECK_TEXT("READ UBIT3 '-.5'", read_data("-.5", {K_UBIT3}), "0 @3");
    CHECK_TEXT("READ BYTE '5.'", read_data("5.", {K_BYTE}), "5 @2");
    CHECK_TEXT("READ UBYTE '5.'", read_data("5.", {K_UBYTE}), "5 @2");
    CHECK_TEXT("READ INTEGER '5.'", read_data("5.", {K_INTEGER}), "5 @2");
    CHECK_TEXT("READ UINTEGER '5.'", read_data("5.", {K_UINTEGER}), "5 @2");
    CHECK_TEXT("READ LONG '5.'", read_data("5.", {K_LONG}), "5 @2");
    CHECK_TEXT("READ ULONG '5.'", read_data("5.", {K_ULONG}), "5 @2");
    CHECK_TEXT("READ INT64 '5.'", read_data("5.", {K_INT64}), "5 @2");
    CHECK_TEXT("READ UINT64 '5.'", read_data("5.", {K_UINT64}), "5 @2");
    CHECK_TEXT("READ SINGLE '5.'", read_data("5.", {K_SINGLE}), "5 @2");
    CHECK_TEXT("READ DOUBLE '5.'", read_data("5.", {K_DOUBLE}), "5 @2");
    CHECK_TEXT("READ FLOAT '5.'", read_data("5.", {K_FLOAT}), "5/4001A000000000000000 @2");
    CHECK_TEXT("READ BIT '5.'", read_data("5.", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '5.'", read_data("5.", {K_UBIT3}), "5 @2");
    CHECK_TEXT("READ BYTE '&HFF'", read_data("&HFF", {K_BYTE}), "-1 @4");
    CHECK_TEXT("READ UBYTE '&HFF'", read_data("&HFF", {K_UBYTE}), "255 @4");
    CHECK_TEXT("READ INTEGER '&HFF'", read_data("&HFF", {K_INTEGER}), "255 @4");
    CHECK_TEXT("READ UINTEGER '&HFF'", read_data("&HFF", {K_UINTEGER}), "255 @4");
    CHECK_TEXT("READ LONG '&HFF'", read_data("&HFF", {K_LONG}), "255 @4");
    CHECK_TEXT("READ ULONG '&HFF'", read_data("&HFF", {K_ULONG}), "255 @4");
    CHECK_TEXT("READ INT64 '&HFF'", read_data("&HFF", {K_INT64}), "255 @4");
    CHECK_TEXT("READ UINT64 '&HFF'", read_data("&HFF", {K_UINT64}), "255 @4");
    CHECK_TEXT("READ SINGLE '&HFF'", read_data("&HFF", {K_SINGLE}), "255 @4");
    CHECK_TEXT("READ DOUBLE '&HFF'", read_data("&HFF", {K_DOUBLE}), "255 @4");
    CHECK_TEXT("READ FLOAT '&HFF'", read_data("&HFF", {K_FLOAT}), "255/4006FF00000000000000 @4");
    CHECK_TEXT("READ BIT '&HFF'", read_data("&HFF", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '&HFF'", read_data("&HFF", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '&H8000'", read_data("&H8000", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '&H8000'", read_data("&H8000", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '&H8000'", read_data("&H8000", {K_INTEGER}), "-32768 @6");
    CHECK_TEXT("READ UINTEGER '&H8000'", read_data("&H8000", {K_UINTEGER}), "32768 @6");
    CHECK_TEXT("READ LONG '&H8000'", read_data("&H8000", {K_LONG}), "32768 @6");
    CHECK_TEXT("READ ULONG '&H8000'", read_data("&H8000", {K_ULONG}), "32768 @6");
    CHECK_TEXT("READ INT64 '&H8000'", read_data("&H8000", {K_INT64}), "32768 @6");
    CHECK_TEXT("READ UINT64 '&H8000'", read_data("&H8000", {K_UINT64}), "32768 @6");
    CHECK_TEXT("READ SINGLE '&H8000'", read_data("&H8000", {K_SINGLE}), "32768 @6");
    CHECK_TEXT("READ DOUBLE '&H8000'", read_data("&H8000", {K_DOUBLE}), "32768 @6");
    CHECK_TEXT("READ FLOAT '&H8000'", read_data("&H8000", {K_FLOAT}), "32768/400E8000000000000000 @6");
    CHECK_TEXT("READ BIT '&H8000'", read_data("&H8000", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '&H8000'", read_data("&H8000", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_LONG}), "-1 @10");
    CHECK_TEXT("READ ULONG '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_ULONG}), "4294967295 @10");
    CHECK_TEXT("READ INT64 '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_INT64}), "4294967295 @10");
    CHECK_TEXT("READ UINT64 '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_UINT64}), "4294967295 @10");
    CHECK_TEXT("READ SINGLE '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_SINGLE}), "4294967295 @10");
    CHECK_TEXT("READ DOUBLE '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_DOUBLE}), "4294967295 @10");
    CHECK_TEXT("READ FLOAT '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_FLOAT}), "4294967295/401EFFFFFFFF00000000 @10");
    CHECK_TEXT("READ BIT '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '&HFFFFFFFF'", read_data("&HFFFFFFFF", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_INT64}), "-1 @18");
    CHECK_TEXT("READ UINT64 '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_UINT64}), "18446744073709551615 @18");
    CHECK_TEXT("READ SINGLE '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_SINGLE}), "-1 @18");
    CHECK_TEXT("READ DOUBLE '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_DOUBLE}), "-1 @18");
    CHECK_TEXT("READ FLOAT '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_FLOAT}), "-1/BFFF8000000000000000 @18");
    CHECK_TEXT("READ BIT '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '&HFFFFFFFFFFFFFFFF'", read_data("&HFFFFFFFFFFFFFFFF", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '&O17'", read_data("&O17", {K_BYTE}), "15 @4");
    CHECK_TEXT("READ UBYTE '&O17'", read_data("&O17", {K_UBYTE}), "15 @4");
    CHECK_TEXT("READ INTEGER '&O17'", read_data("&O17", {K_INTEGER}), "15 @4");
    CHECK_TEXT("READ UINTEGER '&O17'", read_data("&O17", {K_UINTEGER}), "15 @4");
    CHECK_TEXT("READ LONG '&O17'", read_data("&O17", {K_LONG}), "15 @4");
    CHECK_TEXT("READ ULONG '&O17'", read_data("&O17", {K_ULONG}), "15 @4");
    CHECK_TEXT("READ INT64 '&O17'", read_data("&O17", {K_INT64}), "15 @4");
    CHECK_TEXT("READ UINT64 '&O17'", read_data("&O17", {K_UINT64}), "15 @4");
    CHECK_TEXT("READ SINGLE '&O17'", read_data("&O17", {K_SINGLE}), "15 @4");
    CHECK_TEXT("READ DOUBLE '&O17'", read_data("&O17", {K_DOUBLE}), "15 @4");
    CHECK_TEXT("READ FLOAT '&O17'", read_data("&O17", {K_FLOAT}), "15/4002F000000000000000 @4");
    CHECK_TEXT("READ BIT '&O17'", read_data("&O17", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '&O17'", read_data("&O17", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '&B101'", read_data("&B101", {K_BYTE}), "5 @5");
    CHECK_TEXT("READ UBYTE '&B101'", read_data("&B101", {K_UBYTE}), "5 @5");
    CHECK_TEXT("READ INTEGER '&B101'", read_data("&B101", {K_INTEGER}), "5 @5");
    CHECK_TEXT("READ UINTEGER '&B101'", read_data("&B101", {K_UINTEGER}), "5 @5");
    CHECK_TEXT("READ LONG '&B101'", read_data("&B101", {K_LONG}), "5 @5");
    CHECK_TEXT("READ ULONG '&B101'", read_data("&B101", {K_ULONG}), "5 @5");
    CHECK_TEXT("READ INT64 '&B101'", read_data("&B101", {K_INT64}), "5 @5");
    CHECK_TEXT("READ UINT64 '&B101'", read_data("&B101", {K_UINT64}), "5 @5");
    CHECK_TEXT("READ SINGLE '&B101'", read_data("&B101", {K_SINGLE}), "5 @5");
    CHECK_TEXT("READ DOUBLE '&B101'", read_data("&B101", {K_DOUBLE}), "5 @5");
    CHECK_TEXT("READ FLOAT '&B101'", read_data("&B101", {K_FLOAT}), "5/4001A000000000000000 @5");
    CHECK_TEXT("READ BIT '&B101'", read_data("&B101", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '&B101'", read_data("&B101", {K_UBIT3}), "5 @5");
    CHECK_TEXT("READ BYTE '&H'", read_data("&H", {K_BYTE}), "0 @2");
    CHECK_TEXT("READ UBYTE '&H'", read_data("&H", {K_UBYTE}), "0 @2");
    CHECK_TEXT("READ INTEGER '&H'", read_data("&H", {K_INTEGER}), "0 @2");
    CHECK_TEXT("READ UINTEGER '&H'", read_data("&H", {K_UINTEGER}), "0 @2");
    CHECK_TEXT("READ LONG '&H'", read_data("&H", {K_LONG}), "0 @2");
    CHECK_TEXT("READ ULONG '&H'", read_data("&H", {K_ULONG}), "0 @2");
    CHECK_TEXT("READ INT64 '&H'", read_data("&H", {K_INT64}), "0 @2");
    CHECK_TEXT("READ UINT64 '&H'", read_data("&H", {K_UINT64}), "0 @2");
    CHECK_TEXT("READ SINGLE '&H'", read_data("&H", {K_SINGLE}), "0 @2");
    CHECK_TEXT("READ DOUBLE '&H'", read_data("&H", {K_DOUBLE}), "0 @2");
    CHECK_TEXT("READ FLOAT '&H'", read_data("&H", {K_FLOAT}), "0/00000000000000000000 @2");
    CHECK_TEXT("READ BIT '&H'", read_data("&H", {K_BIT}), "0 @2");
    CHECK_TEXT("READ UBIT3 '&H'", read_data("&H", {K_UBIT3}), "0 @2");
    CHECK_TEXT("READ BYTE '&HG'", read_data("&HG", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE '&HG'", read_data("&HG", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER '&HG'", read_data("&HG", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER '&HG'", read_data("&HG", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG '&HG'", read_data("&HG", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG '&HG'", read_data("&HG", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 '&HG'", read_data("&HG", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 '&HG'", read_data("&HG", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE '&HG'", read_data("&HG", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE '&HG'", read_data("&HG", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT '&HG'", read_data("&HG", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT '&HG'", read_data("&HG", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 '&HG'", read_data("&HG", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE 'abc'", read_data("abc", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE 'abc'", read_data("abc", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER 'abc'", read_data("abc", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER 'abc'", read_data("abc", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG 'abc'", read_data("abc", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG 'abc'", read_data("abc", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 'abc'", read_data("abc", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 'abc'", read_data("abc", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE 'abc'", read_data("abc", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE 'abc'", read_data("abc", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT 'abc'", read_data("abc", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT 'abc'", read_data("abc", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 'abc'", read_data("abc", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE ''", read_data("", {K_BYTE}), "0!4 @0");
    CHECK_TEXT("READ UBYTE ''", read_data("", {K_UBYTE}), "0!4 @0");
    CHECK_TEXT("READ INTEGER ''", read_data("", {K_INTEGER}), "0!4 @0");
    CHECK_TEXT("READ UINTEGER ''", read_data("", {K_UINTEGER}), "0!4 @0");
    CHECK_TEXT("READ LONG ''", read_data("", {K_LONG}), "0!4 @0");
    CHECK_TEXT("READ ULONG ''", read_data("", {K_ULONG}), "0!4 @0");
    CHECK_TEXT("READ INT64 ''", read_data("", {K_INT64}), "0!4 @0");
    CHECK_TEXT("READ UINT64 ''", read_data("", {K_UINT64}), "0!4 @0");
    CHECK_TEXT("READ SINGLE ''", read_data("", {K_SINGLE}), "0!4 @0");
    CHECK_TEXT("READ DOUBLE ''", read_data("", {K_DOUBLE}), "0!4 @0");
    CHECK_TEXT("READ FLOAT ''", read_data("", {K_FLOAT}), "0/00000000000000000000!4 @0");
    CHECK_TEXT("READ BIT ''", read_data("", {K_BIT}), "0!4 @0");
    CHECK_TEXT("READ UBIT3 ''", read_data("", {K_UBIT3}), "0!4 @0");
    CHECK_TEXT("READ BYTE '1 2'", read_data("1 2", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE '1 2'", read_data("1 2", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER '1 2'", read_data("1 2", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER '1 2'", read_data("1 2", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG '1 2'", read_data("1 2", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG '1 2'", read_data("1 2", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 '1 2'", read_data("1 2", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 '1 2'", read_data("1 2", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE '1 2'", read_data("1 2", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE '1 2'", read_data("1 2", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT '1 2'", read_data("1 2", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT '1 2'", read_data("1 2", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 '1 2'", read_data("1 2", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE '12abc'", read_data("12abc", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE '12abc'", read_data("12abc", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER '12abc'", read_data("12abc", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER '12abc'", read_data("12abc", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG '12abc'", read_data("12abc", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG '12abc'", read_data("12abc", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 '12abc'", read_data("12abc", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 '12abc'", read_data("12abc", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE '12abc'", read_data("12abc", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE '12abc'", read_data("12abc", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT '12abc'", read_data("12abc", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT '12abc'", read_data("12abc", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 '12abc'", read_data("12abc", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE '1E400'", read_data("1E400", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '1E400'", read_data("1E400", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '1E400'", read_data("1E400", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '1E400'", read_data("1E400", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '1E400'", read_data("1E400", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '1E400'", read_data("1E400", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '1E400'", read_data("1E400", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '1E400'", read_data("1E400", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '1E400'", read_data("1E400", {K_SINGLE}), "0!6 @0");
    CHECK_TEXT("READ DOUBLE '1E400'", read_data("1E400", {K_DOUBLE}), "0!6 @0");
    CHECK_TEXT("READ FLOAT '1E400'", read_data("1E400", {K_FLOAT}), "0/00000000000000000000!6 @0");
    CHECK_TEXT("READ BIT '1E400'", read_data("1E400", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1E400'", read_data("1E400", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '1E-400'", read_data("1E-400", {K_BYTE}), "0 @6");
    CHECK_TEXT("READ UBYTE '1E-400'", read_data("1E-400", {K_UBYTE}), "0 @6");
    CHECK_TEXT("READ INTEGER '1E-400'", read_data("1E-400", {K_INTEGER}), "0 @6");
    CHECK_TEXT("READ UINTEGER '1E-400'", read_data("1E-400", {K_UINTEGER}), "0 @6");
    CHECK_TEXT("READ LONG '1E-400'", read_data("1E-400", {K_LONG}), "0 @6");
    CHECK_TEXT("READ ULONG '1E-400'", read_data("1E-400", {K_ULONG}), "0 @6");
    CHECK_TEXT("READ INT64 '1E-400'", read_data("1E-400", {K_INT64}), "0 @6");
    CHECK_TEXT("READ UINT64 '1E-400'", read_data("1E-400", {K_UINT64}), "0 @6");
    CHECK_TEXT("READ SINGLE '1E-400'", read_data("1E-400", {K_SINGLE}), "0 @6");
    CHECK_TEXT("READ DOUBLE '1E-400'", read_data("1E-400", {K_DOUBLE}), "0 @6");
    CHECK_TEXT("READ FLOAT '1E-400'", read_data("1E-400", {K_FLOAT}), "0/00000000000000000000 @6");
    CHECK_TEXT("READ BIT '1E-400'", read_data("1E-400", {K_BIT}), "0 @6");
    CHECK_TEXT("READ UBIT3 '1E-400'", read_data("1E-400", {K_UBIT3}), "0 @6");
    CHECK_TEXT("READ BYTE '3.402824E+38'", read_data("3.402824E+38", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '3.402824E+38'", read_data("3.402824E+38", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '3.402824E+38'", read_data("3.402824E+38", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '3.402824E+38'", read_data("3.402824E+38", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '3.402824E+38'", read_data("3.402824E+38", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '3.402824E+38'", read_data("3.402824E+38", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '3.402824E+38'", read_data("3.402824E+38", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '3.402824E+38'", read_data("3.402824E+38", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '3.402824E+38'", read_data("3.402824E+38", {K_SINGLE}), "0!6 @0");
    CHECK_TEXT("READ DOUBLE '3.402824E+38'", read_data("3.402824E+38", {K_DOUBLE}), "3.4028239999999999e+38 @12");
    CHECK_TEXT("READ FLOAT '3.402824E+38'", read_data("3.402824E+38", {K_FLOAT}), "3.4028239999999999e+38/407F800000D0C21B3000 @12");
    CHECK_TEXT("READ BIT '3.402824E+38'", read_data("3.402824E+38", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '3.402824E+38'", read_data("3.402824E+38", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '1.8D+308'", read_data("1.8D+308", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '1.8D+308'", read_data("1.8D+308", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '1.8D+308'", read_data("1.8D+308", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '1.8D+308'", read_data("1.8D+308", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '1.8D+308'", read_data("1.8D+308", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '1.8D+308'", read_data("1.8D+308", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '1.8D+308'", read_data("1.8D+308", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '1.8D+308'", read_data("1.8D+308", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '1.8D+308'", read_data("1.8D+308", {K_SINGLE}), "0!6 @0");
    CHECK_TEXT("READ DOUBLE '1.8D+308'", read_data("1.8D+308", {K_DOUBLE}), "0!6 @0");
    CHECK_TEXT("READ FLOAT '1.8D+308'", read_data("1.8D+308", {K_FLOAT}), "0/00000000000000000000!6 @0");
    CHECK_TEXT("READ BIT '1.8D+308'", read_data("1.8D+308", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1.8D+308'", read_data("1.8D+308", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_BYTE}), "0!6 @0");
    CHECK_TEXT("READ UBYTE '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_UBYTE}), "0!6 @0");
    CHECK_TEXT("READ INTEGER '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_INTEGER}), "0!6 @0");
    CHECK_TEXT("READ UINTEGER '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_UINTEGER}), "0!6 @0");
    CHECK_TEXT("READ LONG '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_LONG}), "0!6 @0");
    CHECK_TEXT("READ ULONG '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_ULONG}), "0!6 @0");
    CHECK_TEXT("READ INT64 '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_INT64}), "0!6 @0");
    CHECK_TEXT("READ UINT64 '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_UINT64}), "0!6 @0");
    CHECK_TEXT("READ SINGLE '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_SINGLE}), "1.2345678901234568e+29 @30");
    CHECK_TEXT("READ DOUBLE '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_DOUBLE}), "1.2345678901234568e+29 @30");
    CHECK_TEXT("READ FLOAT '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_FLOAT}), "1.2345678901234568e+29/405FC77487FB61B9F000 @30");
    CHECK_TEXT("READ BIT '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '123456789012345678901234567890'", read_data("123456789012345678901234567890", {K_UBIT3}), "0!6 @0");
    CHECK_TEXT("READ BYTE '--5'", read_data("--5", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE '--5'", read_data("--5", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER '--5'", read_data("--5", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER '--5'", read_data("--5", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG '--5'", read_data("--5", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG '--5'", read_data("--5", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 '--5'", read_data("--5", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 '--5'", read_data("--5", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE '--5'", read_data("--5", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE '--5'", read_data("--5", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT '--5'", read_data("--5", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT '--5'", read_data("--5", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 '--5'", read_data("--5", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE '- 5'", read_data("- 5", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE '- 5'", read_data("- 5", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER '- 5'", read_data("- 5", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER '- 5'", read_data("- 5", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG '- 5'", read_data("- 5", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG '- 5'", read_data("- 5", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 '- 5'", read_data("- 5", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 '- 5'", read_data("- 5", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE '- 5'", read_data("- 5", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE '- 5'", read_data("- 5", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT '- 5'", read_data("- 5", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT '- 5'", read_data("- 5", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 '- 5'", read_data("- 5", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE '1e+'", read_data("1e+", {K_BYTE}), "1 @3");
    CHECK_TEXT("READ UBYTE '1e+'", read_data("1e+", {K_UBYTE}), "1 @3");
    CHECK_TEXT("READ INTEGER '1e+'", read_data("1e+", {K_INTEGER}), "1 @3");
    CHECK_TEXT("READ UINTEGER '1e+'", read_data("1e+", {K_UINTEGER}), "1 @3");
    CHECK_TEXT("READ LONG '1e+'", read_data("1e+", {K_LONG}), "1 @3");
    CHECK_TEXT("READ ULONG '1e+'", read_data("1e+", {K_ULONG}), "1 @3");
    CHECK_TEXT("READ INT64 '1e+'", read_data("1e+", {K_INT64}), "1 @3");
    CHECK_TEXT("READ UINT64 '1e+'", read_data("1e+", {K_UINT64}), "1 @3");
    CHECK_TEXT("READ SINGLE '1e+'", read_data("1e+", {K_SINGLE}), "1 @3");
    CHECK_TEXT("READ DOUBLE '1e+'", read_data("1e+", {K_DOUBLE}), "1 @3");
    CHECK_TEXT("READ FLOAT '1e+'", read_data("1e+", {K_FLOAT}), "1/3FFF8000000000000000 @3");
    CHECK_TEXT("READ BIT '1e+'", read_data("1e+", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '1e+'", read_data("1e+", {K_UBIT3}), "1 @3");
    CHECK_TEXT("READ BYTE '1.2.3'", read_data("1.2.3", {K_BYTE}), "0!2 @0");
    CHECK_TEXT("READ UBYTE '1.2.3'", read_data("1.2.3", {K_UBYTE}), "0!2 @0");
    CHECK_TEXT("READ INTEGER '1.2.3'", read_data("1.2.3", {K_INTEGER}), "0!2 @0");
    CHECK_TEXT("READ UINTEGER '1.2.3'", read_data("1.2.3", {K_UINTEGER}), "0!2 @0");
    CHECK_TEXT("READ LONG '1.2.3'", read_data("1.2.3", {K_LONG}), "0!2 @0");
    CHECK_TEXT("READ ULONG '1.2.3'", read_data("1.2.3", {K_ULONG}), "0!2 @0");
    CHECK_TEXT("READ INT64 '1.2.3'", read_data("1.2.3", {K_INT64}), "0!2 @0");
    CHECK_TEXT("READ UINT64 '1.2.3'", read_data("1.2.3", {K_UINT64}), "0!2 @0");
    CHECK_TEXT("READ SINGLE '1.2.3'", read_data("1.2.3", {K_SINGLE}), "0!2 @0");
    CHECK_TEXT("READ DOUBLE '1.2.3'", read_data("1.2.3", {K_DOUBLE}), "0!2 @0");
    CHECK_TEXT("READ FLOAT '1.2.3'", read_data("1.2.3", {K_FLOAT}), "0/00000000000000000000!2 @0");
    CHECK_TEXT("READ BIT '1.2.3'", read_data("1.2.3", {K_BIT}), "0!2 @0");
    CHECK_TEXT("READ UBIT3 '1.2.3'", read_data("1.2.3", {K_UBIT3}), "0!2 @0");
    CHECK_TEXT("READ BYTE '00042'", read_data("00042", {K_BYTE}), "42 @5");
    CHECK_TEXT("READ UBYTE '00042'", read_data("00042", {K_UBYTE}), "42 @5");
    CHECK_TEXT("READ INTEGER '00042'", read_data("00042", {K_INTEGER}), "42 @5");
    CHECK_TEXT("READ UINTEGER '00042'", read_data("00042", {K_UINTEGER}), "42 @5");
    CHECK_TEXT("READ LONG '00042'", read_data("00042", {K_LONG}), "42 @5");
    CHECK_TEXT("READ ULONG '00042'", read_data("00042", {K_ULONG}), "42 @5");
    CHECK_TEXT("READ INT64 '00042'", read_data("00042", {K_INT64}), "42 @5");
    CHECK_TEXT("READ UINT64 '00042'", read_data("00042", {K_UINT64}), "42 @5");
    CHECK_TEXT("READ SINGLE '00042'", read_data("00042", {K_SINGLE}), "42 @5");
    CHECK_TEXT("READ DOUBLE '00042'", read_data("00042", {K_DOUBLE}), "42 @5");
    CHECK_TEXT("READ FLOAT '00042'", read_data("00042", {K_FLOAT}), "42/4004A800000000000000 @5");
    CHECK_TEXT("READ BIT '00042'", read_data("00042", {K_BIT}), "0!6 @0");
    CHECK_TEXT("READ UBIT3 '00042'", read_data("00042", {K_UBIT3}), "0!6 @0");
}

void check_read_lists() {
    // READ of strings and of lists, and past the end of DATA (error 4).
    CHECK_TEXT("READ STRING 'hello'", read_data("hello", {K_STRING}), "\"hello\" @5");
    CHECK_TEXT("READ STRING 'hello', then one more", read_data("hello,x", {K_STRING, K_STRING}), "\"hello\" \"x\" @7");
    CHECK_TEXT("READ STRING '\"quoted\"'", read_data("\"quoted\"", {K_STRING}), "\"quoted\" @8");
    CHECK_TEXT("READ STRING '\"quoted\"', then one more", read_data("\"quoted\",x", {K_STRING, K_STRING}), "\"quoted\" \"x\" @10");
    CHECK_TEXT("READ STRING '\"a,b\"'", read_data("\"a,b\"", {K_STRING}), "\"a,b\" @5");
    CHECK_TEXT("READ STRING '\"a,b\"', then one more", read_data("\"a,b\",x", {K_STRING, K_STRING}), "\"a,b\" \"x\" @7");
    CHECK_TEXT("READ STRING ' lead'", read_data(" lead", {K_STRING}), "\" lead\" @5");
    CHECK_TEXT("READ STRING ' lead', then one more", read_data(" lead,x", {K_STRING, K_STRING}), "\" lead\" \"x\" @7");
    CHECK_TEXT("READ STRING 'trail '", read_data("trail ", {K_STRING}), "\"trail \" @6");
    CHECK_TEXT("READ STRING 'trail ', then one more", read_data("trail ,x", {K_STRING, K_STRING}), "\"trail \" \"x\" @8");
    CHECK_TEXT("READ STRING '\"q\"x'", read_data("\"q\"x", {K_STRING}), "\"\"!4 @3");
    CHECK_TEXT("READ STRING '\"q\"x', then one more", read_data("\"q\"x,x", {K_STRING, K_STRING}), "\"\"!4 \"x\" @5");
    CHECK_TEXT("READ STRING '\"\"'", read_data("\"\"", {K_STRING}), "\"\" @2");
    CHECK_TEXT("READ STRING '\"\"', then one more", read_data("\"\",x", {K_STRING, K_STRING}), "\"\" \"x\" @4");
    CHECK_TEXT("READ STRING ''", read_data("", {K_STRING}), "\"\"!4 @0");
    CHECK_TEXT("READ STRING '', then one more", read_data(",x", {K_STRING, K_STRING}), "\"\" \"x\" @2");
    CHECK_TEXT("READ STRING '\"open'", read_data("\"open", {K_STRING}), "\"open\" @5");
    CHECK_TEXT("READ STRING '\"open', then one more", read_data("\"open,x", {K_STRING, K_STRING}), "\"open,x\" \"\"!4 @7");
    CHECK_TEXT("READ STRING 'a\"b'", read_data("a\"b", {K_STRING}), "\"a\"b\" @3");
    CHECK_TEXT("READ STRING 'a\"b', then one more", read_data("a\"b,x", {K_STRING, K_STRING}), "\"a\"b\" \"x\" @5");
    CHECK_TEXT("READ K_INTEGER, K_INTEGER, K_INTEGER from '1,2,3'", read_data("1,2,3", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 2 3 @5");
    CHECK_TEXT("READ K_INTEGER, K_STRING, K_INTEGER from '1,two,3'", read_data("1,two,3", {K_INTEGER, K_STRING, K_INTEGER}), "1 \"two\" 3 @7");
    CHECK_TEXT("READ K_INTEGER, K_INTEGER, K_INTEGER from '1,2'", read_data("1,2", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 2 0!4 @3");
    CHECK_TEXT("READ K_INTEGER from ''", read_data("", {K_INTEGER}), "0!4 @0");
    CHECK_TEXT("READ K_STRING from ''", read_data("", {K_STRING}), "\"\"!4 @0");
    CHECK_TEXT("READ K_STRING, K_STRING, K_STRING from 'x,,y'", read_data("x,,y", {K_STRING, K_STRING, K_STRING}), "\"x\" \"\" \"y\" @4");
    CHECK_TEXT("READ K_INTEGER, K_INTEGER from ','", read_data(",", {K_INTEGER, K_INTEGER}), "0 0!4 @1");
    CHECK_TEXT("READ K_INT64, K_INT64, K_INT64 from '1,2'", read_data("1,2", {K_INT64, K_INT64, K_INT64}), "1 2 0!4 @3");
    CHECK_TEXT("READ K_UINT64, K_UINT64 from '1'", read_data("1", {K_UINT64, K_UINT64}), "1 0!4 @1");
    CHECK_TEXT("READ K_DOUBLE, K_DOUBLE from '1.5 ,2'", read_data("1.5 ,2", {K_DOUBLE, K_DOUBLE}), "0!2 0!2 @0");
    CHECK_TEXT("READ K_INTEGER, K_INTEGER from 'abc,1'", read_data("abc,1", {K_INTEGER, K_INTEGER}), "0!2 0!2 @0");
}

void check_input() {
    // INPUT # and LINE INPUT # from a file: each value (with its error), then EOF.
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER, K_INTEGER from '1,2,3'", input_file("1,2,3", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 2 3 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER, K_INTEGER from '1 2 3'", input_file("1 2 3", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 2 3 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER, K_INTEGER from '1\\r\\n2\\r\\n3\\r\\n'", input_file("1\015\0122\015\0123\015\012", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 2 3 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER, K_INTEGER from '1\\n2\\n3'", input_file("1\0122\0123", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 2 3 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER, K_INTEGER from '1\\r2\\r3'", input_file("1\0152\0153", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 2 3 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER from '  1  ,  2  '", input_file("  1  ,  2  ", {K_INTEGER, K_INTEGER}), "1 2 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER from '1\\t2'", input_file("1\0112", {K_INTEGER, K_INTEGER}), "1 0!62 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER, K_INTEGER from '1,,3'", input_file("1,,3", {K_INTEGER, K_INTEGER, K_INTEGER}), "1 0 3 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER from '1,'", input_file("1,", {K_INTEGER, K_INTEGER}), "1 0!62 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER from '1'", input_file("1", {K_INTEGER, K_INTEGER}), "1 0!62 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER from ''", input_file("", {K_INTEGER}), "0!62 eof-1");
    CHECK_TEXT("INPUT # K_STRING from ''", input_file("", {K_STRING}), "\"\"!62 eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_STRING from 'abc,def'", input_file("abc,def", {K_STRING, K_STRING}), "\"abc\" \"def\" eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_STRING from '\"a,b\",c'", input_file("\"a,b\",c", {K_STRING, K_STRING}), "\"a,b\" \"c\" eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_STRING from '\"a\"b,c'", input_file("\"a\"b,c", {K_STRING, K_STRING}), "\"a\" \"c\" eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_STRING from '  spaced  ,x'", input_file("  spaced  ,x", {K_STRING, K_STRING}), "\"spaced\" \"x\" eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_STRING from '\"q\" ,x'", input_file("\"q\" ,x", {K_STRING, K_STRING}), "\"q\" \"x\" eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_STRING from 'one two\\r\\nthree'", input_file("one two\015\012three", {K_STRING, K_STRING}), "\"one two\" \"three\" eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE from 'a,b\\r\\nc'", input_file("a,b\015\012c", {K_LINE, K_LINE}), "\"a,b\" \"c\" eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE from 'a\\nb'", input_file("a\012b", {K_LINE, K_LINE}), "\"a\" \"b\" eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE from 'a\\rb'", input_file("a\015b", {K_LINE, K_LINE}), "\"a\" \"b\" eof-1");
    CHECK_TEXT("INPUT # K_LINE from '\"q,r\"'", input_file("\"q,r\"", {K_LINE}), "\"\"q,r\"\" eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE from 'last'", input_file("last", {K_LINE, K_LINE}), "\"last\" \"\"!62 eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE from '\\r\\nb'", input_file("\015\012b", {K_LINE, K_LINE}), "\"\" \"b\" eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE, K_LINE, K_LINE from 'a\\n\\n\\nb'", input_file("a\012\012\012b", {K_LINE, K_LINE, K_LINE, K_LINE}), "\"a\" \"\" \"\" \"b\" eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE from 'a\\n\\rb'", input_file("a\012\015b", {K_LINE, K_LINE}), "\"a\" \"b\" eof-1");
    CHECK_TEXT("INPUT # K_LINE, K_LINE from 'a\\x1ab'", input_file("a\032b", {K_LINE, K_LINE}), "\"a\" \"\"!62 eof-1");
    CHECK_TEXT("INPUT # K_LINE from '\\x1ab'", input_file("\032b", {K_LINE}), "\"\"!62 eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_STRING from 'x\\x1ay'", input_file("x\032y", {K_STRING, K_STRING}), "\"x\" \"\"!62 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER from '1\\x1a2'", input_file("1\0322", {K_INTEGER, K_INTEGER}), "1 0!62 eof-1");
    CHECK_TEXT("INPUT # K_SINGLE, K_DOUBLE, K_FLOAT from '1.5,2.5,-3'", input_file("1.5,2.5,-3", {K_SINGLE, K_DOUBLE, K_FLOAT}), "1.5 2.5 -3/C000C000000000000000 eof-1");
    CHECK_TEXT("INPUT # K_UBYTE, K_INTEGER, K_LONG from '&HFF,&O17,&B11'", input_file("&HFF,&O17,&B11", {K_UBYTE, K_INTEGER, K_LONG}), "255 15 3 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_UINT64 from '9223372036854775807,18446744073709551615'", input_file("9223372036854775807,18446744073709551615", {K_INT64, K_UINT64}), "9223372036854775807 18446744073709551615 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_UINT64 from '-1,-1'", input_file("-1,-1", {K_INT64, K_UINT64}), "-1 0!6 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_UINT64 from 'abc,abc'", input_file("abc,abc", {K_INT64, K_UINT64}), "0 0 eof-1");
    CHECK_TEXT("INPUT # K_UBYTE, K_INTEGER from '300,70000'", input_file("300,70000", {K_UBYTE, K_INTEGER}), "0!6 0!6 eof-1");
    CHECK_TEXT("INPUT # K_LONG, K_LONG from '1e3 2d1'", input_file("1e3 2d1", {K_LONG, K_LONG}), "1000 20 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER from '12abc,5'", input_file("12abc,5", {K_INTEGER, K_INTEGER}), "12 5 eof-1");
    CHECK_TEXT("INPUT # K_INTEGER, K_INTEGER from '\"5\",6'", input_file("\"5\",6", {K_INTEGER, K_INTEGER}), "0 6 eof-1");
    CHECK_TEXT("INPUT # K_STRING, K_INTEGER, K_INTEGER from '5 6\\r\\n7'", input_file("5 6\015\0127", {K_STRING, K_INTEGER, K_INTEGER}), "\"5 6\" 7 0!62 eof-1");
    CHECK_TEXT("INPUT # K_INT64 from ''", input_file("", {K_INT64}), "0!62 eof-1");
    CHECK_TEXT("INPUT # K_UINT64 from ''", input_file("", {K_UINT64}), "0!62 eof-1");
    CHECK_TEXT("INPUT # K_SINGLE from ''", input_file("", {K_SINGLE}), "0!62 eof-1");
    CHECK_TEXT("INPUT # K_LINE from ''", input_file("", {K_LINE}), "\"\"!62 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_INT64 from '99999999999999999999,1'", input_file("99999999999999999999,1", {K_INT64, K_INT64}), "0!6 1 eof-1");
    CHECK_TEXT("INPUT # K_UINT64, K_UINT64 from '99999999999999999999,1'", input_file("99999999999999999999,1", {K_UINT64, K_UINT64}), "0!6 1 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_INT64 from '-9223372036854775809,1'", input_file("-9223372036854775809,1", {K_INT64, K_INT64}), "0!6 1 eof-1");
    CHECK_TEXT("INPUT # K_DOUBLE, K_DOUBLE from '1e999,1'", input_file("1e999,1", {K_DOUBLE, K_DOUBLE}), "0!6 1 eof-1");
    CHECK_TEXT("INPUT # K_SINGLE, K_SINGLE from '1e39,1'", input_file("1e39,1", {K_SINGLE, K_SINGLE}), "0!6 1 eof-1");
    CHECK_TEXT("INPUT # K_FLOAT, K_FLOAT from '1e5000,1'", input_file("1e5000,1", {K_FLOAT, K_FLOAT}), "0/00000000000000000000!6 1/3FFF8000000000000000 eof-1");
    CHECK_TEXT("INPUT # K_UBYTE, K_UBYTE from '-1,256'", input_file("-1,256", {K_UBYTE, K_UBYTE}), "0!6 0!6 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_UINT64 from '&H1FFFFFFFFFFFFFFFF,2'", input_file("&H1FFFFFFFFFFFFFFFF,2", {K_INT64, K_UINT64}), "0!6 2 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_UINT64 from '&HFFFFFFFFFFFFFFFF,&HFFFFFFFFFFFFFFFF'", input_file("&HFFFFFFFFFFFFFFFF,&HFFFFFFFFFFFFFFFF", {K_INT64, K_UINT64}), "-1 18446744073709551615 eof-1");
    CHECK_TEXT("INPUT # K_INT64, K_UINT64 from '1.5,2.5'", input_file("1.5,2.5", {K_INT64, K_UINT64}), "2 3 eof-1");
}

void check_print() {
    // PRINT # and WRITE # into a file opened for OUTPUT: what the file holds.
    CHECK_TEXT("PRINT # text", print_file([&] { print_items({{"abc", 0, 0, 1}}); }), "e0 abc\015\012");
    CHECK_TEXT("PRINT # text and no line end", print_file([&] { print_items({{"abc", 0, 0, 0}}); }), "e0 abc");
    CHECK_TEXT("PRINT # numbers", print_file([&] { print_items({{" 5", 1, 0, 0}, {"-3.5", 1, 0, 1}}); }), "e0  5 -3.5 \015\012");
    CHECK_TEXT("PRINT # commas", print_file([&] { print_items({{"a", 0, 1, 0}, {"b", 0, 1, 0}, {"c", 0, 0, 1}}); }), "e0 a             b             c\015\012");
    CHECK_TEXT("PRINT # a comma past the last zone", print_file([&] { print_items({{std::string(70, 'x'), 0, 1, 0}, {"y", 0, 0, 1}}); }), "e0 xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx              y\015\012");
    CHECK_TEXT("PRINT # a long line", print_file([&] { print_items({{std::string(200, 'z'), 0, 0, 1}}); }), "e0 zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz\015\012");
    CHECK_TEXT("PRINT # an empty line", print_file([&] { print_items({{"", 0, 0, 1}}); }), "e0 \015\012");
    CHECK_TEXT("PRINT # TAB", print_file([&] { print_items({{"a", 0, 0, 0}}); sub_file_print(1, func_tab(10), 0, 0, 0); print_items({{"b", 0, 0, 1}}); }), "e0 a        b\015\012");
    CHECK_TEXT("PRINT # TAB back", print_file([&] { print_items({{"abcdef", 0, 0, 0}}); sub_file_print(1, func_tab(3), 0, 0, 0); print_items({{"b", 0, 0, 1}}); }), "e0 abcdef\015\012  b\015\012");
    CHECK_TEXT("PRINT # SPC", print_file([&] { print_items({{"a", 0, 0, 0}}); sub_file_print(1, func_spc(4), 0, 0, 0); print_items({{"b", 0, 0, 1}}); }), "e0 a    b\015\012");
    CHECK_TEXT("PRINT # TAB after a line end", print_file([&] { print_items({{"line", 0, 0, 1}}); sub_file_print(1, func_tab(5), 0, 0, 0); print_items({{"t", 0, 0, 1}}); }), "e0 line\015\012    t\015\012");
    CHECK_TEXT("PRINT # control characters", print_file([&] { print_items({{std::string("a\r\nb\tc\007"), 0, 0, 1}}); }), "e0 a\015\012b\011c\007\015\012");
    CHECK_TEXT("PRINT # WRITE", print_file([&] { print_items({{"\"x\",", 0, 0, 0}, {"1,", 0, 0, 0}, {"2.5", 0, 0, 1}}); }), "e0 \"x\",1,2.5\015\012");
    CHECK_TEXT("PRINT # to a file not open", print_file([&] { sub_file_print(7, qbs_new_txt("x"), 0, 0, 1); }), "e52 ");
    CHECK_TEXT("PRINT # to file 0", print_file([&] { sub_file_print(0, qbs_new_txt("x"), 0, 0, 1); }), "e52 ");
    CHECK_TEXT("PRINT # while an error is pending", print_file([&] { error(5); print_items({{"lost", 0, 0, 1}}); }), "e5 ");
    // PRINT # to a file opened for INPUT, APPEND, RANDOM and BINARY.
    write_file("old\r\n");
    CHECK_INT("PRINT # to INPUT", error_of([&] { sub_open(name_qbs(file_name()), 3, 0, 0, 1, 0, 0); sub_file_print(1, qbs_new_txt("x"), 0, 0, 1); }), 54LL);
    sub_close(1, 1);
    CHECK_TEXT("PRINT # to APPEND", [&] { sub_open(name_qbs(file_name()), 5, 0, 0, 1, 0, 0); sub_file_print(1, qbs_new_txt("new"), 0, 0, 1); int32_t e = take_error(); sub_close(1, 1); return std::to_string(e) + " " + file_text(); }(), "0 old\015\012new\015\012");
    CHECK_TEXT("PRINT # to BINARY", [&] { sub_open(name_qbs(file_name()), 2, 0, 0, 1, 0, 0); sub_file_print(1, qbs_new_txt("B"), 0, 0, 1); int32_t e = take_error(); sub_close(1, 1); return std::to_string(e) + " " + file_text(); }(), "54 old\015\012new\015\012");
    CHECK_TEXT("PRINT # to RANDOM", [&] { sub_open(name_qbs(file_name()), 1, 0, 0, 1, 4, 1); sub_file_print(1, qbs_new_txt("R"), 0, 0, 1); int32_t e = take_error(); sub_close(1, 1); return std::to_string(e) + " " + file_text(); }(), "54 old\015\012new\015\012");
    CHECK_TEXT("PRINT # past a RANDOM record", [&] { sub_open(name_qbs(file_name()), 1, 0, 0, 1, 2, 1); sub_file_print(1, qbs_new_txt("long"), 0, 0, 1); int32_t e = take_error(); sub_close(1, 1); return std::to_string(e) + " " + file_text(); }(), "54 old\015\012new\015\012");
    CHECK_TEXT("INPUT # from OUTPUT", [&] { sub_open(name_qbs(file_name()), 4, 0, 0, 1, 0, 0); qbs *s = qbs_new(0, 0); sub_file_input_string(1, s); int32_t e = take_error(); func_file_input_float(1, K_INTEGER); int32_t e2 = take_error(); sub_file_line_input_string(1, s); int32_t e3 = take_error(); func_file_input_int64(1); int32_t e4 = take_error(); func_file_input_uint64(1); int32_t e5 = take_error(); sub_close(1, 1); return std::to_string(e) + " " + std::to_string(e2) + " " + std::to_string(e3) + " " + std::to_string(e4) + " " + std::to_string(e5); }(), "54 54 75 54 54");
    CHECK_TEXT("INPUT # from a file not open", [&] { qbs *s = qbs_new(0, 0); sub_file_input_string(9, s); int32_t e = take_error(); func_file_input_float(9, K_INTEGER); int32_t e2 = take_error(); sub_file_line_input_string(9, s); int32_t e3 = take_error(); func_file_input_int64(9); int32_t e4 = take_error(); func_file_input_uint64(9); int32_t e5 = take_error(); return std::to_string(e) + " " + std::to_string(e2) + " " + std::to_string(e3) + " " + std::to_string(e4) + " " + std::to_string(e5); }(), "52 52 52 52 52");
}

void check_open() {
    // OPEN and CLOSE: modes, access, locks, record lengths, file numbers, files not there.
    remove(file_name());
    CHECK_TEXT("OPEN INPUT of a file not there", [&] { said.clear(); sub_open(name_qbs(file_name()), 3, 0, 0, 1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), "e53 ");
    CHECK_TEXT("OPEN OUTPUT", [&] { said.clear(); sub_open(name_qbs(file_name()), 4, 0, 0, 1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN the same number again", [&] { said.clear(); sub_open(name_qbs(file_name()), 4, 0, 0, 1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), "e55 ");
    CHECK_TEXT("OPEN the same file as #2 for INPUT", [&] { said.clear(); sub_open(name_qbs(file_name()), 3, 0, 0, 2, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN CLOSE #1", [&] { said.clear(); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN CLOSE #1 again", [&] { said.clear(); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN CLOSE #2", [&] { said.clear(); sub_close(2, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN CLOSE #0", [&] { said.clear(); sub_close(0, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN CLOSE #-1", [&] { said.clear(); sub_close(-1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN number 0", [&] { said.clear(); sub_open(name_qbs(file_name()), 4, 0, 0, 0, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), "e52 ");
    CHECK_TEXT("OPEN number -1", [&] { said.clear(); sub_open(name_qbs(file_name()), 4, 0, 0, -1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), "e52 ");
    CHECK_TEXT("OPEN number 32767", [&] { said.clear(); sub_open(name_qbs(file_name()), 4, 0, 0, 32767, 0, 0); sub_close(32767, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN number 32768", [&] { said.clear(); sub_open(name_qbs(file_name()), 4, 0, 0, 32768, 0, 0); sub_close(32768, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN LEN = 0", [&] { said.clear(); sub_open(name_qbs(file_name()), 1, 0, 0, 1, 0, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e5 ");
    CHECK_TEXT("OPEN LEN = -1", [&] { said.clear(); sub_open(name_qbs(file_name()), 1, 0, 0, 1, -1, 1); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN LEN = -2", [&] { said.clear(); sub_open(name_qbs(file_name()), 1, 0, 0, 1, -2, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e5 ");
    CHECK_TEXT("OPEN RANDOM's LOF and SEEK", [&] { said.clear(); sub_open(name_qbs(file_name()), 1, 0, 0, 1, 7, 1); P(std::to_string((long long)func_lof(1)) + " " + std::to_string((long long)func_seek(1))); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 0 1");
    CHECK_TEXT("OPEN APPEND of a file not there", [&] { said.clear(); remove(file_name()); sub_open(name_qbs(file_name()), 5, 0, 0, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN ACCESS READ", [&] { said.clear(); sub_open(name_qbs(file_name()), 2, 2, 0, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN ACCESS WRITE", [&] { said.clear(); sub_open(name_qbs(file_name()), 2, 3, 0, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN ACCESS READ WRITE", [&] { said.clear(); sub_open(name_qbs(file_name()), 2, 1, 0, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    CHECK_TEXT("OPEN SHARED", [&] { said.clear(); sub_open(name_qbs(file_name()), 2, 0, 1, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e0 ");
    // Outside Windows libqb locks no file, so the second OPEN here succeeds. On Windows it fails, and the CLOSE after it
    // does nothing while its error is pending: #1 stays open, which is the error 55 of the checks up to CLOSE all.
    CHECK_TEXT("OPEN LOCK READ WRITE, then again", [&] { said.clear(); sub_open(name_qbs(file_name()), 2, 0, 2, 1, 0, 0); sub_open(name_qbs(file_name()), 2, 0, 0, 2, 0, 0); sub_close(1, 1); sub_close(2, 1); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e70 ", "e0 "));
    CHECK_TEXT("OPEN LOCK READ", [&] { said.clear(); sub_open(name_qbs(file_name()), 2, 0, 3, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e55 ", "e0 "));
    CHECK_TEXT("OPEN LOCK WRITE", [&] { said.clear(); sub_open(name_qbs(file_name()), 2, 0, 4, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e55 ", "e0 "));
    CHECK_TEXT("OPEN mode 0", [&] { said.clear(); sub_open(name_qbs(file_name()), 0, 0, 0, 1, 0, 0); P(std::to_string((long long)func_lof(1))); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e55 0", "e0 0"));
    CHECK_TEXT("OPEN a folder not there", [&] { said.clear(); sub_open(name_qbs("no_such_folder/x.txt"), 4, 0, 0, 1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e55 ", "e64 "));
    CHECK_TEXT("OPEN an empty name", [&] { said.clear(); sub_open(name_qbs(""), 4, 0, 0, 1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e55 ", "e64 "));
    CHECK_TEXT("OPEN a bad name", [&] { said.clear(); sub_open(name_qbs("a?b.txt"), 4, 0, 0, 1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e55 ", "e0 "));
    remove("a?b.txt"); // a good name outside Windows
    CHECK_TEXT("OPEN a folder", [&] { said.clear(); sub_open(name_qbs("."), 3, 0, 0, 1, 0, 0); return "e" + std::to_string(take_error()) + " " + said; }(), "e55 ");
    CHECK_TEXT("OPEN CLOSE all", [&] { said.clear(); sub_open(name_qbs(file_name()), 3, 0, 0, 3, 0, 0); sub_open(name_qbs(file_name()), 3, 0, 0, 4, 0, 0); sub_close(0, 0); P(std::to_string(func_freefile())); return "e" + std::to_string(take_error()) + " " + said; }(), WINDOWS_OR("e70 2", "e0 1"));
    CHECK_TEXT("OPEN while an error is pending", [&] { said.clear(); error(5); sub_open(name_qbs(file_name()), 4, 0, 0, 1, 0, 0); sub_close(1, 1); return "e" + std::to_string(take_error()) + " " + said; }(), "e5 ");
    // OPEN's GW-BASIC form: OPEN mode$, #n, name$ [, length].
    CHECK_TEXT("OPEN \"O\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("O"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), WINDOWS_OR("e55", "e0"));
    CHECK_TEXT("OPEN \"I\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("I"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e0");
    CHECK_TEXT("OPEN \"A\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("A"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e0");
    CHECK_TEXT("OPEN \"R\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("R"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e0");
    CHECK_TEXT("OPEN \"B\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("B"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e0");
    CHECK_TEXT("OPEN \"o\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("o"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e0");
    CHECK_TEXT("OPEN \"X\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("X"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e54");
    CHECK_TEXT("OPEN \"\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt(""), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e54");
    CHECK_TEXT("OPEN \"OUTPUT\"", [&] { said.clear(); sub_open_gwbasic(qbs_new_txt("OUTPUT"), 1, name_qbs(file_name()), 0, 0); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e0");
    CHECK_TEXT("OPEN \"R\" with a length", [&] { sub_open_gwbasic(qbs_new_txt("R"), 1, name_qbs(file_name()), 9, 1); int32_t e = take_error(); std::string r = std::to_string((long long)func_lof(1)); sub_close(1, 1); return "e" + std::to_string(e) + " " + r; }(), "e0 0");
    CHECK_TEXT("OPEN \"R\" with a length of 0", [&] { sub_open_gwbasic(qbs_new_txt("R"), 1, name_qbs(file_name()), 0, 1); int32_t e = take_error(); sub_close(1, 1); take_error(); return "e" + std::to_string(e); }(), "e5");
    remove(file_name());
}

} // namespace files_test

int32_t files_tests() {
    using namespace files_test;
    check_read_numbers();
    check_read_lists();
    check_input();
    check_print();
    check_open();
    return finish("files");
}
