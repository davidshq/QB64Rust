// What ref_rt.h has made and not yet freed, and a collection, for the programs of the family.
#pragma once
extern int64 qbr_live_refs;
static void qbr_collect();
static int32 live_refs() { return (int32)qbr_live_refs; }
static void collect() { qbr_collect(); }
