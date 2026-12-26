// Tests of fix_error (libqb/internal/c/libqb/src/error_handle.cpp) for an error the program does not handle, with
// QB64PE_NOPROMPT=continue, so that it reports on standard error and goes on instead of asking in a message box. The
// call the test makes is the one generated code makes after a statement that failed. Also ERROR with a message
// (src/qb64rust-error-message.cpp): how long it may be, and how long it holds.

#include "check.h"
#include "qb64rust-error-message.h"
#include "qb64rust-utf8.h"

#include <cstdlib>
#include <cstring>

namespace error_handle_test {
using namespace libqb_test;

void unhandled() {
    putenv((char *)"QB64PE_NOPROMPT=continue");
    CHECK_INT("no ON ERROR", error_goto_line, 0);
    error(5);
    CHECK_INT("ERROR 5 is pending", is_error_pending(), 1);
    fix_error();
    CHECK_INT("after the report it is not", is_error_pending(), 0);
    CHECK_INT("the program goes on", close_program, 0);
    error(53);
    fix_error();
    CHECK_INT("after a second one", is_error_pending(), 0);
}

// Raises error 100 with the len bytes at text as its message and gives the length kept, -1 when it has none. The
// error is no longer pending afterward.
int32_t kept(const char *text, int32_t len) {
    qbs *message = qbs_new(len, 0);
    memcpy(message->chr, text, len);
    qb64rust_error(100, message);
    qbs_free(message);
    new_error = 0;
    int32_t length = -1;
    const char *stored = qb64rust_error_message(100, &length);
    if (stored && (memcmp(stored, text, length) != 0 || stored[length] != 0))
        return -2;
    return length;
}

void message() {
    static char text[2000];
    memset(text, 'x', sizeof(text));
    int32_t before = qb64rust_strings_utf8;
    qb64rust_strings_utf8 = 0;
    CHECK_INT("an empty message", kept(text, 0), 0);
    CHECK_INT("1,024 bytes are kept", kept(text, 1024), 1024);
    CHECK_INT("a longer one is cut", kept(text, 2000), 1024);

    // Bytes 1023 to 1025 are one character.
    memcpy(text + 1022, "\xE2\x82\xAC", 3);
    CHECK_INT("inside a character, in bytes", kept(text, 2000), 1024);
    qb64rust_strings_utf8 = 1;
    CHECK_INT("inside a character, in UTF-8", kept(text, 2000), 1022);
    CHECK_INT("no longer than the limit, in UTF-8", kept(text, 1022), 1022);
    // Bytes 1022 to 1024 are one character: it fits.
    memcpy(text + 1021, "\xE2\x82\xAC", 3);
    CHECK_INT("after a whole character, in UTF-8", kept(text, 2000), 1024);
    qb64rust_strings_utf8 = before;

    int32_t length;
    CHECK_INT("another number has no message", qb64rust_error_message(53, &length) == NULL, 1);
    error(100);
    new_error = 0;
    CHECK_INT("the next error clears it", qb64rust_error_message(100, &length) == NULL, 1);
    error(5);
    CHECK_INT("a pending error stays, without the message", kept("late", 4), -1);
}

} // namespace error_handle_test

int32_t error_handle_tests() {
    error_handle_test::unhandled();
    error_handle_test::message();
    return libqb_test::finish("error_handle");
}
