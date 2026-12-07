// Header library of the module files calc.bas, calc_hidden.bas and sums.bas (DECLARE LIBRARY "calc"), for the
// verification programs v84_e*. Included into the program's C++, once for each block that names it, so it
// needs the guard.
#pragma once
#include <stdint.h>

int32_t add(int32_t a, int32_t b) { return a + b; }
