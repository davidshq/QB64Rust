// QB64Rust's own tests of crates/codegen-cpp/src/ref_rt.h: counted references and the collector for circles
// (OpenSpec change ref-type, design D1 and D6). The records are made by hand, as the code generator's kinds will
// make them: each test type below has the make, drop and visit functions a REF TYPE's kind gets.
//
// The header is pasted into generated programs, which have libqb. Here the few names it and collections_rt.h take
// from libqb are defined at the top.

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "test.h"

typedef int8_t int8;
typedef uint8_t uint8;
typedef int16_t int16;
typedef int32_t int32;
typedef int64_t int64;

// The errors raised, newest last; the tests read them in place of libqb's error handling.
static int32 last_error = 0, error_count = 0;
static void error(int32 n) {
    last_error = n;
    error_count++;
}
static int32 is_error_pending() { return 0; }

// collections_rt.h names libqb's strings in its string kind, which these tests do not use.
struct qbs {
    uint8 *chr;
    int32 len;
};
static qbs *qbs_new(int32 len, uint8) {
    qbs *s = (qbs *)calloc(1, sizeof(qbs));
    s->chr = (uint8 *)calloc(1, len ? len : 1);
    s->len = len;
    return s;
}
static qbs *qbs_set(qbs *to, qbs *) { return to; }

#define QBR_REF_ERROR(n) error(n)
#include "../../crates/codegen-cpp/src/collections_rt.h"
#include "../../crates/codegen-cpp/src/ref_rt.h"

// ---- Test types ----

// A field that holds a reference: releases it when the record goes, and is visited by the collector.
static void drop_ref(qbr_ref *r) { qbr_ref_release(r); }

// REF TYPE Plain: a LONG and nothing else. It cannot be in a circle, so it is not tracked.
struct Plain {
    int32 n;
};
static qbr_rkind plain_kind = {sizeof(Plain), 0, NULL, NULL, NULL};

// REF TYPE City: army AS Army OR NOTHING, value AS LONG.   REF TYPE Army: location AS City.
struct City {
    qbr_ref *army;
    int32 value;
};
struct Army {
    qbr_ref *location;
};
static void city_drop(char *f) { drop_ref(((City *)f)->army); }
static void city_visit(char *f, qbr_ref_visitor v, void *a) { v(((City *)f)->army, a); }
static void army_drop(char *f) { drop_ref(((Army *)f)->location); }
static void army_visit(char *f, qbr_ref_visitor v, void *a) { v(((Army *)f)->location, a); }
static qbr_rkind city_kind = {sizeof(City), 1, NULL, city_drop, city_visit};
static qbr_rkind army_kind = {sizeof(Army), 1, NULL, army_drop, army_visit};

// The item kind of a LIST OF a shared type: an item is a reference; copying retains it, freeing releases it.
static void ref_item_free(void *at) { qbr_ref_release(*(qbr_ref **)at); }
static void ref_item_copy(void *to, const void *from) { qbr_ref_set((qbr_ref **)to, *(qbr_ref *const *)from); }
static qbr_kind ref_item_kind = {sizeof(qbr_ref *), NULL, ref_item_free, ref_item_copy, NULL};

// REF TYPE Window: parent AS Window OR NOTHING, children AS LIST OF Window.
struct Window {
    qbr_ref *parent;
    qbr_list *children;
};
static void window_make(char *f) { ((Window *)f)->children = qbr_list_new(&ref_item_kind); }
static void window_drop(char *f) {
    drop_ref(((Window *)f)->parent);
    qbr_list_free(((Window *)f)->children);
}
static void window_visit(char *f, qbr_ref_visitor v, void *a) {
    Window *w = (Window *)f;
    v(w->parent, a);
    for (int64 i = 0; i < w->children->count; i++)
        v(*(qbr_ref **)(w->children->items.data() + i * sizeof(qbr_ref *)), a);
}
static qbr_rkind window_kind = {sizeof(Window), 1, window_make, window_drop, window_visit};

