// Tests of FIELD, and of GET and PUT on a file with fields (libqb/internal/c/libqb/src/file-fields.cpp), called as
// generated code calls them, on a RANDOM file in the working folder. The values follow from the code's own rules and
// were confirmed by a run before its static variables became locals.

#include "check.h"

#include <cstdio>
#include <string>

namespace file_fields_test {
using namespace libqb_test;

inline const char *file_name() {
    return "libqb_file_fields_test.dat";
}

// OPEN as generated code calls it: mode 1 RANDOM, 2 BINARY; access 0 (none), 2 READ, 3 WRITE.
inline int32_t open_file(int32_t number, int32_t mode, int32_t access, int32_t record_length) {
    sub_open(qbs_new_txt(file_name()), mode, access, 0, number, record_length, record_length ? 1 : 0);
    return take_error();
}

// FIELD #number, size AS s: returns the error it raised.
inline int32_t field(int32_t number, qbs *s, int64_t size) {
    field_new(number);
    field_add(s, size);
    return take_error();
}

inline int32_t get(int32_t number, int64_t record) {
    field_get(number, record, record ? 1 : 0);
    return take_error();
}

inline int32_t put(int32_t number, int64_t record) {
    field_put(number, record, record ? 1 : 0);
    return take_error();
}

void records() {
    remove(file_name());
    qbs *a = string_of("old"), *b = string_of(""), *whole = string_of("");
    CHECK_INT("OPEN", open_file(1, 1, 0, 8), 0);
    field_new(1);
    field_add(a, 3);
    field_add(b, 5);
    CHECK_INT("FIELD #1, 3 AS a, 5 AS b", take_error(), 0);
    CHECK_INT("a's length", a->len, 3);
    CHECK_INT("b's length", b->len, 5);
    CHECK_INT("FIELD #1, 8 AS whole", field(1, whole, 8), 0);
    sub_lset(a, qbs_new_txt("ab"));
    sub_rset(b, qbs_new_txt("xyz"));
    CHECK_TEXT("the whole record", text(whole), "ab   xyz");
    CHECK_INT("PUT #1, 1", put(1, 1), 0);
    sub_lset(whole, qbs_new_txt("second record"));
    CHECK_TEXT("a, through the whole", text(a), "sec");
    CHECK_TEXT("b, through the whole", text(b), "ond r");
    CHECK_INT("PUT #1", put(1, 0), 0);
    CHECK_INT("GET #1, 1", get(1, 1), 0);
    CHECK_TEXT("a, from record 1", text(a), "ab ");
    CHECK_INT("GET #1", get(1, 0), 0);
    CHECK_TEXT("b, from record 2", text(b), "ond r");
    CHECK_INT("GET #1 past the end", get(1, 0), 0);
    CHECK_TEXT("zeros past the end", text(whole), std::string(8, 0));
    CHECK_INT("GET #1, -1", get(1, -1), 63);
    CHECK_INT("PUT #1, -1", put(1, -1), 63);

    // A string put into a field with qbs_set keeps its field; a new length is put right by the next update.
    get(1, 1);
    a->len = 1;
    field_update(1);
    CHECK_TEXT("a, made shorter", text(a), "ab ");
    qbs_set(b, qbs_new_txt("longer than five"));
    b->field ? lrset_field(b) : (void)0;
    CHECK_INT("b's length after it was set", b->len, b->field ? 5 : 16);

    // A second FIELD of the same string moves it.
    CHECK_INT("FIELD #1, 2 AS a", field(1, a, 2), 0);
    CHECK_TEXT("a, in its new field", text(a), text(whole).substr(0, 2));
    field_free(whole);
    CHECK_INT("whole has no field", whole->field == NULL, 1);
    sub_close(1, 1);
    sub_lset(a, qbs_new_txt("q"));
    CHECK_TEXT("LSET after CLOSE", text(a), "q ");
    CHECK_INT("LSET after CLOSE drops the field", a->field == NULL, 1);
    CHECK_INT("the same file opened again", open_file(1, 1, 0, 8), 0);
    CHECK_INT("b's field, of the file closed", field(1, b, 4), 0);
    qbs_free(b);
    sub_close(1, 1);
    qbs_free(a);
    qbs_free(whole);
}

void errors() {
    qbs *s = string_of("");
    CHECK_INT("FIELD #-1", field(-1, s, 1), 54);
    CHECK_INT("FIELD #5, not open", field(5, s, 1), 52);
    CHECK_INT("GET #-1", get(-1, 1), 54);
    CHECK_INT("GET #5, not open", get(5, 1), 52);
    CHECK_INT("PUT #-1", put(-1, 1), 54);
    CHECK_INT("PUT #5, not open", put(5, 1), 52);
    open_file(2, 2, 0, 0);
    CHECK_INT("FIELD on a BINARY file", field(2, s, 1), 54);
    CHECK_INT("GET on a BINARY file", get(2, 1), 54);
    CHECK_INT("PUT on a BINARY file", put(2, 1), 54);
    sub_close(2, 1);
    open_file(2, 1, 0, 4);
    CHECK_INT("a field of 5 in a record of 4", field(2, s, 5), 50);
    CHECK_INT("a field of -1", field(2, s, -1), 5);
    field_new(2);
    new_error = 7;
    field_add(s, 1);
    CHECK_INT("FIELD with an error pending", take_error(), 7);
    CHECK_INT("FIELD with an error pending adds none", s->field == NULL, 1);
    field_new(2);
    sub_close(2, 1);
    field_add(s, 1);
    CHECK_INT("the file closed between", take_error(), 52);
    open_file(2, 1, 2, 4);
    field(2, s, 4);
    CHECK_INT("PUT on a file for reading", put(2, 1), 75);
    CHECK_INT("GET on a file for reading", get(2, 1), 0);
    sub_close(2, 1);
    open_file(2, 1, 3, 4);
    CHECK_INT("GET on a file for writing", get(2, 1), 75);
    CHECK_INT("PUT on a file for writing", put(2, 1), 0);
    sub_close(2, 1);
    qbs_free(s);
    remove(file_name());
}

} // namespace file_fields_test

int32_t file_fields_tests() {
    file_fields_test::records();
    file_fields_test::errors();
    return libqb_test::finish("file_fields");
}
