// Shared records (OpenSpec change ref-type, design D6 to D8). A record of a REF TYPE lives in a block of its own,
// a header and then its fields. A reference is a pointer to the header; NOTHING is the null pointer. Each record
// counts the places that refer to it and is freed when the count reaches 0. Records that refer to each other in a
// circle never reach 0, so a collector finds them, as Python's does (docs.python.org/3/library/gc.html).
//
// The code generator writes a kind for each REF TYPE (qbr_rkind_<type>): the size of its fields, whether it can be
// part of a circle, and how to visit and release what its fields hold. Only generated programs call this header
// (AGENTS.md working rule 22); it is pasted into a program that uses a shared record type.
//
// It needs int32 and int64, and QBR_REF_ERROR(n), which raises a run-time error and returns. A program gets libqb's
// error(n); the unit tests in tests/libqb/ref_rt.cpp define their own.

#include <stdlib.h>
#include <string.h>
#include <vector>

#ifndef QBR_REF_ERROR
#define QBR_REF_ERROR(n) error(n)
#endif

struct qbr_ref;

// What a kind's visit calls on each reference a record holds, with the argument it was given. A reference may be
// NULL (a field that is NOTHING); the visitor skips it.
typedef void (*qbr_ref_visitor)(qbr_ref *r, void *arg);

struct qbr_rkind {
    int32 size;    // bytes of the fields
    int32 tracked; // records of this type can be part of a circle, so the collector searches them
    void (*make)(char *fields);                                     // after the zero bytes; NULL: they are the record
    void (*drop)(char *fields);                                     // release what the fields hold; NULL: nothing
    void (*visit)(char *fields, qbr_ref_visitor f, void *arg);      // each reference held; NULL: none
};

struct qbr_ref {
    int64 count;          // the places that refer to the record
    qbr_rkind *kind;      //
    qbr_ref *prev, *next; // the list of tracked records; both NULL for a record of a type that is not tracked
    int64 gc_refs;        // used by a collection, and to mark a record that one is freeing
};

static inline char *qbr_ref_fields(qbr_ref *r) { return (char *)r + sizeof(qbr_ref); }

// What is made and not freed: every record, and the records of tracked types. A verification program reads them
// through a library header, to show that each record is freed once (design D12).
int64 qbr_live_refs = 0, qbr_tracked_refs = 0;

// The tracked records, in a ring through a head that is no record.
static qbr_ref qbr_tracked = {0, NULL, &qbr_tracked, &qbr_tracked, 0};

// Tracked records made since the last collection, and how many lived after it (design D6, "When it runs").
static int64 qbr_made_since = 0, qbr_tracked_after = 0;
static const int64 qbr_collect_min = 10000;

// The values gc_refs takes outside the counting of a collection: reachable, and being freed by a collection.
static const int64 qbr_gc_reachable = -1, qbr_gc_dying = -2;

// Records whose count reached 0, freed in a loop by qbr_ref_drain so that freeing a long chain does not recurse.
static std::vector<qbr_ref *> qbr_to_free;
static bool qbr_draining = false;

static void qbr_ref_unlink(qbr_ref *r) {
    if (!r->next)
        return;
    r->prev->next = r->next;
    r->next->prev = r->prev;
    r->prev = r->next = NULL;
    qbr_tracked_refs--;
}

static void qbr_ref_release(qbr_ref *r);

// Frees the records on qbr_to_free, and each record their release brings to 0 in turn.
static void qbr_ref_drain() {
    if (qbr_draining)
        return;
    qbr_draining = true;
    while (!qbr_to_free.empty()) {
        qbr_ref *r = qbr_to_free.back();
        qbr_to_free.pop_back();
        qbr_ref_unlink(r);
        if (r->kind->drop)
            r->kind->drop(qbr_ref_fields(r));
        free(r);
        qbr_live_refs--;
    }
    qbr_draining = false;
}

// One place more refers to `r`.
static inline void qbr_ref_retain(qbr_ref *r) {
    if (r)
        r->count++;
}

// One place fewer refers to `r`; at 0 the record is freed, unless a collection is freeing it already.
static void qbr_ref_release(qbr_ref *r) {
    if (!r || --r->count > 0)
        return;
    if (r->gc_refs == qbr_gc_dying)
        return;
    qbr_to_free.push_back(r);
    qbr_ref_drain();
}

// Stores `v` into the reference at `place`: the new record is retained before the old is released, so storing a
// record into the place that holds it is safe.
static inline void qbr_ref_set(qbr_ref **place, qbr_ref *v) {
    qbr_ref_retain(v);
    qbr_ref *old = *place;
    *place = v;
    qbr_ref_release(old);
}

// ---- The collector (design D6) ----

static void qbr_gc_decrement(qbr_ref *r, void *) {
    if (r && r->next)
        r->gc_refs--;
}

static void qbr_gc_reach(qbr_ref *r, void *arg) {
    if (r && r->next && r->gc_refs != qbr_gc_reachable) {
        r->gc_refs = qbr_gc_reachable;
        ((std::vector<qbr_ref *> *)arg)->push_back(r);
    }
}

