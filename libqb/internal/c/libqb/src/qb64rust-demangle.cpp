// QB64Rust's own file, not QB64pe's.
// A small reader of C++ symbol names. On Windows and the web it takes the place of the C++ library's demangler, which
// is 128 KB of every program (OpenSpec change libqb-without-streams, design D5).

#include "libqb-common.h"

#include "qb64rust-demangle.h"

#include <cstdlib>
#include <cstring>

const char *qb64rust_symbol_name(const char *symbol, size_t *len) {
    if (strncmp(symbol, "_Z", 2) != 0)
        return nullptr;

    const char *at = symbol + 2;
    if (*at == 'L') // a static function
        at++;

    size_t size = 0;
    for (; *at >= '0' && *at <= '9'; at++) {
        size = size * 10 + (*at - '0');
        if (size > 65535) // no name is this long, and the sum must not wrap
            return nullptr;
    }

    if (!size || strnlen(at, size) < size)
        return nullptr;

    *len = size;
    return at;
}

#if defined(QB64_WINDOWS) || defined(__EMSCRIPTEN__)

// The C++ library's own function, defined here so that the linker takes this one, also for the library's message on
// an uncaught exception. The contract is the library's: buf is null or from malloc, and may be reallocated. Linux and
// macOS load the library from the system, so theirs costs a program nothing.
extern "C" char *__cxa_demangle(const char *symbol, char *buf, size_t *buf_size, int *status) {
    int unused;
    if (!status)
        status = &unused;

    if (!symbol || (buf && !buf_size)) {
        *status = -3; // an invalid argument
        return nullptr;
    }

    size_t len;
    const char *name = qb64rust_symbol_name(symbol, &len);
    if (!name) {
        *status = -2; // not a name it can read
        return nullptr;
    }

    if (!buf || *buf_size < len + 1) {
        char *grown = (char *)realloc(buf, len + 1);
        if (!grown) {
            *status = -1; // out of memory
            return nullptr;
        }
        buf = grown;
        if (buf_size)
            *buf_size = len + 1;
    }

    memcpy(buf, name, len);
    buf[len] = 0;
    *status = 0;
    return buf;
}

#endif
