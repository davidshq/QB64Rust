// Header library of verification programs v86_b7 and v86_b8 (DECLARE LIBRARY "v86_mod/bump"): a SUB that
// changes its argument, which it receives by reference.
#pragma once
#include <stdint.h>

void bump_it(int32_t *v) { *v += 1; }