// Frees every tracked record that nothing outside the tracked records can reach.
static void qbr_collect() {
    qbr_made_since = 0;
    // 1. Each record's count.
    for (qbr_ref *r = qbr_tracked.next; r != &qbr_tracked; r = r->next)
        r->gc_refs = r->count;
    // 2. Less the references other tracked records hold: what is left comes from outside them.
    for (qbr_ref *r = qbr_tracked.next; r != &qbr_tracked; r = r->next)
        if (r->kind->visit)
            r->kind->visit(qbr_ref_fields(r), qbr_gc_decrement, NULL);
    // 3. Everything reachable from those.
    std::vector<qbr_ref *> stack;
    for (qbr_ref *r = qbr_tracked.next; r != &qbr_tracked; r = r->next)
        if (r->gc_refs > 0) {
            r->gc_refs = qbr_gc_reachable;
            stack.push_back(r);
        }
    while (!stack.empty()) {
        qbr_ref *r = stack.back();
        stack.pop_back();
        if (r->kind->visit)
            r->kind->visit(qbr_ref_fields(r), qbr_gc_reach, &stack);
    }
    // 4. The rest is garbage. Each is marked first, so that releasing its fields does not free one of them; records
    // outside the garbage that only the garbage held are freed by counting as usual.
    std::vector<qbr_ref *> garbage;
    for (qbr_ref *r = qbr_tracked.next; r != &qbr_tracked; r = r->next)
        if (r->gc_refs != qbr_gc_reachable)
            garbage.push_back(r);
    for (qbr_ref *r : garbage)
        r->gc_refs = qbr_gc_dying;
    bool was_draining = qbr_draining;
    qbr_draining = true;
    for (qbr_ref *r : garbage)
        if (r->kind->drop)
            r->kind->drop(qbr_ref_fields(r));
    qbr_draining = was_draining;
    for (qbr_ref *r : garbage) {
        qbr_ref_unlink(r);
        free(r);
        qbr_live_refs--;
    }
    qbr_ref_drain();
    qbr_tracked_after = qbr_tracked_refs;
}

// ---- Making records, and their use ----

// A new record of `k` with zero fields and a count of 1, which the caller owns. Out of memory: error 7, and
// NOTHING.
static qbr_ref *qbr_ref_new(qbr_rkind *k) {
    if (k->tracked && ++qbr_made_since > (qbr_tracked_after > qbr_collect_min ? qbr_tracked_after : qbr_collect_min))
        qbr_collect();
    qbr_ref *r = (qbr_ref *)malloc(sizeof(qbr_ref) + k->size);
    if (!r) {
        QBR_REF_ERROR(7);
        return NULL;
    }
    memset(r, 0, sizeof(qbr_ref) + k->size);
    r->count = 1;
    r->kind = k;
    if (k->tracked) {
        r->next = &qbr_tracked;
        r->prev = qbr_tracked.prev;
        qbr_tracked.prev->next = r;
        qbr_tracked.prev = r;
        qbr_tracked_refs++;
    }
    if (k->make)
        k->make(qbr_ref_fields(r));
    qbr_live_refs++;
    return r;
}

// Error 91, and the fields of a new zero record that nothing refers to, so a read gives zeros and a store is lost
// (design D8). Such a record is never freed: an expression may still use it.
static char *qbr_ref_missing(qbr_rkind *k) {
    QBR_REF_ERROR(91);
    char *scratch = (char *)calloc(1, k->size ? k->size : 1);
    if (scratch && k->make)
        k->make(scratch);
    return scratch;
}

// The fields of `r`, or qbr_ref_missing's when it is NOTHING.
static inline char *qbr_ref_at(qbr_ref *r, qbr_rkind *k) { return r ? qbr_ref_fields(r) : qbr_ref_missing(k); }

// `r`, where a record must be: error 91 when it is NOTHING, which is then what is stored or passed.
static inline qbr_ref *qbr_ref_some(qbr_ref *r) {
    if (!r)
        QBR_REF_ERROR(91);
    return r;
}

// SWAP: each place holds the other's record, so no count changes.
static inline void qbr_ref_swap(qbr_ref **a, qbr_ref **b) {
    qbr_ref *r = *a;
    *a = *b;
    *b = r;
}

// ---- Temporaries of a statement (design D7) ----

// References a statement made (NEW, a FUNCTION's result), each holding a count of 1 until the statement ends.
static std::vector<qbr_ref *> qbr_ref_temps;

// `r`, held until qbr_ref_temps_release brings the list down to a mark below it.
static inline qbr_ref *qbr_ref_temp(qbr_ref *r) {
    if (r)
        qbr_ref_temps.push_back(r);
    return r;
}

// `r`, read from a place, with a count of its own that the list holds: the record lives until the statement ends,
// also when a procedure that runs in between changes the place.
static inline qbr_ref *qbr_ref_keep(qbr_ref *r) {
    qbr_ref_retain(r);
    return qbr_ref_temp(r);
}

static inline size_t qbr_ref_temps_mark() { return qbr_ref_temps.size(); }

static void qbr_ref_temps_release(size_t mark) {
    while (qbr_ref_temps.size() > mark) {
        qbr_ref *r = qbr_ref_temps.back();
        qbr_ref_temps.pop_back();
        qbr_ref_release(r);
    }
}

// The value of a condition, after the release of what it held.
template <typename T> static inline T qbr_ref_temps_after(size_t mark, T v) {
    qbr_ref_temps_release(mark);
    return v;
}
