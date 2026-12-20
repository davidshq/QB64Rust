// Tests of fix_error (libqb/internal/c/libqb/src/error_handle.cpp) for an error the program does not handle, with
// QB64PE_NOPROMPT=continue, so that it reports on standard error and goes on instead of asking in a message box. The
// call the test makes is the one generated code makes after a statement that failed.

#include "check.h"

#include <cstdlib>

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

} // namespace error_handle_test

int32_t error_handle_tests() {
    error_handle_test::unhandled();
    return libqb_test::finish("error_handle");
}
