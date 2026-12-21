// Tests of DATE$ and TIME$ (libqb/internal/c/libqb/src/datetime.cpp) against C's own strftime. QB64Rust's own: the
// values are the time of the run.

#include "check.h"

#include <ctime>
#include <string>

namespace datetime_test {
using namespace libqb_test;

// The time now in the given form of strftime.
inline std::string now(const char *form) {
    time_t t = time(NULL);
    char b[32];
    strftime(b, sizeof b, form, localtime(&t));
    return b;
}

// Compares what the function gives with strftime's text, up to five times while the second changes between the two.
inline void compare(const char *name, qbs *(*function)(), const char *form) {
    std::string want, got;
    for (int tries = 0; tries < 5; tries++) {
        want = now(form);
        got = text(function());
        if (now(form) == want)
            break;
    }
    CHECK_TEXT(name, got, want);
}

} // namespace datetime_test

int32_t datetime_tests() {
    datetime_test::compare("DATE$", func_date, "%m-%d-%Y");
    datetime_test::compare("TIME$", func_time, "%H:%M:%S");
    datetime_test::compare("DATE$ again", func_date, "%m-%d-%Y");
    return libqb_test::finish("datetime");
}