// REF TYPE Node: links AS MAP OF LONG TO Node.
static qbr_kind long_kind = {sizeof(int32), NULL, NULL, NULL, NULL};
struct Node {
    qbr_map *links;
};
static void node_make(char *f) { ((Node *)f)->links = qbr_map_new(&long_kind, &ref_item_kind); }
static void node_drop(char *f) { qbr_map_free(((Node *)f)->links); }
static void node_visit(char *f, qbr_ref_visitor v, void *a) {
    qbr_map *m = ((Node *)f)->links;
    for (size_t i = 0; i < m->dead.size(); i++)
        if (!m->dead[i])
            v(*(qbr_ref **)qbr_map_value_at(m, (int64)i), a);
}
static qbr_rkind node_kind = {sizeof(Node), 1, node_make, node_drop, node_visit};

// TYPE Pair: x AS LONG, other AS Holder OR NOTHING.   REF TYPE Holder: pair AS Pair.
// The circle passes through a plain record.
struct Pair {
    int32 x;
    qbr_ref *other;
};
struct Holder {
    Pair pair;
};
static void holder_drop(char *f) { drop_ref(((Holder *)f)->pair.other); }
static void holder_visit(char *f, qbr_ref_visitor v, void *a) { v(((Holder *)f)->pair.other, a); }
static qbr_rkind holder_kind = {sizeof(Holder), 1, NULL, holder_drop, holder_visit};

// REF TYPE Keeper: city AS City. It refers to a type of a circle but no circle leads back to it: not tracked.
struct Keeper {
    qbr_ref *city;
};
static void keeper_drop(char *f) { drop_ref(((Keeper *)f)->city); }
static qbr_rkind keeper_kind = {sizeof(Keeper), 0, NULL, keeper_drop, NULL};

// REF TYPE Camp: plain AS Plain, self AS Camp OR NOTHING. Tracked, and holds a record of an untracked type.
struct Camp {
    qbr_ref *plain;
    qbr_ref *self;
};
static void camp_drop(char *f) {
    drop_ref(((Camp *)f)->plain);
    drop_ref(((Camp *)f)->self);
}
static void camp_visit(char *f, qbr_ref_visitor v, void *a) {
    v(((Camp *)f)->plain, a);
    v(((Camp *)f)->self, a);
}
static qbr_rkind camp_kind = {sizeof(Camp), 1, NULL, camp_drop, camp_visit};

// REF TYPE Link: next AS Link OR NOTHING.
struct Link {
    qbr_ref *next;
};
static void link_drop(char *f) { drop_ref(((Link *)f)->next); }
static void link_visit(char *f, qbr_ref_visitor v, void *a) { v(((Link *)f)->next, a); }
static qbr_rkind link_kind = {sizeof(Link), 1, NULL, link_drop, link_visit};

#define FIELDS(T, r) ((T *)qbr_ref_fields(r))

// A city and its army, each referring to the other, held by nothing else.
static void make_circle() {
    qbr_ref *c = qbr_ref_new(&city_kind);
    qbr_ref *a = qbr_ref_new(&army_kind);
    qbr_ref_set(&FIELDS(City, c)->army, a);
    qbr_ref_set(&FIELDS(Army, a)->location, c);
    qbr_ref_release(a);
    qbr_ref_release(c);
}

// Each test starts and ends with no record alive.
static bool none_alive() {
    qbr_collect();
    return qbr_live_refs == 0 && qbr_tracked_refs == 0 && qbr_live_items == 0 && qbr_live_colls == 0;
}

// ---- Tests ----

// A record is freed when its count reaches 0, and not before.
void test_counted() {
    qbr_ref *p = qbr_ref_new(&plain_kind);
    test_assert_ints(qbr_live_refs, 1);
    test_assert_ints(qbr_tracked_refs, 0);
    qbr_ref *q = NULL;
    qbr_ref_set(&q, p);
    test_assert_ints(p->count, 2);
    qbr_ref_release(p);
    test_assert_ints(qbr_live_refs, 1);
    qbr_ref_set(&q, NULL);
    test_assert_ints(qbr_live_refs, 0);
    test_assert(none_alive());
}

// Storing a record into the place that holds it keeps it.
void test_store_into_itself() {
    qbr_ref *place = NULL;
    qbr_ref_set(&place, qbr_ref_temp(qbr_ref_new(&plain_kind)));
    qbr_ref_temps_release(0);
    qbr_ref_set(&place, place);
    test_assert_ints(qbr_live_refs, 1);
    test_assert_ints(place->count, 1);
    qbr_ref_set(&place, NULL);
    test_assert(none_alive());
}

