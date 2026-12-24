// Tests of the string functions (libqb/internal/c/libqb/src/string_functions.cpp): SPACE$, STRING$, INSTR,
// _INSTRREV, MID$ as a function and as a statement, LSET, RSET, LTRIM$, RTRIM$, _TRIM$, _STRCMP and _STRICMP, called
// as generated code calls them. The values follow from the code's own rules and were confirmed by a run before its
// static variables became locals.

#include "check.h"

#include <string>

void sub_mid(qbs *dest, int32_t start, int32_t l, qbs *src, int32_t passed);
qbs *func_mid(qbs *str, int32_t start, int32_t l, int32_t passed);
int32_t func_instr(int32_t start, qbs *str, qbs *substr, int32_t passed);

namespace string_functions_test {
using namespace libqb_test;

inline qbs *lit(const char *s) {
    return qbs_new_txt(s);
}

void filled() {
    CHECK_TEXT("SPACE$(3)", text(func_space(3)), "   ");
    CHECK_TEXT("SPACE$(0)", text(func_space(0)), "");
    CHECK_TEXT("SPACE$(-1)", text(func_space(-1)), "");
    CHECK_TEXT("STRING$(4, 42)", text(func_string(4, 42)), "****");
    CHECK_TEXT("STRING$(2, 321)", text(func_string(2, 321)), "AA");
    CHECK_TEXT("STRING$(-4, 42)", text(func_string(-4, 42)), "");
}

void instr() {
    CHECK_INT("INSTR: found", func_instr(0, lit("hello hello"), lit("lo"), 0), 4);
    CHECK_INT("INSTR: the second", func_instr(5, lit("hello hello"), lit("lo"), 1), 10);
    CHECK_INT("INSTR: the first letter alone", func_instr(0, lit("aab"), lit("ab"), 0), 2);
    CHECK_INT("INSTR: not found", func_instr(0, lit("hello"), lit("z"), 0), 0);
    CHECK_INT("INSTR: cut off at the end", func_instr(0, lit("abcab"), lit("abd"), 0), 0);
    CHECK_INT("INSTR: the last letter starts it", func_instr(0, lit("xxa"), lit("ab"), 0), 0);
    CHECK_INT("INSTR: an empty string to search", func_instr(0, lit(""), lit("a"), 0), 0);
    CHECK_INT("INSTR: nothing searched for", func_instr(2, lit("abc"), lit(""), 1), 2);
    CHECK_INT("INSTR: nothing searched for from 0", func_instr(0, lit("abc"), lit(""), 1), 0);
    CHECK_INT("INSTR: from -3", func_instr(-3, lit("abc"), lit("a"), 1), 1);
    CHECK_INT("INSTR: from past the end", func_instr(9, lit("abc"), lit("a"), 1), 0);
    CHECK_INT("INSTR: longer than what is left", func_instr(3, lit("abc"), lit("cd"), 1), 0);
    CHECK_INT("INSTR: past two partial matches", func_instr(0, lit("abxabyabc"), lit("abc"), 0), 7);
    CHECK_INT("INSTR: the last place it fits", func_instr(0, lit("aaab"), lit("ab"), 0), 3);
    CHECK_INT("_INSTRREV: the last", func__instrrev(0, lit("hello hello"), lit("lo"), 0), 10);
    CHECK_INT("_INSTRREV: from 9", func__instrrev(9, lit("hello hello"), lit("lo"), 1), 4);
    CHECK_INT("_INSTRREV: not found", func__instrrev(0, lit("hello"), lit("z"), 0), 0);
    CHECK_INT("_INSTRREV: equal strings", func__instrrev(0, lit("abc"), lit("abc"), 0), 1);
}

void mid_function() {
    qbs *s = string_of("abcdef");
    CHECK_TEXT("MID$(s, 2, 3)", text(func_mid(s, 2, 3, 1)), "bcd");
    CHECK_TEXT("MID$(s, 4)", text(func_mid(s, 4, 0, 0)), "def");
    CHECK_TEXT("MID$(s, 5, 9)", text(func_mid(s, 5, 9, 1)), "ef");
    CHECK_TEXT("MID$(s, 0, 3)", text(func_mid(s, 0, 3, 1)), "ab");
    CHECK_TEXT("MID$(s, -1)", text(func_mid(s, -1, 0, 0)), "abcdef");
    CHECK_TEXT("MID$(s, 7, 1)", text(func_mid(s, 7, 1, 1)), "");
    CHECK_TEXT("MID$(s, 9)", text(func_mid(s, 9, 0, 0)), "");
    CHECK_TEXT("MID$ of a temporary string", text(func_mid(func_string(6, 66), 2, 2, 1)), "BB");
    CHECK_TEXT("MID$ of a literal", text(func_mid(lit("abcdef"), 3, 2, 1)), "cd");
    qbs_free(s);
}

void mid_statement() {
    struct Case {
        const char *name;
        int32_t start, l;
        const char *src;
        int32_t passed;
        const char *want;
    };
    const Case cases[] = {
        {"MID$(s, 2) = xy", 2, 0, "xy", 0, "axydef"},      {"MID$(s, 2, 1) = xy", 2, 1, "xy", 1, "axcdef"},
        {"MID$(s, 5) = xyz", 5, 0, "xyz", 0, "abcdxy"},    {"MID$(s, -1) = wxyz", -1, 0, "wxyz", 0, "yzcdef"},
        {"MID$(s, 0, 2) = wxyz", 0, 2, "wxyz", 1, "xbcdef"}, {"MID$(s, 7) = x", 7, 0, "x", 0, "abcdef"},
        {"MID$(s, 2, 0) = x", 2, 0, "x", 1, "abcdef"},     {"MID$(s, 2, 4) = x", 2, 4, "x", 1, "axcdef"},
        {"MID$(s, -3, 9) = xy", -3, 9, "xy", 1, "abcdef"},
    };
    for (const Case &c : cases) {
        qbs *s = string_of("abcdef");
        sub_mid(s, c.start, c.l, lit(c.src), c.passed);
        CHECK_TEXT(c.name, text(s), c.want);
        qbs_free(s);
    }
    qbs *s = string_of("abcdef");
    sub_mid(s, 3, 0, s, 0);
    CHECK_TEXT("MID$(s, 3) = s", text(s), "ababcd");
    new_error = 5;
    sub_mid(s, 1, 0, lit("z"), 0);
    take_error();
    CHECK_TEXT("MID$ with an error pending", text(s), "ababcd");
    qbs_free(s);
}

// Each trim of a literal (copied), a temporary string (trimmed in place) and a variable (copied, itself unchanged).
void trims() {
    struct Case {
        const char *s, *ltrim, *rtrim;
    };
    const Case cases[] = {
        {"", "", ""},          {" ", "", ""},           {"   ", "", ""},      {"a", "a", "a"},
        {" a", "a", " a"},     {"a ", "a ", "a"},       {"  a b  ", "a b  ", "  a b"},
        {"\t a \t", "\t a \t", "\t a \t"},
    };
    for (const Case &c : cases) {
        std::string name = quoted(c.s);
        qbs *variable = string_of(c.s);
        CHECK_TEXT(("LTRIM$ of the literal " + name).c_str(), text(qbs_ltrim(lit(c.s))), c.ltrim);
        CHECK_TEXT(("RTRIM$ of the literal " + name).c_str(), text(qbs_rtrim(lit(c.s))), c.rtrim);
        CHECK_TEXT(("LTRIM$ of a temporary " + name).c_str(), text(qbs_ltrim(qbs_add(variable, lit("")))), c.ltrim);
        CHECK_TEXT(("RTRIM$ of a temporary " + name).c_str(), text(qbs_rtrim(qbs_add(variable, lit("")))), c.rtrim);
        CHECK_TEXT(("LTRIM$ of a variable " + name).c_str(), text(qbs_ltrim(variable)), c.ltrim);
        CHECK_TEXT(("RTRIM$ of a variable " + name).c_str(), text(qbs_rtrim(variable)), c.rtrim);
        CHECK_TEXT(("the variable after the trims " + name).c_str(), text(variable), c.s);
        qbs_free(variable);
    }
}

void others() {
    qbs *s = string_of("abcdef");
    sub_lset(s, lit("xy"));
    CHECK_TEXT("LSET", text(s), "xy    ");
    sub_rset(s, lit("xy"));
    CHECK_TEXT("RSET", text(s), "    xy");
    sub_rset(s, lit("12345678"));
    CHECK_TEXT("RSET of a longer string", text(s), "123456");
    sub_lset(s, lit("87654321"));
    CHECK_TEXT("LSET of a longer string", text(s), "876543");
    qbs_free(s);
    CHECK_TEXT("LTRIM$", text(qbs_ltrim(lit("  a b  "))), "a b  ");
    CHECK_TEXT("RTRIM$", text(qbs_rtrim(lit("  a b  "))), "  a b");
    CHECK_TEXT("_TRIM$", text(qbs__trim(lit("  a b  "))), "a b");
    CHECK_TEXT("_TRIM$ of spaces", text(qbs__trim(func_space(5))), "");
    CHECK_INT("_STRCMP: less", func__str_compare(lit("abc"), lit("abd")), -1);
    CHECK_INT("_STRCMP: a longer one", func__str_compare(lit("abcd"), lit("abc")), 1);
    CHECK_INT("_STRCMP: case counts", func__str_compare(lit("A"), lit("a")), -1);
    CHECK_INT("_STRICMP: case does not", func__str_nc_compare(lit("ABC"), lit("abc")), 0);
    CHECK_INT("_STRICMP: less", func__str_nc_compare(lit("ABC"), lit("abd")), -1);
}

} // namespace string_functions_test

int32_t string_functions_tests() {
    string_functions_test::filled();
    string_functions_test::instr();
    string_functions_test::mid_function();
    string_functions_test::mid_statement();
    string_functions_test::trims();
    string_functions_test::others();
    return libqb_test::finish("string_functions");
}
