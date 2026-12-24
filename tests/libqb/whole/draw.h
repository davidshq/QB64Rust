// Tests of DRAW (libqb/internal/c/libqb/src/draw.cpp): sub_draw, called as generated code calls it, on an image of
// 64 by 48 pixels made the destination and the source. Every value was recorded from qb64pe.exe (the parity target,
// 16f629784e) on 2026-12-12, from the same DRAW statements in BASIC: the error each string raised, the point DRAW
// left (POINT(2) and POINT(3) times 1000, POINT(0) and POINT(1)), and a sum of every pixel of the image.

#include "check.h"

#include <string>

namespace draw_test {

using namespace libqb_test;

// One image: its mode (_NEWIMAGE's third argument), what is set before drawing (set_up), up to three DRAW strings
// (an empty one is not drawn) and the error of each, then the point and the pixels they left. An image of mode 0 is
// text, where the point and the pixels are not read.
struct draw_case {
    const char *name;
    int32_t mode;
    int32_t setup;
    const char *draw[3];
    int32_t error[3];
    int64_t x, y;   // POINT(2) and POINT(3), times 1000
    int64_t px, py; // POINT(0) and POINT(1)
    int64_t sum;
};

const draw_case cases[] = {
    {"mode 1", 1, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 30392, 8608, 30, 9, 785088324},
    {"mode 2", 2, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 18392, 11108, 18, 11, 769103183},
    {"mode 7", 7, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 30392, 8608, 30, 9, 925441599},
    {"mode 8", 8, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 18392, 11108, 18, 11, 536547668},
    {"mode 9", 9, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 28678, 9233, 29, 9, 725796583},
    {"mode 10", 10, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 28678, 9233, 29, 9, 345159318},
    {"mode 11", 11, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 32392, 7608, 32, 8, 797189598},
    {"mode 12", 12, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 32392, 7608, 32, 8, 957843893},
    {"mode 13", 13, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 30392, 8608, 30, 9, 925441599},
    {"mode 256", 256, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 32392, 7608, 32, 8, 957843893},
    {"mode 32", 32, 0, {"U5R5D5L5E3F3G3H3", "TA30U8R8E4", "A1U4NM+6,-2"}, {0, 0, 0}, 32392, 7608, 32, 8, 356874821},
    {"text image", 0, 0, {"U5", "", ""}, {5, 0, 0}, 0, 0, 0, 0, 0},
    {"whitespace only", 12, 0, {" ;\011; ", "", ""}, {0, 0, 0}, 32000, 24000, 32, 24, 0},
    {"lowercase", 12, 0, {"u5r5d5l5e2f2g2h2c3bm+3,+3nu4ta45s8a2u3", "", ""}, {0, 0, 0}, 35000, 33000, 35, 33, 818082846},
    {"no numbers", 12, 0, {"URDLEFGH", "", ""}, {0, 0, 0}, 32000, 24000, 32, 24, 136244673},
    {"B prefix", 12, 0, {"BU10R5", "", ""}, {0, 0, 0}, 37000, 14000, 37, 14, 259469600},
    {"N prefix", 12, 0, {"NU10NR10ND10NL10", "", ""}, {0, 0, 0}, 32000, 24000, 32, 24, 588064733},
    {"B and N", 12, 0, {"BNU5R3", "", ""}, {0, 0, 0}, 35000, 24000, 35, 24, 722346480},
    {"prefix forgotten by the next string", 12, 0, {"B", "U5", ""}, {0, 0, 0}, 32000, 19000, 32, 19, 32017000},
    {"semicolons", 12, 0, {"U5;R5; D5", "", ""}, {0, 0, 0}, 37000, 24000, 37, 24, 612710241},
    {"off the image", 12, 0, {"R500U500BM-400,+400L20", "", ""}, {0, 0, 0}, 112000, -76000, 112, -76, 329632888},
    {"start near the corner", 12, 6, {"L10U10R3", "", ""}, {0, 0, 0}, -2000, -5000, -2, -5, 112385787},
    {"M absolute", 12, 0, {"M10,10M50,40", "", ""}, {0, 0, 0}, 50000, 40000, 50, 40, 808441389},
    {"M relative", 12, 0, {"M+10,-5M-3,+4", "", ""}, {0, 0, 0}, 39000, 23000, 39, 23, 629482923},
    {"M sign on y only is absolute", 12, 0, {"M10,+5", "", ""}, {0, 0, 0}, 10000, 5000, 10, 5, 370151494},
    {"M with spaces", 12, 0, {"M +5 , 5", "", ""}, {0, 0, 0}, 37000, 29000, 37, 29, 793767386},
    {"M with B and N", 12, 0, {"BM5,5NM20,20M+2,+2", "", ""}, {0, 0, 0}, 7000, 7000, 7, 7, 393424094},
    {"M scaled and turned", 12, 0, {"S8TA30M+10,+5", "", ""}, {0, 0, 0}, 54321, 22660, 54, 23, 935498559},
    {"M at the end", 12, 0, {"U3M", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 913041946},
    {"M and spaces at the end", 12, 0, {"M  ", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"M no x", 12, 0, {"Mx,5", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"M no comma", 12, 0, {"M5;5", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"M no y", 12, 0, {"M5,", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"M y only a sign", 12, 0, {"M5,-", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"TA", 12, 0, {"TA90U10", "", ""}, {0, 0, 0}, 22000, 24000, 22, 24, 380700783},
    {"TA negative", 12, 0, {"TA-45U10R4", "", ""}, {0, 0, 0}, 41899, 19757, 42, 20, 614439235},
    {"T A with spaces", 12, 0, {"T A 30 U10", "", ""}, {0, 0, 0}, 27000, 15340, 27, 15, 244390149},
    {"TA over 360", 12, 0, {"TA400U9", "", ""}, {0, 0, 0}, 26215, 17106, 26, 17, 690006848},
    {"TA fraction", 12, 0, {"TA.5U20", "", ""}, {0, 0, 0}, 31825, 4001, 32, 4, 241874220},
    {"TA stays for the next string", 12, 0, {"TA60", "U10", "TA0U10"}, {0, 0, 0}, 23340, 9000, 23, 9, 225007590},
    {"T at the end", 12, 0, {"T", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"T not A", 12, 0, {"TB5", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"TA no number", 12, 0, {"TA", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"TA only a sign", 12, 0, {"TA-", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"A", 12, 0, {"A0U6A1U6A2U6A3U6", "", ""}, {0, 0, 0}, 32000, 24000, 32, 24, 519459168},
    {"A with a decimal point", 12, 0, {"A1.0U5", "", ""}, {0, 0, 0}, 27000, 24000, 27, 24, 506541597},
    {"A4", 12, 0, {"A4", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"A negative", 12, 0, {"A-1", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"A no number", 12, 0, {"A", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"A stays for the next string", 13, 0, {"A1", "U7R2", ""}, {0, 0, 0}, 23600, 22333, 24, 22, 858885578},
    {"C", 12, 0, {"C2U5C4R5", "", ""}, {0, 0, 0}, 37000, 19000, 37, 19, 369179214},
    {"C stays for the next string", 12, 0, {"C9", "U5", ""}, {0, 0, 0}, 32000, 19000, 32, 19, 19210200},
    {"C negative", 12, 0, {"C-1U5", "", ""}, {0, 0, 0}, 32000, 19000, 32, 19, 32017000},
    {"C in 32 bits", 32, 0, {"C4294967295U5C4278255360R9", "", ""}, {0, 0, 0}, 41000, 19000, 41, 19, 795418356},
    {"C no number", 12, 0, {"C", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"C fraction", 12, 0, {"C1.5", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"S", 12, 0, {"S8U5S2R5S0D5", "", ""}, {0, 0, 0}, 34500, 14000, 34, 14, 462038861},
    {"S fraction", 12, 0, {"S6.5R7", "", ""}, {0, 0, 0}, 43375, 24000, 43, 24, 653111877},
    {"S stays for the next string", 12, 0, {"S16", "R2", ""}, {0, 0, 0}, 40000, 24000, 40, 24, 906989730},
    {"S no number", 12, 0, {"S", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"S negative", 12, 0, {"S-4", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"P", 12, 0, {"C15R10D10L10U10BF3P3,15U4", "", ""}, {0, 0, 0}, 35000, 23000, 35, 23, 579765102},
    {"P in a view", 12, 1, {"C15R10D10L10U10BF3P3,15U4", "", ""}, {0, 0, 0}, 35000, 23000, 35, 23, 93922944},
    {"P in a window", 12, 2, {"C15R10D10L10U10BF3P3,15U4", "", ""}, {0, 0, 0}, 1778, 255, 35, 23, 579765102},
    {"P in a view and a window", 12, 4, {"C15R10D10L10U10BF3P3,15U4", "", ""}, {0, 0, 0}, 12000, -5250, 35, 23, 93922944},
    {"P no number", 12, 0, {"P", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"P fraction", 12, 0, {"P1.5,3", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"P no comma", 12, 0, {"P3;3", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"P no border", 12, 0, {"P3,", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"P border fraction", 12, 0, {"P3,1.5", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"X at the end", 12, 0, {"X", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"X too short", 12, 0, {"Xab", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"X not a string", 12, 0, {"Xabc", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"= at the end", 12, 0, {"U=", "", ""}, {0, 0, 0}, 32000, 23000, 32, 23, 956157344},
    {"= too short", 12, 0, {"U=ab", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"= unknown type", 12, 0, {"U=abc", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"= after digits", 12, 0, {"U5=abc", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"= after a sign", 12, 0, {"U-=abc", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"fractions", 12, 0, {"U1.5R2.25D.5", "", ""}, {0, 0, 0}, 34250, 23000, 34, 23, 651630401},
    {"point at the end", 12, 0, {"U1.", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"two points", 12, 0, {"U1.2.3", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 956157344},
    {"two minus signs", 12, 0, {"U--5", "", ""}, {0, 0, 0}, 32000, 19000, 32, 19, 32017000},
    {"plus sign", 12, 0, {"U+5", "", ""}, {0, 0, 0}, 32000, 19000, 32, 19, 32017000},
    {"minus and point", 12, 0, {"U-.5R3", "", ""}, {0, 0, 0}, 35000, 24500, 35, 24, 722346480},
    {"only a minus sign", 12, 0, {"U-", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"only a plus sign", 12, 0, {"U+", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"minus after digits", 12, 0, {"U5-3", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 32017000},
    {"plus after digits", 12, 0, {"U5+", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 32017000},
    {"space before a number", 12, 0, {"U 5", "", ""}, {0, 0, 0}, 32000, 19000, 32, 19, 32017000},
    {"space inside a number", 12, 0, {"U1 0", "", ""}, {0, 0, 0}, 32000, 14000, 32, 14, 411015901},
    {"unknown letter", 12, 0, {"Z5", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 0},
    {"error after drawing", 12, 0, {"U10R4Z", "", ""}, {5, 0, 0}, 32000, 24000, 32, 24, 421509228},
    {"view", 12, 1, {"U30R30", "", ""}, {0, 0, 0}, 62000, -6000, 62, -6, 361987059},
    {"view screen", 12, 5, {"U30R30M12,10", "", ""}, {0, 0, 0}, 12000, 10000, 12, 10, 416463574},
    {"window", 12, 2, {"U5R5M0,0", "", ""}, {0, 0, 0}, -16000, 12000, 0, 0, 694063388},
    {"window screen", 12, 3, {"M10,10R20", "", ""}, {0, 0, 0}, 60952, 20426, 30, 10, 623542730},
    {"view and window", 12, 4, {"U5R5NM+3,+3", "", ""}, {0, 0, 0}, 13600, -2250, 37, 19, 62088810},
    {"window in mode 9", 9, 2, {"TA20U6F4", "", ""}, {0, 0, 0}, 1687, 1214, 35, 21, 35652413},
};

// The destination and source before a test's image, and the image.
struct image {
    int32_t dest, source, handle;
};

// A new image of 64 by 48 in `mode`, made the destination and the source.
image new_image(int32_t mode) {
    image i{func__dest(), func__source(), func__newimage(64, 48, mode, 1)};
    sub__dest(i.handle);
    sub__source(i.handle);
    return i;
}

void free_image(const image &i) {
    sub__dest(i.dest);
    sub__source(i.source);
    sub__freeimage(i.handle, 1);
}

// What a case sets before it draws, as generated code calls VIEW, WINDOW and PSET.
void set_up(int32_t setup) {
    switch (setup) {
    case 1: // VIEW (10, 8)-(50, 40)
        qbg_sub_view(10, 8, 50, 40, 0, 0, 1);
        break;
    case 2: // WINDOW (-16, -12)-(16, 12)
        qbg_sub_window(-16, -12, 16, 12, 1);
        break;
    case 3: // WINDOW SCREEN (0, 0)-(128, 96)
        qbg_sub_window(0, 0, 128, 96, 3);
        break;
    case 4: // VIEW (10, 8)-(50, 40): WINDOW (-16, -12)-(16, 12)
        qbg_sub_view(10, 8, 50, 40, 0, 0, 1);
        qbg_sub_window(-16, -12, 16, 12, 1);
        break;
    case 5: // VIEW SCREEN (10, 8)-(50, 40)
        qbg_sub_view(10, 8, 50, 40, 0, 0, 3);
        break;
    case 6: // PSET (5, 5), 2
        sub_pset(5, 5, 2, 2);
        break;
    }
}

// DRAW s, and the error it raised.
int32_t draw(const std::string &s) {
    sub_draw(qbs_new_txt_len(s.data(), (int32_t)s.size()));
    return take_error();
}

// The sum of every pixel of the source image that the recording program printed.
int64_t image_sum() {
    int64_t h = 0;
    for (int32_t y = 0; y < 48; y++)
        for (int32_t x = 0; x < 64; x++)
            h = (h * 31 + point(x, y)) % 1000000007;
    return h;
}

// POINT(2) and POINT(3), times 1000 and rounded as CLNG rounds.
void check_point(const std::string &name, int64_t x, int64_t y) {
    CHECK_INT((name + ": x").c_str(), qbr(func_point(2, 0, 0) * 1000.0), x);
    CHECK_INT((name + ": y").c_str(), qbr(func_point(3, 0, 0) * 1000.0), y);
}

void check_cases() {
    for (const draw_case &c : cases) {
        std::string name = c.name;
        image img = new_image(c.mode);
        set_up(c.setup);
        for (int i = 0; i < 3; i++) {
            if (*c.draw[i])
                CHECK_INT((name + ": error " + std::to_string(i + 1)).c_str(), draw(c.draw[i]), c.error[i]);
        }
        if (c.mode != 0) {
            check_point(name, c.x, c.y);
            CHECK_INT((name + ": POINT(0)").c_str(), func_point(0, 0, 0), c.px);
            CHECK_INT((name + ": POINT(1)").c_str(), func_point(1, 0, 0), c.py);
            CHECK_INT((name + ": pixels").c_str(), image_sum(), c.sum);
        }
        free_image(img);
    }
}

// Where the tests put a variable, a string's descriptor and two strings' text: offsets in DBLOCK (cmem + 1280),
// which this program does not otherwise use.
const uint16_t variable_at = 0x8000;
const uint16_t first_descriptor = 0x8100, second_descriptor = 0x8110;
const uint16_t first_text = 0x8200, second_text = 0x8300;

// What VARPTR$ gives: the type's byte and the offset in DBLOCK.
std::string varptr(uint8_t type, uint16_t offset) {
    return std::string{(char)type, (char)(offset & 255), (char)(offset >> 8)};
}

// "BM30,40" and then `rest` on a new image of mode 12: the error, the point and the pixels.
void check_from_30_40(const std::string &name, const std::string &rest, int32_t error, int64_t x, int64_t y,
                      int64_t sum) {
    image img = new_image(12);
    CHECK_INT((name + ": error").c_str(), draw("BM30,40" + rest), error);
    check_point(name, x, y);
    CHECK_INT((name + ": pixels").c_str(), image_sum(), sum);
    free_image(img);
}

// "R=" + VARPTR$(variable) for a variable of each type: DRAW reads the length from the variable.
template <typename T> void check_variable(const char *name, uint8_t type, T value, int64_t x, int64_t sum) {
    memcpy(&cmem[1280 + variable_at], &value, sizeof(value));
    check_from_30_40(name, "R=" + varptr(type, variable_at), 0, x, 40000, sum);
}

void check_variables() {
    check_variable<int8_t>("_BYTE", 1, -3, 27000, 528924760);
    check_variable<uint8_t>("_UNSIGNED _BYTE", 129, 200, 230000, 631844359);
    check_variable<int16_t>("INTEGER", 2, -4, 26000, 717630578);
    check_variable<uint16_t>("_UNSIGNED INTEGER", 130, 40000, 40030000, 631844359);
    check_variable<float>("SINGLE", 4, 2.5f, 32500, 667758991);
    check_variable<int64_t>("_INTEGER64", 5, -5, 25000, 567510894);
    check_variable<uint64_t>("_UNSIGNED _INTEGER64", 133, 6, 36000, 619281065);
    check_variable<long double>("_FLOAT", 6, 3.25L, 33250, 794116649);
    check_variable<double>("DOUBLE", 8, 1.75, 31750, 667758991);
    check_variable<int32_t>("LONG", 20, -6, 24000, 913800725);
    check_variable<uint32_t>("_UNSIGNED LONG", 148, 9, 39000, 549354750);
    // A string is no length: the error leaves the point where it was, the middle of the image.
    check_from_30_40("STRING", "R=" + varptr(3, first_descriptor), 5, 32000, 24000, 0);
}

// Writes a string variable for "X" + VARPTR$(variable): its text, and its descriptor of length and offset.
void set_string(uint16_t descriptor, uint16_t at, const std::string &s) {
    uint16_t length = (uint16_t)s.size();
    memcpy(&cmem[1280 + at], s.data(), s.size());
    memcpy(&cmem[1280 + descriptor], &length, 2);
    memcpy(&cmem[1280 + descriptor + 2], &at, 2);
}

void check_substrings() {
    std::string first = varptr(3, first_descriptor);
    set_string(first_descriptor, first_text, "U5R5");
    check_from_30_40("X", "X" + first + "D2", 0, 35000, 37000, 171750834);
    set_string(second_descriptor, second_text, "L3X" + first + "L3");
    check_from_30_40("X in X", "X" + varptr(3, second_descriptor) + "D1", 0, 29000, 36000, 470777679);
    check_from_30_40("X cut short", "X" + first.substr(0, 2), 5, 32000, 24000, 0);
    // A string that draws itself: error 6 after 8192 levels, with its line drawn to the right edge.
    set_string(first_descriptor, first_text, "R1X" + first);
    check_from_30_40("X of itself", "X" + first, 6, 32000, 24000, 631844359);
}

// A string longer than 65,535 characters goes on after an X substring, before the 65,536th character and after
// it. QB64Rust's own values (DIVERGENCES-QB64PE.md D-112): qb64pe.exe dropped the "R5" at the end in both: the same
// strings from (10, 10) and (10, 20) on a mode 13 image ended at x = 11 in place of 16 (recorded 2026-12-21).
void check_long_strings() {
    std::string first = varptr(3, first_descriptor);
    set_string(first_descriptor, first_text, "R1");
    std::string fill(70000, ';');
    const std::string strings[] = {"X" + first + fill + "R5", fill + "X" + first + "R5"};
    const char *names[] = {"long string, X first", "long string, X last"};
    for (int i = 0; i < 2; i++) {
        image img = new_image(12);
        CHECK_INT((std::string(names[i]) + ": error").c_str(), draw("BM30,40" + strings[i]), 0);
        check_point(names[i], 36000, 40000);
        free_image(img);
    }
}

// A call made while an error is pending draws nothing and leaves the point.
void check_pending_error() {
    image img = new_image(12);
    error(5);
    sub_draw(qbs_new_txt_len("U5", 2));
    CHECK_INT("pending error: error", take_error(), 5);
    check_point("pending error", 32000, 24000);
    CHECK_INT("pending error: pixels", image_sum(), 0);
    free_image(img);
}

} // namespace draw_test

int32_t draw_tests() {
    using namespace draw_test;
    check_cases();
    check_variables();
    check_substrings();
    check_long_strings();
    check_pending_error();
    return libqb_test::finish("draw");
}