// A city and an army that refer to each other: counting leaves them, a collection frees them.
void test_circle() {
    make_circle();
    test_assert_ints(qbr_live_refs, 2);
    qbr_collect();
    test_assert_ints(qbr_live_refs, 0);
    test_assert(none_alive());
}

// A circle that a variable still reaches survives a collection, and goes after the variable lets it go.
void test_circle_held() {
    qbr_ref *c = qbr_ref_new(&city_kind);
    qbr_ref *a = qbr_ref_new(&army_kind);
    qbr_ref_set(&FIELDS(City, c)->army, a);
    qbr_ref_set(&FIELDS(Army, a)->location, c);
    qbr_ref_release(a);
    FIELDS(City, c)->value = 7;
    qbr_collect();
    test_assert_ints(qbr_live_refs, 2);
    test_assert_ints(FIELDS(City, c)->value, 7);
    test_assert(FIELDS(Army, FIELDS(City, c)->army)->location == c);
    qbr_ref_release(c);
    test_assert_ints(qbr_live_refs, 2);
    test_assert(none_alive());
}

// A circle that only a record of an untracked type reaches survives a collection: the reference from outside the
// tracked records counts.
void test_circle_held_by_untracked() {
    qbr_ref *k = qbr_ref_new(&keeper_kind);
    qbr_ref *c = qbr_ref_new(&city_kind);
    qbr_ref *a = qbr_ref_new(&army_kind);
    qbr_ref_set(&FIELDS(Keeper, k)->city, c);
    qbr_ref_set(&FIELDS(City, c)->army, a);
    qbr_ref_set(&FIELDS(Army, a)->location, c);
    qbr_ref_release(a);
    qbr_ref_release(c);
    qbr_collect();
    test_assert_ints(qbr_live_refs, 3);
    qbr_ref_release(k);
    test_assert_ints(qbr_live_refs, 2);
    test_assert(none_alive());
}

// A record of an untracked type that only a circle holds is freed with the circle: a camp that refers to itself,
// and to a Plain that nothing else holds.
void test_untracked_held_by_circle() {
    qbr_ref *camp = qbr_ref_new(&camp_kind);
    qbr_ref *p = qbr_ref_new(&plain_kind);
    qbr_ref_set(&FIELDS(Camp, camp)->plain, p);
    qbr_ref_set(&FIELDS(Camp, camp)->self, camp);
    qbr_ref_release(p);
    qbr_ref_release(camp);
    test_assert_ints(qbr_live_refs, 2);
    test_assert_ints(qbr_tracked_refs, 1);
    qbr_collect();
    test_assert_ints(qbr_live_refs, 0);
    test_assert(none_alive());
}

// A tree of 1,000 windows: each child refers to its parent, and each parent to its children through a list.
void test_tree_through_a_list() {
    qbr_ref *root = qbr_ref_new(&window_kind);
    std::vector<qbr_ref *> made = {root};
    for (int i = 1; i < 1000; i++) {
        qbr_ref *parent = made[(i - 1) / 3];
        qbr_ref *w = qbr_ref_temp(qbr_ref_new(&window_kind));
        qbr_ref_set(&FIELDS(Window, w)->parent, parent);
        qbr_list_add_v(FIELDS(Window, parent)->children, w);
        made.push_back(w);
        qbr_ref_temps_release(0);
    }
    test_assert_ints(qbr_live_refs, 1000);
    test_assert_ints(FIELDS(Window, root)->children->count, 3);
    qbr_collect();
    test_assert_ints(qbr_live_refs, 1000);
    qbr_ref_release(root);
    test_assert_ints(qbr_live_refs, 1000);
    qbr_collect();
    test_assert_ints(qbr_live_refs, 0);
    test_assert(none_alive());
}

