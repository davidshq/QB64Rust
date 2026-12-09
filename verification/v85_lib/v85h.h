// Header library of the verification program v85_e7_memory (DECLARE LIBRARY "v85_lib/v85h"): the counters of
// the collections helper, collections_rt.h of crates\codegen-cpp (task 4.5 of OpenSpec change lists-and-maps).
// The helper defines them in the same C++ file, before or after this header.
#pragma once
#include <stdint.h>

extern int64_t qbr_live_items, qbr_live_colls;

// The items the helper has made and not freed, and the lists and maps.
int64_t v85_items(void) { return qbr_live_items; }
int64_t v85_colls(void) { return qbr_live_colls; }
