// Tests of file GET and PUT (libqb/internal/c/libqb/src/file-get-put.cpp): sub_get, sub_get2, sub_put and sub_put2,
// called as generated code calls them, on RANDOM and BINARY files in the working folder, files opened for INPUT, for
// reading only and for writing only, files not open and special handles not there. Every value was recorded from
// qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, by the same calls in a header built with it.

#include "check.h"

#include "qblist.h"

#include <cstdio>
#include <cstring>
#include <string>

// The special handles: QB64Rust's libqb declares them in connections.h, QB64pe's in libqb.cpp, with the same layout.
#if __has_include("connections.h")
#include "connections.h"
#else
enum class special_handle_type {
    Invalid,
    Stream,
    Host,
    Http,
};
struct special_handle_struct {
    special_handle_type type;
    intptr_t index;
};
extern list *special_handles;
#endif

namespace file_get_put_help {

// Adds a special handle of the given type, as _OPENHOST or _OPENCLIENT would; returns the program's handle for it.
inline int32_t add_handle(special_handle_type type) {
    int32_t x = list_add(special_handles);
    special_handle_struct *sh = (special_handle_struct *)list_get(special_handles, x);
    sh->type = type;
    sh->index = 0;
    return -1 - x;
}

// The index of the special handle h (an Http handle keeps its end-of-file flag there).
inline int64_t handle_index(int32_t h) {
    return ((special_handle_struct *)list_get(special_handles, -1 - h))->index;
}

// Removes the special handle h.
inline void remove_handle(int32_t h) {
    list_remove(special_handles, -1 - h);
}

// The file the test writes, in the working folder; removed at the end.
inline const char *file_name() {
    return "libqb_file_get_put_test.dat";
}

// OPEN file_name() as generated code opens it: mode 1 RANDOM, 2 BINARY, 3 INPUT; access 0 (none),
// 1 READ WRITE, 2 READ, 3 WRITE; a record length of 0 for none. Returns the error it raised.
inline int32_t open_file(int32_t number, int32_t mode, int32_t access, int32_t record_length) {
    sub_open(qbs_new_txt_len(file_name(), (int32_t)strlen(file_name())), mode, access, 0, number, record_length,
             record_length ? 1 : 0);
    return libqb_test::take_error();
}

// CLOSE #number.
inline void close_file(int32_t number) {
    sub_close(number, 1);
    libqb_test::take_error();
}

// The bytes of the file, read with C's stdio once it is closed, as their count * 1000000007 plus a weighted sum.
inline int64_t file_bytes() {
    FILE *f = fopen(file_name(), "rb");
    if (!f)
        return -1;
    int64_t n = 0, s = 0;
    int c;
    while ((c = fgetc(f)) != EOF) {
        n++;
        s += (int64_t)c * (n % 9973);
    }
    fclose(f);
    return n * 1000000007LL + s;
}

// Writes bytes to the file with C's stdio, replacing it.
inline void write_file(const std::string &bytes) {
    FILE *f = fopen(file_name(), "wb");
    fwrite(bytes.data(), 1, bytes.size(), f);
    fclose(f);
}

// A byte element of n bytes at p, as generated code passes a variable to GET and PUT.
inline byte_element_struct *element(void *p, int32_t n) {
    static byte_element_struct e[4];
    static int k = 0;
    k = (k + 1) % 4;
    return (byte_element_struct *)byte_element((uint64)p, n, &e[k]);
}

// The text of a BASIC string.
inline std::string text_of(const qbs *s) {
    return std::string((const char *)s->chr, s->len);
}

} // namespace file_get_put_help
using namespace file_get_put_help;