// A circle through a map's values: two nodes that link to each other.
void test_circle_through_a_map() {
    qbr_ref *x = qbr_ref_new(&node_kind);
    qbr_ref *y = qbr_ref_new(&node_kind);
    qbr_ref_set((qbr_ref **)qbr_map_put_v(FIELDS(Node, x)->links, (int32)1), y);
    qbr_ref_set((qbr_ref **)qbr_map_put_v(FIELDS(Node, y)->links, (int32)1), x);
    qbr_ref_set((qbr_ref **)qbr_map_put_v(FIELDS(Node, y)->links, (int32)2), y);
    qbr_ref_release(y);
    qbr_collect();
    test_assert_ints(qbr_live_refs, 2);
    qbr_ref_release(x);
    test_assert_ints(qbr_live_refs, 2);
    test_assert(none_alive());
}

// A circle through a plain record held in a field.
void test_circle_through_a_record() {
    qbr_ref *h = qbr_ref_new(&holder_kind);
    qbr_ref_set(&FIELDS(Holder, h)->pair.other, h);
    FIELDS(Holder, h)->pair.x = 3;
    qbr_ref_release(h);
    test_assert_ints(qbr_live_refs, 1);
    test_assert(none_alive());
}

// A record a statement made and holds only as a temporary survives a collection in the same statement.
void test_temporary_survives() {
    size_t mark = qbr_ref_temps_mark();
    qbr_ref *c = qbr_ref_temp(qbr_ref_new(&city_kind));
    qbr_ref *a = qbr_ref_temp(qbr_ref_new(&army_kind));
    qbr_ref_set(&FIELDS(City, c)->army, a);
    qbr_ref_set(&FIELDS(Army, a)->location, c);
    qbr_collect();
    test_assert_ints(qbr_live_refs, 2);
    qbr_ref_temps_release(mark);
    test_assert_ints(qbr_live_refs, 2);
    test_assert(none_alive());
}

// A chain of 1,000,000 records is freed by counting when its first record goes, without a deep stack.
void test_long_chain() {
    qbr_ref *head = NULL;
    for (int i = 0; i < 1000000; i++) {
        qbr_ref *l = qbr_ref_new(&link_kind);
        FIELDS(Link, l)->next = head; // the new record takes over the count `head` held
        head = l;
    }
    test_assert_ints(qbr_live_refs, 1000000);
    qbr_ref_release(head);
    test_assert_ints(qbr_live_refs, 0);
    test_assert(none_alive());
}

// 1,000,000 circles made and dropped, with no collection run by hand: the trigger keeps the live records bounded.
void test_trigger_bounds_the_live_records() {
    int64 most = 0;
    for (int i = 0; i < 1000000; i++) {
        make_circle();
        if (qbr_tracked_refs > most)
            most = qbr_tracked_refs;
    }
    test_assert(most <= 2 * qbr_collect_min + 2);
    test_assert(none_alive());
}

// A use of NOTHING: error 91, and zero fields that take a store and lose it.
void test_use_of_nothing() {
    int32 before = error_count;
    City *f = (City *)qbr_ref_at(NULL, &city_kind);
    test_assert_ints(error_count, before + 1);
    test_assert_ints(last_error, 91);
    test_assert(f != NULL);
    test_assert_ints(f->value, 0);
    f->value = 5;
    City *g = (City *)qbr_ref_at(NULL, &city_kind);
    test_assert_ints(g->value, 0);
    qbr_ref *c = qbr_ref_new(&city_kind);
    test_assert((char *)qbr_ref_at(c, &city_kind) == qbr_ref_fields(c));
    test_assert_ints(error_count, before + 2);
    qbr_ref_release(c);
    test_assert(none_alive());
}

int main() {
    struct unit_test tests[] = {
        {test_counted, "counted"},
        {test_store_into_itself, "store-into-itself"},
        {test_circle, "circle"},
        {test_circle_held, "circle-held"},
        {test_circle_held_by_untracked, "circle-held-by-untracked"},
        {test_untracked_held_by_circle, "untracked-held-by-circle"},
        {test_tree_through_a_list, "tree-through-a-list"},
        {test_circle_through_a_map, "circle-through-a-map"},
        {test_circle_through_a_record, "circle-through-a-record"},
        {test_temporary_survives, "temporary-survives"},
        {test_long_chain, "long-chain"},
        {test_trigger_bounds_the_live_records, "trigger-bounds-the-live-records"},
        {test_use_of_nothing, "use-of-nothing"},
    };

    return run_tests("ref_rt", tests, sizeof(tests) / sizeof(*tests));
}
