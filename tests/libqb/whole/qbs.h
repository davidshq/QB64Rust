// Tests of BASIC strings' memory (libqb/internal/c/libqb/src/qbs.cpp): qbs_new and qbs_free while libqb packs the
// strings together (qbs_concat) and moves them to larger memory. QB64Rust's own: no program sees where a string is.

#include "check.h"

#include <string>
#include <vector>

namespace qbs_test {
using namespace libqb_test;

// A string's text: len characters that depend on its number, so that a string moved wrongly shows.
inline std::string pattern(int32_t number, int32_t len) {
    std::string s(len, 0);
    for (int32_t i = 0; i < len; i++)
        s[i] = (char)(33 + (number * 7 + i) % 90);
    return s;
}

// How many of the strings do not hold their pattern any more.
inline int32_t damaged(const std::vector<qbs *> &all, const std::vector<int32_t> &lengths) {
    int32_t bad = 0;
    for (size_t i = 0; i < all.size(); i++)
        if (all[i] && text(all[i]) != pattern((int32_t)i, lengths[i]))
            bad++;
    return bad;
}

void packed_and_moved() {
    std::vector<qbs *> all;
    std::vector<int32_t> lengths;
    for (int32_t i = 0; i < 400; i++) {
        lengths.push_back((i * 977) % 5000);
        all.push_back(string_of(pattern(i, lengths[i])));
    }
    CHECK_INT("400 strings of up to 4999 characters", damaged(all, lengths), 0);
    // Gaps between the strings left, which the next packing closes.
    for (int32_t i = 0; i < 400; i += 3) {
        qbs_free(all[i]);
        all[i] = NULL;
    }
    CHECK_INT("after a third of them went", damaged(all, lengths), 0);
    // Larger than the memory libqb starts with (1 MB): the strings are packed, then all moved.
    qbs *large = qbs_new(3000000, 0);
    memset(large->chr, 'L', 3000000);
    CHECK_INT("a string of 3,000,000 characters", large->len, 3000000);
    CHECK_INT("after the memory grew", damaged(all, lengths), 0);
    // Many strings made and freed, so that the packing runs with the memory almost full.
    int32_t bad = 0;
    for (int32_t i = 0; i < 2000; i++) {
        qbs *s = string_of(pattern(i, 20000));
        qbs *t = string_of(pattern(i + 1, 100));
        qbs_free(s);
        if (text(t) != pattern(i + 1, 100))
            bad++;
        qbs_free(t);
    }
    CHECK_INT("2,000 strings made and freed", bad, 0);
    CHECK_INT("after them", damaged(all, lengths), 0);
    qbs_free(large);
    for (qbs *s : all)
        if (s)
            qbs_free(s);
}

void sizes() {
    qbs *s = qbs_new(0, 1);
    CHECK_INT("an empty string", s->len, 0);
    CHECK_INT("an empty string is temporary", s->tmp, 1);
    s = qbs_new(-5, 1);
    CHECK_INT("a length below 0", s->len, 0);
    CHECK_INT("a length below 0: the error", take_error(), 5);
}

} // namespace qbs_test

int32_t qbs_tests() {
    qbs_test::sizes();
    qbs_test::packed_and_moved();
    return libqb_test::finish("qbs");
}