namespace file_get_put_test {

using namespace libqb_test;

void check_random() {
    // A RANDOM file of records of 10 bytes: numbers, a fixed string and variable strings.
    remove(file_name()); int16_t i16 = 0x1234; int32_t i32 = -123456789; char fixed[5] = {'A', 'B', 'C', 'D', 'E'};
    CHECK_INT("open RANDOM", open_file(1, 1, 0, 10), 0LL);
    sub_put(1, 3, element(&i16, 2), 1);
    CHECK_INT("PUT record 3", take_error(), 0LL);
    sub_put(1, NULL, element(&i32, 4), 0);
    CHECK_INT("PUT the next record", take_error(), 0LL);
    CHECK_INT("the position after it", (int64_t)func_seek(1), 5LL);
    sub_put(1, 1, element(fixed, 5), 1);
    CHECK_INT("PUT a fixed string to record 1", take_error(), 0LL);
    qbs *v = string_of("hello"); sub_put2(1, 2, element(v->chr, v->len), 1);
    CHECK_INT("PUT a variable string to record 2", take_error(), 0LL);
    qbs *v8 = string_of("12345678"); sub_put2(1, NULL, element(v8->chr, v8->len), 0);
    CHECK_INT("PUT a string of 8 bytes to the next record", take_error(), 0LL);
    qbs *v9 = string_of("123456789"); sub_put2(1, 6, element(v9->chr, v9->len), 1);
    CHECK_INT("PUT a string of 9 bytes: too long", take_error(), 59LL);
    char eleven[11] = "0123456789"; sub_put(1, 7, element(eleven, 11), 1);
    CHECK_INT("PUT 11 bytes into a record of 10", take_error(), 59LL);
    sub_put(1, 0, element(&i16, 2), 1);
    CHECK_INT("PUT record 0", take_error(), 63LL);
    sub_put(1, -5, element(&i16, 2), 1);
    CHECK_INT("PUT record -5", take_error(), 63LL);
    close_file(1);
    CHECK_INT("the file", file_bytes(), 34000043378LL);
    CHECK_INT("open RANDOM again", open_file(1, 1, 0, 10), 0LL);
    i16 = 0; i32 = 0; memset(fixed, 0, 5); sub_get(1, 3, element(&i16, 2), 1);
    CHECK_INT("GET record 3: error", take_error(), 0LL);
    CHECK_INT("GET record 3", i16, 8LL);
    sub_get(1, NULL, element(&i32, 4), 0);
    CHECK_INT("GET the next record", i32, -123456789LL);
    sub_get(1, 1, element(fixed, 5), 1);
    CHECK_TEXT("GET a fixed string from record 1", std::string(fixed, 5), "ABCDE");
    qbs *g = qbs_new(0, 0); sub_get2(1, 2, g, 1);
    CHECK_INT("GET a variable string: error", take_error(), 0LL);
    CHECK_TEXT("GET a variable string", text_of(g), "hello");
    sub_get2(1, NULL, g, 0);
    CHECK_TEXT("GET the next variable string", text_of(g), "12345678");
    CHECK_INT("the position after it", (int64_t)func_seek(1), 4LL);
    i16 = 7; sub_get(1, 9, element(&i16, 2), 1);
    CHECK_INT("GET a record past the end: error", take_error(), 0LL);
    CHECK_INT("GET a record past the end", i16, 0LL);
    CHECK_INT("the position after it", (int64_t)func_seek(1), 9LL);
    sub_get2(1, 12, g, 1);
    CHECK_INT("GET a variable string past the end: error", take_error(), 0LL);
    CHECK_INT("GET a variable string past the end: length", g->len, 0LL);
    sub_get(1, 0, element(&i16, 2), 1);
    CHECK_INT("GET record 0", take_error(), 63LL);
    sub_get2(1, 0, g, 1);
    CHECK_INT("GET a variable string from record 0", take_error(), 63LL);
    sub_get(1, 1, element(eleven, 11), 1);
    CHECK_INT("GET 11 bytes from a record of 10", take_error(), 59LL);
    // A record whose length word says more than the record holds.
    close_file(1); write_file(std::string("\011\000abcdefgh", 10) + std::string("\013\000abcdefghij", 12));
    CHECK_INT("open a file of length words", open_file(1, 1, 0, 10), 0LL);
    sub_get2(1, 1, g, 1);
    CHECK_INT("a length of 9 in a record of 10: error", take_error(), 0LL);
    // It reads 9 bytes, one past the record's buffer (sub_get2 compares with x2, never set, a known bug): the last byte is whatever follows the buffer, so only the length and the first 8 are checked.
    CHECK_INT("a length of 9 in a record of 10: length", g->len, 9LL);
    CHECK_TEXT("a length of 9 in a record of 10", text_of(g).substr(0, 8), "abcdefgh");
    sub_get2(1, 2, g, 1);
    CHECK_INT("a length of 11: error", take_error(), 59LL);
    CHECK_INT("the position after it", (int64_t)func_seek(1), 2LL);
    sub_get2(1, NULL, g, 0);
    CHECK_INT("a length of 11 at the position: error", take_error(), 59LL);
    CHECK_INT("the position is put back", (int64_t)func_seek(1), 2LL);
    close_file(1);
    // A last record shorter than the record length.
    write_file(std::string("\003\000abcdefgh", 10) + std::string("\002\000xyz", 5));
    CHECK_INT("open a file with a short last record", open_file(1, 1, 0, 10), 0LL);
    sub_get2(1, 1, g, 1);
    CHECK_TEXT("the first record", text_of(g), "abc");
    sub_get2(1, NULL, g, 0);
    CHECK_INT("the short record: error", take_error(), 0LL);
    CHECK_TEXT("the short record", text_of(g), "xy");
    CHECK_INT("the position after it", (int64_t)func_seek(1), 3LL);
    sub_get2(1, NULL, g, 0);
    CHECK_INT("past the end: length", g->len, 0LL);
    CHECK_INT("the position after it", (int64_t)func_seek(1), 3LL);
    close_file(1);
    // A record of 1 byte cannot hold a variable string.
    CHECK_INT("open RANDOM with records of 1", open_file(1, 1, 0, 1), 0LL);
    sub_get2(1, 1, g, 1);
    CHECK_INT("GET a variable string", take_error(), 59LL);
    sub_put2(1, 1, element(v->chr, 1), 1);
    CHECK_INT("PUT a variable string", take_error(), 59LL);
    close_file(1);
    // A long string: its length takes 8 bytes.
    remove(file_name()); std::string big(33000, 'x'); for (size_t k = 0; k < big.size(); k++) big[k] = (char)('a' + k % 26);
    CHECK_INT("open RANDOM with records of 40000", open_file(1, 1, 0, 40000), 0LL);
    qbs *vb = string_of(big); sub_put2(1, 1, element(vb->chr, vb->len), 1);
    CHECK_INT("PUT 33000 bytes", take_error(), 0LL);
    sub_get2(1, 1, g, 1);
    CHECK_INT("GET them: error", take_error(), 0LL);
    CHECK_INT("GET them: length", g->len, 33000LL);
    CHECK_INT("GET them: the same", text_of(g) == big, 1LL);
    close_file(1);
    CHECK_INT("the file of the long string", file_bytes(), 33024857354513LL);
    // The 8-byte length in a record of 4 bytes.
    write_file(std::string("\x05\x80\x00\x00", 4));
    CHECK_INT("open RANDOM with records of 4", open_file(1, 1, 0, 4), 0LL);
    sub_get2(1, NULL, g, 0);
    CHECK_INT("a long length in a short record", take_error(), 59LL);
    CHECK_INT("the position is put back", (int64_t)func_seek(1), 1LL);
    sub_get2(1, 1, g, 1);
    CHECK_INT("and with a record number", take_error(), 59LL);
    close_file(1);
}

void check_binary() {
    remove(file_name()); char eight[8] = {'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'}; int16_t i16 = 0x4142; int64_t i64 = 0;
    CHECK_INT("open BINARY", open_file(2, 2, 0, 0), 0LL);
    sub_put(2, 1, element(eight, 8), 1);
    CHECK_INT("PUT 8 bytes at 1", take_error(), 0LL);
    sub_put(2, NULL, element(&i16, 2), 0);
    CHECK_INT("PUT 2 bytes after them", take_error(), 0LL);
    sub_put(2, 20, element(&i16, 2), 1);
    CHECK_INT("PUT at 20, past the end", take_error(), 0LL);
    qbs *v = string_of("xyz"); sub_put2(2, 4, element(v->chr, v->len), 1);
    CHECK_INT("PUT a variable string at 4: no length word", take_error(), 0LL);
    sub_put(2, 0, element(&i16, 2), 1);
    CHECK_INT("PUT at 0", take_error(), 63LL);
    sub_get(2, 3, element(&i64, 8), 1);
    CHECK_INT("GET 8 bytes at 3: error", take_error(), 0LL);
    CHECK_INT("GET 8 bytes at 3", i64, 4702400432762878019LL);
    CHECK_INT("the position after it", (int64_t)func_seek(2), 11LL);
    i64 = -1; sub_get(2, 18, element(&i64, 8), 1);
    CHECK_INT("GET past the end: error", take_error(), 0LL);
    CHECK_INT("GET past the end", i64, 1094844416LL);
    qbs *g = string_of("...."); sub_get2(2, 2, g, 1);
    CHECK_INT("GET a variable string reads its length: error", take_error(), 0LL);
    CHECK_TEXT("GET a variable string reads its length", text_of(g), "BCxy");
    sub_get2(2, NULL, g, 0);
    CHECK_TEXT("and the next", text_of(g), "zGHB");
    sub_get(2, 0, element(&i64, 8), 1);
    CHECK_INT("GET at 0", take_error(), 63LL);
    close_file(2);
    CHECK_INT("the file", file_bytes(), 21000007364LL);
}

void check_modes() {
    remove(file_name()); write_file("some text\r\n"); int32_t word = 0; qbs *g = qbs_new(0, 0);
    CHECK_INT("open INPUT", open_file(3, 3, 0, 0), 0LL);
    sub_get(3, 1, element(&word, 4), 1);
    CHECK_INT("GET from INPUT", take_error(), 54LL);
    sub_get2(3, 1, g, 1);
    CHECK_INT("GET a string from INPUT", take_error(), 54LL);
    sub_put(3, 1, element(&word, 4), 1);
    CHECK_INT("PUT to INPUT", take_error(), 54LL);
    sub_put2(3, 1, element(&word, 4), 1);
    CHECK_INT("PUT a string to INPUT", take_error(), 54LL);
    close_file(3);
    CHECK_INT("the file before", file_bytes(), 11000004952LL);
    CHECK_INT("open RANDOM ACCESS READ", open_file(4, 1, 2, 10), 0LL);
    CHECK_INT("its length", (int64_t)func_lof(4), 11LL);
    sub_put(4, 1, element(&word, 4), 1);
    CHECK_INT("PUT to a file opened for reading", take_error(), 75LL);
    sub_put2(4, 1, element(&word, 4), 1);
    CHECK_INT("PUT a string to a file opened for reading", take_error(), 75LL);
    sub_get(4, 1, element(&word, 4), 1);
    CHECK_INT("GET from it", take_error(), 0LL);
    CHECK_INT("what it read", word, 1701670771LL);
    close_file(4);
    CHECK_INT("open BINARY ACCESS WRITE", open_file(5, 2, 3, 0), 0LL);
    sub_get(5, 1, element(&word, 4), 1);
    CHECK_INT("GET from a file opened for writing", take_error(), 75LL);
    sub_get2(5, 1, g, 1);
    CHECK_INT("GET a string from a file opened for writing", take_error(), 75LL);
    close_file(5);
    // Files that are not open, and special handles that are not there.
    sub_get(9, 1, element(&word, 4), 1);
    CHECK_INT("GET #9, not open", take_error(), 52LL);
    sub_put(9, 1, element(&word, 4), 1);
    CHECK_INT("PUT #9, not open", take_error(), 52LL);
    sub_get2(9, 1, g, 1);
    CHECK_INT("GET a string from #9", take_error(), 52LL);
    sub_put2(9, 1, element(&word, 4), 1);
    CHECK_INT("PUT a string to #9", take_error(), 52LL);
    sub_get(0, 1, element(&word, 4), 1);
    CHECK_INT("GET #0, not open", take_error(), 52LL);
    sub_put(0, 1, element(&word, 4), 1);
    CHECK_INT("PUT #0, not open", take_error(), 52LL);
    sub_get2(0, 1, g, 1);
    CHECK_INT("GET a string from #0", take_error(), 52LL);
    sub_put2(0, 1, element(&word, 4), 1);
    CHECK_INT("PUT a string to #0", take_error(), 52LL);
    sub_get(300, 1, element(&word, 4), 1);
    CHECK_INT("GET #300, not open", take_error(), 52LL);
    sub_put(300, 1, element(&word, 4), 1);
    CHECK_INT("PUT #300, not open", take_error(), 52LL);
    sub_get2(300, 1, g, 1);
    CHECK_INT("GET a string from #300", take_error(), 52LL);
    sub_put2(300, 1, element(&word, 4), 1);
    CHECK_INT("PUT a string to #300", take_error(), 52LL);
    sub_get(-5, 1, element(&word, 4), 1);
    CHECK_INT("GET from a special handle not there", take_error(), 52LL);
    sub_put(-5, 1, element(&word, 4), 1);
    CHECK_INT("PUT to a special handle not there", take_error(), 52LL);
    sub_get2(-5, 1, g, 1);
    CHECK_INT("GET a string from a special handle not there", take_error(), 52LL);
    qbs *fixed = qbs_new_fixed((uint8 *)"abcd", 4, 0); sub_get2(-5, 1, fixed, 1);
    CHECK_INT("GET a fixed string from a special handle not there", take_error(), 52LL);
    sub_put2(-5, 1, element(&word, 4), 1);
    CHECK_INT("PUT a string to a special handle not there", take_error(), 52LL);
    // A host handle (from _OPENHOST) cannot be read or written.
    int32_t host = add_handle(special_handle_type::Host);
    sub_get(host, 1, element(&word, 4), 1);
    CHECK_INT("GET from a host", take_error(), 52LL);
    sub_get2(host, 1, g, 1);
    CHECK_INT("GET a string from a host", take_error(), 52LL);
    sub_put(host, 1, element(&word, 4), 1);
    CHECK_INT("PUT to a host", take_error(), 52LL);
    sub_put2(host, 1, element(&word, 4), 1);
    CHECK_INT("PUT a string to a host", take_error(), 52LL);
    remove_handle(host);
    // An HTTP handle, with the HTTP library left out: nothing to read.
    int32_t http = add_handle(special_handle_type::Http); word = 77;
    sub_get(http, 1, element(&word, 4), 1);
    CHECK_INT("GET from HTTP: error", take_error(), 0LL);
    CHECK_INT("GET from HTTP: the value", word, 77LL);
    CHECK_INT("GET from HTTP: the end-of-file flag", handle_index(http), 1LL);
    g = string_of("left"); sub_get2(http, 1, g, 1);
    CHECK_INT("GET a string from HTTP: error", take_error(), 0LL);
    CHECK_INT("GET a string from HTTP: length", g->len, 0LL);
    CHECK_INT("GET a string from HTTP: the end-of-file flag", handle_index(http), 0LL);
    sub_put(http, 1, element(&word, 4), 1);
    CHECK_INT("PUT to HTTP", take_error(), 52LL);
    remove_handle(http);
    // A call made while an error is pending does nothing.
    remove(file_name()); open_file(2, 2, 0, 0); word = 0x01020304; error(5);
    sub_put(2, 1, element(&word, 4), 1); sub_put2(2, 1, element(&word, 4), 1);
    sub_get(2, 1, element(&word, 4), 1); sub_get2(2, 1, g, 1);
    CHECK_INT("pending: error", take_error(), 5LL);
    close_file(2);
    CHECK_INT("pending: nothing written", file_bytes(), 0LL);
    remove(file_name());
}

} // namespace file_get_put_test

int32_t file_get_put_tests() {
    using namespace file_get_put_test;
    check_random();
    check_binary();
    check_modes();
    return finish("file_get_put");
}
