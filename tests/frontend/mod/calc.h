// Header of the module files calc_hidden.bas and calc_types.bas of the frontend tests (DECLARE LIBRARY "calc").
#pragma once
#include <stdint.h>

int32_t add(int32_t a, int32_t b) { return a + b; }
struct point { int32_t x, y; };
int32_t sum_point(point *p) { return p->x + p->y; }
