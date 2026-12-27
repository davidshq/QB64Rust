// Tests of the strings kept in conventional memory (libqb/internal/c/libqb/src/qbs_cmem.cpp): the strings of a
// program's DBLOCK, whose text sits in the 64 KB from cmem + 1280 and whose descriptor of 4 bytes there holds the
// length and offset that VARPTR and SADD read. Made, set, grown in place and moved, packed when the space runs out,
// and their list compacted. QB64Rust's own: the values follow from the code. The out-of-memory errors 513 to 515
// end the program, and are not tested.

#include "check.h"

#include <algorithm>
#include <string>
#include <vector>

extern uint32 qbs_cmem_sp;
extern uint32 cmem_sp;
extern qbs *singlespace;
void qbs_copy_cmem(qbs *deststr, qbs *srcstr);

namespace qbs_cmem_test {
using namespace libqb_test;

// A string in conventional memory holding s: a variable's, or a temporary when tmp is 1.
inline qbs *cm(const std::string &s, uint8_t tmp) {
    qbs *q = qbs_new_cmem((int32_t)s.size(), tmp);
    if (!s.empty())
        memcpy(q->chr, s.data(), s.size());
    return q;
}

// Whether a string's descriptor in DBLOCK holds its length and offset.
inline bool described(const qbs *s) {
    return s->cmem_descriptor && s->cmem_descriptor[0] == (uint16_t)s->len &&
           s->cmem_descriptor[1] == (uint16_t)(s->chr - (uint8_t *)dblock);
}

// Where a string's text starts, from DBLOCK's start.
inline intptr_t at(const qbs *s) {
    return s->chr - (uint8_t *)dblock;
}

// Sets dest to a copy of s, from a string that dest cannot take over (as a literal in generated code).
inline void set(qbs *dest, const std::string &s) {
    qbs_set(dest, qbs_new_txt_len(s.data(), (int32_t)s.size()));
}

// Frees the strings, the last listed first, so that the list ends where it started. Then gives back the
// descriptors' space, as generated code does at the end of a SUB.
inline void free_all(std::vector<qbs *> all, uint32_t saved_cmem_sp) {
    std::sort(all.begin(), all.end(), [](const qbs *a, const qbs *b) { return a->listi > b->listi; });
    for (qbs *s : all)
        qbs_free(s);
    cmem_sp = saved_cmem_sp;
}

void made() {
    uint32_t saved = cmem_sp;
    qbs *v = cm("HELLO", 0);
    CHECK_INT("a variable's string is in conventional memory", v->in_cmem, 1);
    CHECK_INT("its text is in DBLOCK", at(v) >= 256 && at(v) + 5 <= (intptr_t)cmem_sp, 1);
    CHECK_INT("its descriptor", described(v), 1);
    CHECK_INT("its descriptor is in DBLOCK's top", (intptr_t)v->cmem_descriptor_offset, (intptr_t)cmem_sp);
    qbs *t = cm("TMP", 1);
    CHECK_INT("a temporary is in conventional memory", t->in_cmem, 1);
    CHECK_INT("a temporary has no descriptor", t->cmem_descriptor == NULL, 1);
    CHECK_INT("a temporary comes after", at(t), at(v) + 5);
    CHECK_INT("the space used ends after it", (intptr_t)qbs_cmem_sp, at(t) + 3);
    free_all({v, t}, saved);
}

void fixed() {
    uint32_t saved = cmem_sp;
    qbs *in = qbs_new_fixed((uint8_t *)dblock + 1000, 6, 0);
    CHECK_INT("a fixed string in DBLOCK has a descriptor", described(in), 1);
    CHECK_INT("its offset", in->cmem_descriptor[1], 1000);
    uint8_t outside[6] = {0};
    qbs *out = qbs_new_fixed(outside, 6, 0);
    CHECK_INT("a fixed string outside it has none", out->cmem_descriptor == NULL, 1);
    qbs *tmp = qbs_new_fixed((uint8_t *)dblock + 1000, 6, 1);
    CHECK_INT("a temporary fixed string in DBLOCK has none", tmp->cmem_descriptor == NULL, 1);
    qbs_free(tmp);
    qbs_free(out);
    qbs_free(in);
    cmem_sp = saved;
}

// qbs_set with a temporary of conventional memory: the variable takes the temporary's text and place in the list.
void taken_over() {
    uint32_t saved = cmem_sp;
    qbs *v = cm("A", 0);
    qbs *t = cm("WORLD", 1);
    uint8_t *place = t->chr;
    int32_t listi = t->listi;
    qbs_set(v, t);
    CHECK_TEXT("a temporary taken over", text(v), "WORLD");
    CHECK_INT("its text stays where it was", v->chr == place, 1);
    CHECK_INT("its place in the list", v->listi, listi);
    CHECK_INT("the descriptor", described(v), 1);
    free_all({v}, saved);
}

// qbs_set with a longer text (qbs_copy_cmem), each way it finds room.
void grown() {
    uint32_t saved = cmem_sp;
    // The last string grows where it is.
    qbs *last = cm("AB", 0);
    intptr_t place = at(last);
    set(last, "ABCDEFG");
    CHECK_TEXT("the last string, grown", text(last), "ABCDEFG");
    CHECK_INT("in place", at(last), place);
    CHECK_INT("the space used ends after it", (intptr_t)qbs_cmem_sp, place + 7);
    CHECK_INT("its descriptor", described(last), 1);
    free_all({last}, saved);

    // A string followed by another grows into the room it had before it shrank.
    qbs *a = cm("1234567890", 0);
    qbs *b = cm("XY", 0);
    place = at(a);
    set(a, "abc");
    CHECK_TEXT("shrunk", text(a), "abc");
    set(a, "abcdefgh");
    CHECK_TEXT("grown again", text(a), "abcdefgh");
    CHECK_INT("in place", at(a), place);
    CHECK_INT("its descriptor", described(a), 1);
    CHECK_TEXT("the next string", text(b), "XY");

    // Past that room it moves to the end of the space used, and to the end of the list.
    set(a, "0123456789ABCDEF");
    CHECK_TEXT("grown past the next string", text(a), "0123456789ABCDEF");
    CHECK_INT("it moved after it", at(a), at(b) + 2);
    CHECK_INT("and after it in the list", a->listi > b->listi, 1);
    CHECK_INT("its descriptor", described(a), 1);
    CHECK_TEXT("the next string, untouched", text(b), "XY");
    CHECK_INT("whose descriptor holds", described(b), 1);
    free_all({a, b}, saved);

    // A string whose later strings are all freed is the last again, and grows where it is.
    a = cm("ab", 0);
    b = cm("cd", 0);
    qbs *c = cm("ef", 0);
    place = at(a);
    qbs_free(b);
    qbs_free(c);
    set(a, "abcdefghij");
    CHECK_TEXT("the strings after it freed, grown", text(a), "abcdefghij");
    CHECK_INT("in place", at(a), place);
    CHECK_INT("the space used ends after it", (intptr_t)qbs_cmem_sp, place + 10);
    CHECK_INT("its descriptor", described(a), 1);
    free_all({a}, saved);

    // Copying from the temporary listed after it, the string takes the temporary's space too. qbs_set would take
    // the temporary over instead; qbs_copy_cmem is called as its comment allows.
    a = cm("ab", 0);
    qbs *t = cm("SOURCE", 1);
    place = at(a);
    qbs_copy_cmem(a, t);
    CHECK_TEXT("copied from the temporary after it", text(a), "SOURCE");
    CHECK_INT("in place", at(a), place);
    CHECK_INT("the space used ends after it", (intptr_t)qbs_cmem_sp, place + 6);
    CHECK_INT("its descriptor", described(a), 1);
    qbs_free(t); // listed past the list's end now: its place is cleared and the end stays
    free_all({a}, saved);
}

// When the space runs out, the strings are packed down over the gaps: their text moves and their descriptors
// follow. The packing starts at DBLOCK's first byte but counts the space used from byte 256
// (qbs_cmem_descriptor_space), so the next string starts 256 bytes after the last one packed. QB64pe's way, kept:
// a row of docs/todo/someday/qb64pe-behaviors.md.
void packed() {
    uint32_t saved = cmem_sp;
    const std::string as(20000, 'A'), bs(20000, 'B'), cs(30000, 'C');
    qbs *a = cm(as, 0);
    qbs *b = cm(bs, 0);
    intptr_t b_place = at(b);
    qbs_free(a);
    qbs *c = cm(cs, 0);
    CHECK_INT("made after packing", c->len, 30000);
    CHECK_INT("the later string moved down over the freed one", b_place - at(b) >= 20000, 1);
    CHECK_INT("its text", text(b) == bs, 1);
    CHECK_INT("its descriptor", described(b), 1);
    CHECK_INT("the new string 256 bytes after it", at(c), at(b) + 20000 + 256);
    CHECK_INT("the new string's descriptor", described(c), 1);
    free_all({b, c}, saved);

    // A string set to a text longer than the space left: unlisted, the rest packed, and made again at the end.
    qbs *x = cm(as, 0);
    qbs *y = cm("yy", 0);
    qbs *z = cm(bs, 0);
    qbs_free(x);
    const std::string ys(30000, 'Y');
    set(y, ys);
    CHECK_INT("a string grown past the space left", text(y) == ys, 1);
    CHECK_INT("its descriptor", described(y), 1);
    CHECK_INT("the string after it moved down", text(z) == bs && described(z), 1);
    CHECK_INT("and the grown string 256 bytes after that", at(y), at(z) + 20000 + 256);
    free_all({y, z}, saved);

    CHECK_TEXT("libqb's own SPACE$(1), after all of it", text(singlespace), " ");
}

// Leaves n bytes between the strings and DBLOCK's top, with 30,000 freed bytes below a string that stays.
inline qbs *nearly_full(uint32_t n) {
    qbs *freed = cm(std::string(30000, 'F'), 0);
    qbs *stays = cm("stays", 0);
    qbs_free(freed);
    cmem_sp = qbs_cmem_sp + n;
    return stays;
}

// A descriptor needs 4 bytes. Where only 2 are left, the strings are packed first (DIVERGENCES-QB64PE.md D-125);
// QB64pe raises error 514 or 515.
void room_for_descriptors() {
    uint32_t saved = cmem_sp;
    qbs *stays = nearly_full(2);
    qbs *made = cm("", 0);
    CHECK_INT("a string's descriptor has room after packing", described(made), 1);
    CHECK_INT("the space used is below it", qbs_cmem_sp <= cmem_sp, 1);
    CHECK_INT("the string that stays", text(stays) == "stays" && described(stays), 1);
    set(made, "made");
    CHECK_INT("both hold their text", text(made) == "made" && text(stays) == "stays", 1);
    free_all({stays, made}, saved);

    stays = nearly_full(2);
    uint8_t *place = (uint8_t *)dblock + 65000;
    memcpy(place, "fixed", 5);
    qbs *f = qbs_new_fixed(place, 5, 0);
    CHECK_INT("a fixed-length string's descriptor has room after packing", described(f), 1);
    CHECK_INT("the space used is below it", qbs_cmem_sp <= cmem_sp, 1);
    CHECK_INT("both strings hold their text", text(f) == "fixed" && text(stays) == "stays" && described(stays), 1);
    qbs_free(f);
    free_all({stays}, saved);
}

// The list of strings has 65,536 places. When it is full, the freed places are closed up and it doubles if still
// half full.
void list_compacted() {
    // Empty temporaries until the list's last place, 65,535, is taken. They use no bytes of DBLOCK.
    std::vector<qbs *> all;
    do
        all.push_back(cm("", 1));
    while (all.back()->listi < 65535);
    CHECK_INT("the list filled", all.back()->listi, 65535);
    // Every second one freed, but the last, so that the list keeps its end.
    std::vector<qbs *> left;
    for (size_t i = 0; i < all.size(); i++) {
        if (i % 2 == 0 && i + 1 < all.size())
            qbs_free(all[i]);
        else
            left.push_back(all[i]);
    }
    // The next string finds the list full, closes up the freed places and takes the place after them.
    qbs *more = cm("", 1);
    int32_t closed = 1;
    for (size_t i = 1; i < left.size(); i++)
        if (left[i]->listi != left[i - 1]->listi + 1)
            closed = 0;
    CHECK_INT("the freed places closed up", closed, 1);
    CHECK_INT("the strings left moved down", left.back()->listi < 65535, 1);
    CHECK_INT("the next one takes the place after them", more->listi, left.back()->listi + 1);
    int32_t first = left.front()->listi;
    // Past half the list's 65,536 places, it doubled: more strings than that fit now.
    std::vector<qbs *> extra;
    while ((more->listi + (int32_t)extra.size()) < 70000)
        extra.push_back(cm("", 1));
    CHECK_INT("70,000 places", extra.empty() ? more->listi : extra.back()->listi, 70000);
    for (auto s = extra.rbegin(); s != extra.rend(); ++s)
        qbs_free(*s);
    qbs_free(more);
    for (auto s = left.rbegin(); s != left.rend(); ++s)
        qbs_free(*s);
    // The list ends where the strings left began.
    uint32_t saved = cmem_sp;
    qbs *next = cm("N", 0);
    CHECK_INT("the list ends where it started", next->listi, first);
    free_all({next}, saved);
}

} // namespace qbs_cmem_test

int32_t qbs_cmem_tests() {
    qbs_cmem_test::made();
    qbs_cmem_test::fixed();
    qbs_cmem_test::taken_over();
    qbs_cmem_test::grown();
    qbs_cmem_test::packed();
    qbs_cmem_test::room_for_descriptors();
    qbs_cmem_test::list_compacted();
    return libqb_test::finish("qbs_cmem");
}
