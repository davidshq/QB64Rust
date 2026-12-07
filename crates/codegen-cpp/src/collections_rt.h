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

static void qbr_item_make(qbr_kind *k, char *at) {
    memset(at, 0, k->size);
    if (k->make)
        k->make(at);
}

static void qbr_item_free(qbr_kind *k, char *at) {
    if (k->free)
        k->free(at);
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

// A string's order: byte by byte, and a string that is the start of another comes first.
static int32 qbr_str_compare(const void *a, const void *b) {
    qbs *x = *(qbs *const *)a, *y = *(qbs *const *)b;
    int32 n = x->len < y->len ? x->len : y->len;
    int c = n ? memcmp(x->chr, y->chr, n) : 0;
    if (c)
        return c < 0 ? -1 : 1;
    return (x->len > y->len) - (x->len < y->len);
}

struct qbr_list {
    qbr_kind *kind;
    std::vector<char> items;
};

static qbr_list *qbr_list_new(qbr_kind *k) {
    qbr_list *l = new qbr_list;
    l->kind = k;
    return l;
}

static int64 qbr_list_count(const qbr_list *l) { return (int64)(l->items.size() / l->kind->size); }

static void qbr_list_clear(qbr_list *l) {
    int32 size = l->kind->size;
    for (size_t at = 0; at < l->items.size(); at += size)
        qbr_item_free(l->kind, l->items.data() + at);
    l->items.clear();
}

static void qbr_list_free(qbr_list *l) {
    if (!l)
        return;
    qbr_list_clear(l);
    delete l;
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
// `item` may be an item of the list itself.
static void qbr_list_insert(qbr_list *l, int64 i, const char *item) {
    if (i < 0 || i > qbr_list_count(l)) {
        error(9);
        return;
    }
    int32 size = l->kind->size;
    std::vector<char> one(size);
    qbr_item_make(l->kind, one.data());
    qbr_item_copy(l->kind, one.data(), item);
    l->items.insert(l->items.begin() + i * size, one.begin(), one.end());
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

// `to` made a copy of `from`, item by item: a deep copy.
static void qbr_list_copy(qbr_list *to, const qbr_list *from) {
    if (to == from)
        return;
    int32 size = from->kind->size;
    std::vector<char> items(from->items.size());
    for (size_t at = 0; at < items.size(); at += size) {
        qbr_item_make(from->kind, items.data() + at);
        qbr_item_copy(from->kind, items.data() + at, from->items.data() + at);
    }
    qbr_list_clear(to);
    to->items.swap(items);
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

// A map keeps its entries in the order they were added. A removed entry is marked dead and its key and value
// freed; the entries are packed when half of them are dead. `index` finds an entry's position from its key's
// bytes: a string's characters, or an integer's bytes.
struct qbr_map {
    qbr_kind *key, *value;
    std::vector<char> keys, values;
    std::vector<uint8> dead;
    std::unordered_map<std::string, int64> index;
};

static qbr_map *qbr_map_new(qbr_kind *key, qbr_kind *value) {
    qbr_map *m = new qbr_map;
    m->key = key;
    m->value = value;
    return m;
}

static int64 qbr_map_count(const qbr_map *m) { return (int64)m->index.size(); }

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
}

static void qbr_map_free(qbr_map *m) {
    if (!m)
        return;
    qbr_map_clear(m);
    delete m;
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
}

// As qbr_list_temp.
static qbr_map *qbr_map_temp(qbr_map **slot, const qbr_map *from) {
    if (!*slot)
        *slot = qbr_map_new(from->key, from->value);
    qbr_map_copy(*slot, from);
    return *slot;
}
