// QB64Rust's own test of libqb/internal/c/libqb/src/qb64rust-demangle.cpp: the names of procedures in a log entry's
// stack trace (OpenSpec change libqb-without-streams, design D5).

#include <stdint.h>
#include <stdlib.h>
#include <string>

#include <cxxabi.h>

#include "test.h"
#include "libqb-common.h"
#include "qb64rust-demangle.h"

// The name read from a symbol, or "none".
static std::string name(const char *symbol) {
    size_t len = 0;
    const char *at = qb64rust_symbol_name(symbol, &len);
    return at ? std::string(at, len) : "none";
}

// A SUB, a FUNCTION, a static function and the main program.
void test_plain_names() {
    test_assert(name("_Z9SUB_OUTERPs") == "SUB_OUTER");
    test_assert(name("_Z10FUNC_INNERPsP3qbs") == "FUNC_INNER");
    test_assert(name("_ZL4initv") == "init");
    test_assert(name("_Z6QBMAINPv") == "QBMAIN");
}

// A nested name, names that are cut off or empty, and symbols that are not C++.
void test_other_symbols() {
    test_assert(name("_ZN9primesynth4conv10initializeEv") == "none");
    test_assert(name("_Z9SUB_OUT") == "none");
    test_assert(name("_Z0v") == "none");
    test_assert(name("_Z") == "none");
    test_assert(name("_ZL") == "none");
    test_assert(name("_Z99999999999999999999999SUB_X") == "none");
    test_assert(name("main") == "none");
    test_assert(name("") == "none");
}

#if defined(QB64_WINDOWS)
// The C++ library's function by name is this one: it grows a buffer that is too small, and gives the library's errors.
void test_cxa_demangle() {
    int status = 1;
    size_t size = 4;
    char *buf = (char *)malloc(size);
    buf = abi::__cxa_demangle("_Z9SUB_OUTERPs", buf, &size, &status);
    test_assert_ints(0, status);
    test_assert_ints(10, (int64_t)size);
    test_assert(std::string(buf) == "SUB_OUTER");

    char *same = abi::__cxa_demangle("_Z1fv", buf, &size, &status);
    test_assert(same == buf && std::string(buf) == "f");
    test_assert_ints(10, (int64_t)size);
    free(buf);

    test_assert(!abi::__cxa_demangle("_ZN1a1bEv", nullptr, nullptr, &status));
    test_assert_ints(-2, status);
    test_assert(!abi::__cxa_demangle(nullptr, nullptr, nullptr, &status));
    test_assert_ints(-3, status);
}
#endif

int main() {
    struct unit_test tests[] = {
        {test_plain_names, "plain-names"},
        {test_other_symbols, "other-symbols"},
#if defined(QB64_WINDOWS)
        {test_cxa_demangle, "cxa-demangle"},
#endif
    };

    return run_tests("demangle", tests, sizeof(tests) / sizeof(*tests));
}
