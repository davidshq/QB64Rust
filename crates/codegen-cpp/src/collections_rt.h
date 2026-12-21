// Lists and maps (OpenSpec change lists-and-maps, design D12). One list and one map for every item type: the items
// are bytes, and an item kind says how many bytes one takes and how to make, free, copy and compare one. The code
// generator writes a kind for each item type a program uses (qbr_kind_<type>). A variable holds a pointer to its
// list or map, made where a string variable is made and freed where one is freed.
//
// A failed index raises error 9 as an array's subscript does (design D7): the read gets a zero item of the kind,
// made anew each time so that a store into it is lost, and a change does nothing.

#include <algorithm>
#include <unordered_map>
#include <string>
#include <vector>

struct qbr_kind {
    int32 size;
    void (*make)(void *at);                        // a new item at zero bytes; NULL: the zero bytes are the item
    void (*free)(void *at);                        // NULL: nothing to free
    void (*copy)(void *to, const void *from);      // into a made item; NULL: the bytes
    int32 (*compare)(const void *a, const void *b); // -1, 0 or 1; NULL: the type has no order
};

// What the helper has made and not yet freed: items of every kind, and lists and maps. A verification program reads
// them through a library header, to show that each is freed once (task 4.5 of lists-and-maps, design D15).
int64 qbr_live_items = 0, qbr_live_colls = 0;

static void qbr_item_make(qbr_kind *k, char *at) {
    memset(at, 0, k->size);
    if (k->make)
        k->make(at);
    qbr_live_items++;
}

static void qbr_item_free(qbr_kind *k, char *at) {
    if (k->free)
        k->free(at);
    qbr_live_items--;
}

// The most items a list holds and keys a map holds, so that a count and an index are a LONG.
static const int64 qbr_limit = 2147483647;

// Room for `more` elements at the end of `v`, grown as push_back grows it, so that an insert after it moves nothing
// to new memory. False when the memory runs out: the caller raises error 7 and changes nothing (design D7).
template <typename T> static bool qbr_room(std::vector<T> &v, size_t more) {
    if (v.size() + more <= v.capacity())
        return true;
    try {
        v.reserve(std::max(v.capacity() * 2, v.size() + more));
    } catch (const std::exception &) { // std::bad_alloc, or std::length_error past the vector's limit
        return false;
    }
    return true;
}

static void qbr_item_copy(qbr_kind *k, char *to, const char *from) {
    if (k->copy)
        k->copy(to, from);
    else
        memmove(to, from, k->size);
}

// A new zero item for a failed read. It is never freed: an expression may still hold an earlier one (two failed
// reads of string items under ON ERROR ... RESUME NEXT), and only a failed read makes one.
static char *qbr_kind_zero(qbr_kind *k) {
    char *zero = (char *)malloc(k->size);
    qbr_item_make(k, zero);
    return zero;
}

// An item passed to a procedure (design D8): a copy of the item at `from` in a block of its own, which the procedure
// gets by reference.
static char *qbr_item_dup(qbr_kind *k, const char *from) {
    char *at = (char *)malloc(k->size);
    qbr_item_make(k, at);
    qbr_item_copy(k, at, from);
    return at;
}

// The item to store back into, found again after the call: NULL when finding it raised an error (the index or key
// is gone, and `at` is the zero item).
static char *qbr_item_to(const char *at) { return is_error_pending() ? NULL : (char *)at; }

// After the call: the copy stored back at `to` (NULL when an error is pending: not stored), and its block freed.
static void qbr_item_back(qbr_kind *k, char *to, char *from) {
    if (to)
        qbr_item_copy(k, to, from);
    qbr_item_free(k, from);
    free(from);
}

// A member array of an item passed to a procedure: a copy of its `n` elements at `from`, each `size` bytes, in a
// block of its own, over which the procedure gets an array. `k` is the elements' kind, NULL when they are only bytes.
static char *qbr_items_dup(qbr_kind *k, int64 n, int64 size, const char *from) {
    char *at = (char *)malloc(n * size);
    if (!k) {
        memcpy(at, from, n * size);
        return at;
    }
    for (int64 i = 0; i < n; i++) {
        qbr_item_make(k, at + i * size);
        qbr_item_copy(k, at + i * size, from + i * size);
    }
    return at;
}

// After the call: the elements stored back at `to` (NULL when an error is pending: not stored), and the block freed.
static void qbr_items_back(qbr_kind *k, int64 n, int64 size, char *to, char *from) {
    if (!k && to)
        memcpy(to, from, n * size);
    for (int64 i = 0; k && i < n; i++) {
        if (to)
            qbr_item_copy(k, to + i * size, from + i * size);
        qbr_item_free(k, from + i * size);
    }
    free(from);
}

