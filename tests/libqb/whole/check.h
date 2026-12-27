// The checks of the tests that link the whole libqb (tests/libqb/whole/, README.md there).
//
// Each test program is a BASIC program whose DECLARE LIBRARY header holds the tests. The header is compiled into the
// program's qbx.cpp, so it sees libqb's functions as generated code does. Its entry function returns the number of
// failed checks, which the program passes to SYSTEM as its exit code.

#pragma once

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>

namespace libqb_test {

inline int checks = 0;
inline int failures = 0;

// s as a C string literal, so that spaces, control characters and bytes above 127 show in a failure.
inline std::string quoted(const std::string &s) {
    std::string q = "\"";
    for (unsigned char c : s) {
        if (c == '"' || c == '\\') {
            q += '\\';
            q += (char)c;
        } else if (c < 32 || c > 126) {
            char hex[8];
            snprintf(hex, sizeof(hex), "\\x%02X", c);
            q += hex;
        } else {
            q += (char)c;
        }
    }
    return q + "\"";
}

inline void fail(const char *name, int line, const std::string &what) {
    failures++;
    printf("FAIL %s (line %d): %s\n", name, line, what.c_str());
}

inline void check_text(const char *name, int line, const std::string &got, const std::string &want) {
    checks++;
    if (got != want)
        fail(name, line, "got " + quoted(got) + ", want " + quoted(want));
}

inline void check_int(const char *name, int line, int64_t got, int64_t want) {
    checks++;
    if (got != want)
        fail(name, line, "got " + std::to_string(got) + ", want " + std::to_string(want));
}

// The text of a BASIC string.
inline std::string text(const qbs *s) {
    return std::string((const char *)s->chr, s->len);
}

// A new string that is not a temporary, holding s, as generated code makes a variable's string.
inline qbs *string_of(const std::string &s) {
    qbs *q = qbs_new(0, 0);
    qbs_set(q, qbs_new_txt_len(s.data(), (int32_t)s.size()));
    return q;
}

// The error a call left pending (0 for none), which it then clears, as an ON ERROR handler would.
inline int32_t take_error() {
    int32_t e = new_error;
    clear_error();
    return e;
}

// Prints the program's summary line and returns the number of failed checks.
inline int32_t finish(const char *program) {
    printf("%s: %d checks, %d failed\n", program, checks, failures);
    return failures;
}

} // namespace libqb_test

// The value a check wants where libqb does something else on Windows than on Linux and macOS: Windows' first.
#ifdef QB64_WINDOWS
#    define WINDOWS_OR(windows, other) (windows)
#else
#    define WINDOWS_OR(windows, other) (other)
#endif

// A check; a failure prints the name, the line, and the value got and wanted.
#define CHECK_TEXT(name, got, want) libqb_test::check_text((name), __LINE__, (got), (want))
#define CHECK_INT(name, got, want)  libqb_test::check_int((name), __LINE__, (int64_t)(got), (int64_t)(want))
