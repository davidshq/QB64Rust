// QB64Rust's own file, not QB64pe's.
// Reads a C++ symbol's name for a log entry's stack trace (OpenSpec change libqb-without-streams, design D5).
// Defined in src/qb64rust-demangle.cpp.
#pragma once

#include <cstddef>

// The plain name in a symbol such as _Z8FUNC_FOOPs (FUNC_FOO), without its types, and in *len its length. Only a name
// outside a class or namespace is read, static (_ZL) or not. Null for any other symbol.
const char *qb64rust_symbol_name(const char *symbol, size_t *len);