// After a call that got a copy of a `_DYNAMIC` member array of an item, the descriptor `*from`: it takes the place
// of the item's own at `to`, which `release` frees (NULL when an error is pending: the copy is freed).
static void qbr_dyn_back(void (*release)(intptr_t *), intptr_t **to, intptr_t **from) {
    if (to) {
        release(*to);
        *to = *from;
    } else {
        release(*from);
    }
    *from = NULL;
}

// A string's order: byte by byte, and a string that is the start of another comes first.
static int32 qbr_str_compare(const void *a, const void *b) {
    qbs *x = *(qbs *const *)a, *y = *(qbs *const *)b;
    int32 n = x->len < y->len ? x->len : y->len;
    int c = n ? memcmp(x->chr, y->chr, n) : 0;
    if (c)
        return c < 0 ? -1 : 1;
    return (x->len > y->len) - (x->len < y->len);
}

// `count` is first and kept equal to the number of items, so that a debugger reads it from memory without knowing
// how the C++ library lays out a vector (design D13 of lists-and-maps).
struct qbr_list {
    int64 count = 0;
    qbr_kind *kind;
    std::vector<char> items;
};

static qbr_list *qbr_list_new(qbr_kind *k) {
    qbr_list *l = new qbr_list;
    l->kind = k;
    qbr_live_colls++;
    return l;
}

static int64 qbr_list_count(const qbr_list *l) { return l->count; }

static void qbr_list_clear(qbr_list *l) {
    int32 size = l->kind->size;
    for (size_t at = 0; at < l->items.size(); at += size)
        qbr_item_free(l->kind, l->items.data() + at);
    l->items.clear();
    l->count = 0;
}

static void qbr_list_free(qbr_list *l) {
    if (!l)
        return;
    qbr_list_clear(l);
    delete l;
    qbr_live_colls--;
}

// The address of item i, or of the zero item after error 9.
static char *qbr_list_at(qbr_list *l, int64 i) {
    if (i < 0 || i >= qbr_list_count(l)) {
        error(9);
        return qbr_kind_zero(l->kind);
    }
    return l->items.data() + i * l->kind->size;
}

// A copy of the item at `item` put before item i (0 to the count). The copy is made before the list grows, so
// `item` may be an item of the list itself. Error 7 when the list is full or the memory runs out.
static void qbr_list_insert(qbr_list *l, int64 i, const char *item) {
    if (i < 0 || i > qbr_list_count(l)) {
        error(9);
        return;
    }
    int32 size = l->kind->size;
    if (qbr_list_count(l) >= qbr_limit) {
        error(7);
        return;
    }
    // The copy first: qbr_room may move the items to new memory, and `item` with them.
    std::vector<char> one(size);
    qbr_item_make(l->kind, one.data());
    qbr_item_copy(l->kind, one.data(), item);
    if (!qbr_room(l->items, size)) {
        qbr_item_free(l->kind, one.data());
        error(7);
        return;
    }
    l->items.insert(l->items.begin() + i * size, one.begin(), one.end());
    l->count++;
}

static void qbr_list_add(qbr_list *l, const char *item) { qbr_list_insert(l, qbr_list_count(l), item); }

static void qbr_list_remove(qbr_list *l, int64 i) {
    if (i < 0 || i >= qbr_list_count(l)) {
        error(9);
        return;
    }
    int32 size = l->kind->size;
    qbr_item_free(l->kind, l->items.data() + i * size);
    l->items.erase(l->items.begin() + i * size, l->items.begin() + (i + 1) * size);
    l->count--;
}

// The index of the first item equal to the one at `item`, or -1. The kind has an order.
static int64 qbr_list_find(const qbr_list *l, const char *item) {
    int32 size = l->kind->size;
    int64 n = qbr_list_count(l);
    for (int64 i = 0; i < n; i++)
        if (l->kind->compare(l->items.data() + i * size, item) == 0)
            return i;
    return -1;
}

