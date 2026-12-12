// Whether the program has a SUB _GL, and the call of it (QB64Rust). qbx.cpp, compiled for each program, defines
// both: libqb.cpp is compiled once for every program and so cannot test DEPENDENCY_GL itself.

#pragma once

#include <cstdint>

// 1 when the program has a SUB _GL, 0 otherwise.
extern const int32_t qb64rust_has_sub_gl;

// Calls the program's SUB _GL; does nothing when it has none.
void qb64rust_call_sub_gl();