// The operations that take a value, over a value of the item's C++ type. The value goes into a buffer of the
// kind's size when the item is larger than the value (a _FLOAT takes 32 bytes, a long double 16 or 8); any other
// value is read in place.
template <typename T> struct qbr_item_buf {
    std::vector<char> bytes;
    const char *at;
    qbr_item_buf(const qbr_kind *k, const T &v) {
        if (k->size <= (int32)sizeof(T)) {
            at = (const char *)&v;
            return;
        }
        bytes.resize(k->size);
        memcpy(bytes.data(), &v, sizeof(T));
        at = bytes.data();
    }
};
template <typename T> static void qbr_list_add_v(qbr_list *l, T v) {
    qbr_item_buf<T> b(l->kind, v);
    qbr_list_add(l, b.at);
}
template <typename T> static void qbr_list_insert_v(qbr_list *l, int64 i, T v) {
    qbr_item_buf<T> b(l->kind, v);
    qbr_list_insert(l, i, b.at);
}
template <typename T> static int64 qbr_list_find_v(const qbr_list *l, T v) {
    qbr_item_buf<T> b(l->kind, v);
    return qbr_list_find(l, b.at);
}

// A list's or map's pointer as an item to copy from (an item of a list literal): the slot that holds the pointer,
// a temporary that lasts to the end of the full expression.
struct qbr_slot {
    const void *p;
    explicit qbr_slot(const void *p) : p(p) {}
    operator const char *() const { return (const char *)&p; }
};

// The items from smallest to largest; equal items keep their order. An item's bytes move whole, so a string
// item keeps its own descriptor.
static void qbr_list_sort(qbr_list *l) {
    int32 size = l->kind->size;
    int64 n = qbr_list_count(l);
    std::vector<int64> order(n);
    for (int64 i = 0; i < n; i++)
        order[i] = i;
    const char *data = l->items.data();
    qbr_kind *k = l->kind;
    std::stable_sort(order.begin(), order.end(),
                     [data, size, k](int64 a, int64 b) { return k->compare(data + a * size, data + b * size) < 0; });
    std::vector<char> items(l->items.size());
    for (int64 i = 0; i < n; i++)
        memcpy(items.data() + i * size, data + order[i] * size, size);
    l->items.swap(items);
}

static void qbr_list_reverse(qbr_list *l) {
    int32 size = l->kind->size;
    int64 n = qbr_list_count(l);
    std::vector<char> one(size);
    char *data = l->items.data();
    for (int64 i = 0, j = n - 1; i < j; i++, j--) {
        memcpy(one.data(), data + i * size, size);
        memcpy(data + i * size, data + j * size, size);
        memcpy(data + j * size, one.data(), size);
    }
}

// `to` made a copy of `from`, item by item: a deep copy. Clearing `to` may free `from`, a list in a shared record that
// only `to` refers to (`nodes = nodes[0].kids`), so nothing is read from it after that.
static void qbr_list_copy(qbr_list *to, const qbr_list *from) {
    if (to == from)
        return;
    int32 size = from->kind->size;
    std::vector<char> items(from->items.size());
    for (size_t at = 0; at < items.size(); at += size) {
        qbr_item_make(from->kind, items.data() + at);
        qbr_item_copy(from->kind, items.data() + at, from->items.data() + at);
    }
    int64 count = from->count;
    qbr_list_clear(to);
    to->items.swap(items);
    to->count = count;
}

// `list.ToArray`: each item copied into the made element of the same index at `to`, which has as many.
static void qbr_list_to(const qbr_list *l, char *to) {
    int32 size = l->kind->size;
    for (size_t at = 0; at < l->items.size(); at += size)
        qbr_item_copy(l->kind, to + at, l->items.data() + at);
}

// `list.FromArray`: the items made copies of the `n` elements at `from`, in order.
static void qbr_list_from(qbr_list *l, const char *from, int64 n) {
    int32 size = l->kind->size;
    std::vector<char> items((size_t)n * size);
    for (size_t at = 0; at < items.size(); at += size) {
        qbr_item_make(l->kind, items.data() + at);
        qbr_item_copy(l->kind, items.data() + at, from + at);
    }
    qbr_list_clear(l);
    l->items.swap(items);
    l->count = n;
}

// `*slot` made an empty list of kind k: made at its first use, emptied at each one after it (a list literal).
static void qbr_list_reset(qbr_list **slot, qbr_kind *k) {
    if (*slot)
        qbr_list_clear(*slot);
    else
        *slot = qbr_list_new(k);
}

// The copy of `from` a call is given (a list in parentheses): made in `*slot` at its first use, and copied into
// anew at each one after it.
static qbr_list *qbr_list_temp(qbr_list **slot, const qbr_list *from) {
    if (!*slot)
        *slot = qbr_list_new(from->kind);
    qbr_list_copy(*slot, from);
    return *slot;
}

// A FUNCTION's list result, which the caller holds in `*slot` until the code runs again (design D10): the one held
// before is freed.
static qbr_list *qbr_list_own(qbr_list **slot, qbr_list *l) {
    qbr_list_free(*slot);
    *slot = l;
    return l;
}

// A map keeps its entries in the order they were added. A removed entry is marked dead and its key and value
// freed; the entries are packed when half of them are dead. `index` finds an entry's position from its key's
// bytes: a string's characters, or an integer's bytes. `count` is the number of live entries, first, as a list's.
struct qbr_map {
    int64 count = 0;
    qbr_kind *key, *value;
    std::vector<char> keys, values;
    std::vector<uint8> dead;
    std::unordered_map<std::string, int64> index;
};

static qbr_map *qbr_map_new(qbr_kind *key, qbr_kind *value) {
    qbr_map *m = new qbr_map;
    m->key = key;
    m->value = value;
    qbr_live_colls++;
    return m;
}

static int64 qbr_map_count(const qbr_map *m) { return m->count; }

static void qbr_map_clear(qbr_map *m) {
    int64 n = (int64)m->dead.size();
    for (int64 i = 0; i < n; i++)
        if (!m->dead[i]) {
            qbr_item_free(m->key, m->keys.data() + i * m->key->size);
            qbr_item_free(m->value, m->values.data() + i * m->value->size);
        }
    m->keys.clear();
    m->values.clear();
    m->dead.clear();
    m->index.clear();
    m->count = 0;
}

static void qbr_map_free(qbr_map *m) {
    if (!m)
        return;
    qbr_map_clear(m);
    delete m;
    qbr_live_colls--;
}

// `to` made a copy of `from`, entry by entry; the dead entries are left out.
static void qbr_map_copy(qbr_map *to, const qbr_map *from) {
    if (to == from)
        return;
    int32 ks = from->key->size, vs = from->value->size;
    int64 n = (int64)from->dead.size(), live = 0;
    std::vector<char> keys(qbr_map_count(from) * ks), values(qbr_map_count(from) * vs);
    std::vector<int64> packed(n);
    for (int64 i = 0; i < n; i++)
        if (!from->dead[i]) {
            qbr_item_make(from->key, keys.data() + live * ks);
            qbr_item_copy(from->key, keys.data() + live * ks, from->keys.data() + i * ks);
            qbr_item_make(from->value, values.data() + live * vs);
            qbr_item_copy(from->value, values.data() + live * vs, from->values.data() + i * vs);
            packed[i] = live++;
        }
    std::unordered_map<std::string, int64> index;
    for (auto &e : from->index)
        index[e.first] = packed[e.second];
    qbr_map_clear(to);
    to->keys.swap(keys);
    to->values.swap(values);
    to->dead.assign(live, 0);
    to->index.swap(index);
    to->count = live;
}

// As qbr_list_temp.
static qbr_map *qbr_map_temp(qbr_map **slot, const qbr_map *from) {
    if (!*slot)
        *slot = qbr_map_new(from->key, from->value);
    qbr_map_copy(*slot, from);
    return *slot;
}

// As qbr_list_own.
static qbr_map *qbr_map_own(qbr_map **slot, qbr_map *m) {
    qbr_map_free(*slot);
    *slot = m;
    return m;
}

// The bytes `index` finds a key by: a string key's characters, so letter case counts; any other key's own bytes.
static std::string qbr_map_index_key(const qbr_map *m, const char *key) {
    if (m->key->compare == qbr_str_compare) {
        qbs *s = *(qbs *const *)key;
        return std::string((const char *)s->chr, s->len);
    }
    return std::string(key, m->key->size);
}

// The position of the key's entry, or -1.
static int64 qbr_map_find(const qbr_map *m, const char *key) {
    auto e = m->index.find(qbr_map_index_key(m, key));
    return e == m->index.end() ? -1 : e->second;
}

static char *qbr_map_value_at(qbr_map *m, int64 i) { return m->values.data() + i * m->value->size; }

// The address of the key's value, or of the value kind's zero item after error 9 when the map does not hold it.
static char *qbr_map_at(qbr_map *m, const char *key) {
    int64 i = qbr_map_find(m, key);
    if (i < 0) {
        error(9);
        return qbr_kind_zero(m->value);
    }
    return qbr_map_value_at(m, i);
}

// The address of the key's value, the key added last with a zero value when the map does not hold it (a store).
// Error 7 when the map is full or the memory runs out: the map is unchanged, and the store goes to a zero item.
static char *qbr_map_put(qbr_map *m, const char *key) {
    int64 i = qbr_map_find(m, key);
    if (i >= 0)
        return qbr_map_value_at(m, i);
    int32 ks = m->key->size, vs = m->value->size;
    i = (int64)m->dead.size();
    bool room = qbr_map_count(m) < qbr_limit && qbr_room(m->keys, ks) && qbr_room(m->values, vs) && qbr_room(m->dead, 1);
    if (room) {
        try {
            m->index.emplace(qbr_map_index_key(m, key), i);
        } catch (const std::exception &) {
            room = false;
        }
    }
    if (!room) {
        error(7);
        return qbr_kind_zero(m->value);
    }
    m->keys.resize((size_t)(i + 1) * ks);
    m->values.resize((size_t)(i + 1) * vs);
    m->dead.push_back(0);
    m->count++;
    if (m->key->compare == qbr_str_compare) {
        // Not qbs_set: it takes a temporary string's characters and frees it, and the caller may find the same key
        // again (a record copied part by part finds its target for each part).
        qbs *s = *(qbs *const *)key, *d = qbs_new(s->len, 0);
        memcpy(d->chr, s->chr, s->len);
        *(qbs **)(m->keys.data() + i * ks) = d;
        qbr_live_items++;
    } else {
        qbr_item_make(m->key, m->keys.data() + i * ks);
        qbr_item_copy(m->key, m->keys.data() + i * ks, key);
    }
    qbr_item_make(m->value, m->values.data() + i * vs);
    return qbr_map_value_at(m, i);
}

static int32 qbr_map_has(const qbr_map *m, const char *key) { return qbr_map_find(m, key) >= 0 ? -1 : 0; }

// The entries packed in their order, the dead ones left out (`Remove`, when half of them are dead).
static void qbr_map_pack(qbr_map *m) {
    int32 ks = m->key->size, vs = m->value->size;
    int64 n = (int64)m->dead.size(), live = 0;
    for (int64 i = 0; i < n; i++)
        if (!m->dead[i]) {
            if (live != i) {
                memmove(m->keys.data() + live * ks, m->keys.data() + i * ks, ks);
                memmove(m->values.data() + live * vs, m->values.data() + i * vs, vs);
                m->index[qbr_map_index_key(m, m->keys.data() + live * ks)] = live;
            }
            live++;
        }
    m->keys.resize((size_t)live * ks);
    m->values.resize((size_t)live * vs);
    m->dead.assign(live, 0);
}

// `map.Remove key`: error 9 and nothing changed when the map does not hold the key.
static void qbr_map_remove(qbr_map *m, const char *key) {
    int64 i = qbr_map_find(m, key);
    if (i < 0) {
        error(9);
        return;
    }
    m->index.erase(qbr_map_index_key(m, key));
    m->count--;
    qbr_item_free(m->key, m->keys.data() + i * m->key->size);
    qbr_item_free(m->value, m->values.data() + i * m->value->size);
    m->dead[i] = 1;
    if ((int64)m->dead.size() >= 2 * qbr_map_count(m) + 8)
        qbr_map_pack(m);
}

// `map.Keys` or `map.Values` (`values`): a list made in `*slot` at its first use, emptied at each one after it,
// that holds a copy of each live key or value in the map's order.
static qbr_list *qbr_map_list(qbr_list **slot, const qbr_map *m, int values) {
    qbr_kind *k = values ? m->value : m->key;
    qbr_list_reset(slot, k);
    const std::vector<char> &from = values ? m->values : m->keys;
    int64 n = (int64)m->dead.size();
    for (int64 i = 0; i < n; i++)
        if (!m->dead[i])
            qbr_list_add(*slot, from.data() + i * k->size);
    return *slot;
}

// The operations that take a key, over a value of the key's C++ type (as qbr_list_add_v).
template <typename T> static char *qbr_map_at_v(qbr_map *m, T k) {
    qbr_item_buf<T> b(m->key, k);
    return qbr_map_at(m, b.at);
}
template <typename T> static char *qbr_map_put_v(qbr_map *m, T k) {
    qbr_item_buf<T> b(m->key, k);
    return qbr_map_put(m, b.at);
}
template <typename T> static int32 qbr_map_has_v(const qbr_map *m, T k) {
    qbr_item_buf<T> b(m->key, k);
    return qbr_map_has(m, b.at);
}
template <typename T> static void qbr_map_remove_v(qbr_map *m, T k) {
    qbr_item_buf<T> b(m->key, k);
    qbr_map_remove(m, b.at);
}
