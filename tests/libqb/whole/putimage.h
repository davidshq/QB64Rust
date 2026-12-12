// Tests of _PUTIMAGE (libqb/internal/c/libqb/src/putimage.cpp): sub__putimage, called as generated code calls it.
// Each case makes a source and a destination image, fills each with a pattern written straight into its memory, and
// runs a few statements: _PUTIMAGE, and words that set it up (_DONTBLEND, _CLEARCOLOR, VIEW, WINDOW, _SETALPHA,
// _COPYIMAGE). Each statement's call is the one the compiler generates for it. Every value was recorded from
// qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, from the same statements in BASIC: the last error the
// statements raised, and sums of the destination's and the source's bytes.

// Not run: a text image's transparent color, a font loaded from a file (FreeType), and some forms of _PUTIMAGE
// between hardware images.

#include "check.h"

#include <string>

namespace putimage_test {

using namespace libqb_test;

// The last error a case's statements raised, as the recording program's ON ERROR handler kept it.
int32_t last_error = 0;

// After each statement: keeps the error it raised, if any.
void note() {
    int32_t e = take_error();
    if (e)
        last_error = e;
}

// One case: the source's and the destination's width, height, mode and pattern, the statements, and what they
// left. An image of mode 0 is text, and its width and height are in characters.
struct pi_case {
    const char *name;
    int32_t src[4];
    int32_t dst[4];
    void (*steps)(int32_t src, int32_t dst);
    int32_t error;
    int64_t dst_sum, src_sum;
};

void steps_0(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_1(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_2(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_3(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_4(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_5(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_6(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_7(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_8(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_9(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_10(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_11(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_12(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_13(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_14(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_15(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_16(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_17(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_18(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_19(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_20(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_21(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_22(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_23(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_24(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_25(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_26(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_27(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_28(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_29(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_30(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_31(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_32(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_33(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_34(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_35(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_36(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_37(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_38(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_39(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_40(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_41(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_42(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_43(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_44(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_45(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_46(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_47(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_48(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_49(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_50(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_51(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_52(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_53(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_54(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_55(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_56(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_57(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_58(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_59(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_60(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_61(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_62(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_63(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_64(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_65(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_66(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_67(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_68(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_69(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_70(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_71(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_72(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_73(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_74(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_75(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_76(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_77(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_78(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_79(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_80(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_81(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_82(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_83(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_84(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_85(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_86(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_87(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_88(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_89(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_90(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_91(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_92(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_93(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_94(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_95(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_96(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_97(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_98(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_99(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_100(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_101(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_102(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_103(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_104(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_105(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_106(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_107(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_108(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_109(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_110(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_111(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_112(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_113(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_114(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_115(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_116(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_117(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_118(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_119(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_120(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_121(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_122(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_123(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_124(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_125(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_126(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_127(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_128(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_129(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_130(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_131(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_132(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_133(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_134(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_135(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_136(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_137(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_138(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_139(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_140(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_141(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_142(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_143(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_144(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_145(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_146(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_147(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_148(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_149(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_150(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_151(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_152(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_153(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_154(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_155(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_156(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_157(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_158(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_159(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_160(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_161(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_162(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_163(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_164(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_165(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_166(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_167(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_168(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_169(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_170(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_171(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_172(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_173(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_174(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_175(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_176(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_177(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_178(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_179(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_180(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(5)),((double)(5)),((double)(20)),((double)(15)),617); // _PUTIMAGE (10, 8), src, dst, (5, 5)-(20, 15)
    note();
}
void steps_181(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(30)),((double)(20)),src,dst,((double)(20)),((double)(15)),((double)(5)),((double)(5)),621); // _PUTIMAGE (10, 8)-(30, 20), src, dst, (20, 15)-(5, 5)
    note();
}
void steps_182(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-10))),((double)((-8))),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, -8), src, dst
    note();
}
void steps_183(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(50)),((double)(40)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (50, 40), src, dst
    note();
}
void steps_184(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(100)),((double)(100)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (100, 100), src, dst
    note();
}
void steps_185(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(0)),((double)(0)),((double)(63)),((double)(47)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),621); // _PUTIMAGE (0, 0)-(63, 47), src, dst, (0, 0)-(3, 3)
    note();
}
void steps_186(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(5)),((double)(5)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (5, 5)-(5, 5), src, dst
    note();
}
void steps_187(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)((-5))),((double)((-5))),((double)(10)),((double)(10)),617); // _PUTIMAGE (10, 8), src, dst, (-5, -5)-(10, 10)
    note();
}
void steps_188(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,((double)(25)),((double)(20)),((double)(40)),((double)(30)),617); // _PUTIMAGE (10, 8), src, dst, (25, 20)-(40, 30)
    note();
}
void steps_189(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_190(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_191(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_192(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(25)),((double)(18)),src,dst,((double)(15)),((double)(10)),((double)(0)),((double)(0)),621); // _PUTIMAGE (10, 8)-(25, 18), src, dst, (15, 10)-(0, 0)
    note();
}
void steps_193(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(20)),((double)(31)),((double)((-11))),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (20, 31)-(-11, 8), src, dst
    note();
}
void steps_194(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(70)),((double)(60)),((double)(39)),((double)(37)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (70, 60)-(39, 37), src, dst
    note();
}
void steps_195(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(30)),((double)(40)),((double)((-20))),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (30, 40)-(-20, 2), src, dst
    note();
}
void steps_196(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(90)),((double)(40)),((double)(40)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (90, 40)-(40, 2), src, dst
    note();
}
void steps_197(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)((-20))),((double)(40)),((double)(40)),src,dst,((double)(31)),((double)(23)),((double)(0)),((double)(0)),621); // _PUTIMAGE (2, -20)-(40, 40), src, dst, (31, 23)-(0, 0)
    note();
}
void steps_198(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(2)),((double)(40)),((double)(40)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (2, 2)-(40, 40), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_199(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(40)),((double)(2)),((double)(2)),src,dst,((double)((-10))),((double)((-10))),((double)(40)),((double)(30)),621); // _PUTIMAGE (40, 40)-(2, 2), src, dst, (-10, -10)-(40, 30)
    note();
}
void steps_200(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_201(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_202(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_203(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_204(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_205(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_206(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_207(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_208(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_209(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_210(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_211(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_212(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_213(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_214(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_215(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_216(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_217(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_218(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_219(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_220(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_221(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_222(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_223(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_224(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_225(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_226(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_227(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_228(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_229(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_230(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_231(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(func__rgba32(4,5,3,128),src,6); // _CLEARCOLOR _RGBA32(4, 5, 3, 128), src
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_232(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_233(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_234(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_235(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_236(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_237(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_238(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_239(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_240(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_241(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_242(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_243(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_244(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_245(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_246(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_247(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_248(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_249(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_250(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_251(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_252(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_253(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_254(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_255(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_256(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_257(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_258(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_259(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_260(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_261(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_262(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_263(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__dontblend(dst,1); // _DONTBLEND dst
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_264(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_265(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_266(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_267(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_268(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_269(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_270(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_271(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(20u,src,6); // _CLEARCOLOR 20, src
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_272(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_273(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(((double)(10)),((double)(8)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (10, 8), src, dst
    note();
}
void steps_274(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(((double)(10)),((double)(8)),((double)(40)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 8)-(40, 30), src, dst
    note();
}
void steps_275(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(((double)(40)),((double)(30)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 30)-(10, 8), src, dst
    note();
}
void steps_276(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(((double)(40)),((double)(8)),((double)(10)),((double)(30)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (40, 8)-(10, 30), src, dst
    note();
}
void steps_277(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(((double)(41)),((double)(31)),((double)(10)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 31)-(10, 8), src, dst
    note();
}
void steps_278(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(((double)(41)),((double)(8)),((double)(10)),((double)(31)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (41, 8)-(10, 31), src, dst
    note();
}
void steps_279(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__clearcolor(7u,src,6); // _CLEARCOLOR 7, src
    note();
    sub__putimage(((double)(10)),((double)(31)),((double)(41)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (10, 31)-(41, 8), src, dst
    note();
}
void steps_280(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(20)),((double)(20)),src,dst,((double)(1)),((double)(1)),((double)(10)),((double)(10)),1919); // _PUTIMAGE STEP(5, 5)-STEP(20, 20), src, dst, STEP(1, 1)-STEP(10, 10)
    note();
}
void steps_281(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,43); // _PUTIMAGE STEP(5, 5), src, dst
    note();
    sub__putimage(((double)(3)),((double)(2)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,43); // _PUTIMAGE STEP(3, 2), src, dst
    note();
}
void steps_282(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,NULL,NULL,NULL,NULL,NULL,9); // _PUTIMAGE (1, 1), src
    note();
}
void steps_283(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,NULL,dst,NULL,NULL,NULL,NULL,33); // _PUTIMAGE (1, 1), , dst
    note();
}
void steps_284(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,NULL,NULL,((double)(0)),((double)(0)),((double)(3)),((double)(3)),576); // _PUTIMAGE , , , (0, 0)-(3, 3)
    note();
}
void steps_285(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,0); // _PUTIMAGE
    note();
}
void steps_286(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),((double)(9)),((double)(9)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),749); // _PUTIMAGE (1, 1)-(9, 9), src, dst, (0, 0)-(3, 3), _SMOOTH
    note();
}
void steps_287(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(dst); // _DEST dst
    note();
    qbg_sub_view(10,8,50,40,NULL,NULL,1); // VIEW (10, 8)-(50, 40)
    note();
    sub__putimage(((double)(2)),((double)(2)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (2, 2), src, dst
    note();
    sub__putimage(((double)(0)),((double)(0)),((double)(60)),((double)(45)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (0, 0)-(60, 45), src, dst
    note();
}
void steps_288(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(dst); // _DEST dst
    note();
    qbg_sub_view(10,8,50,40,NULL,NULL,3); // VIEW SCREEN (10, 8)-(50, 40)
    note();
    sub__putimage(((double)(2)),((double)(2)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (2, 2), src, dst
    note();
}
void steps_289(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(dst); // _DEST dst
    note();
    qbg_sub_window((-16),(-12),16,12,1); // WINDOW (-16, -12)-(16, 12)
    note();
    sub__putimage(((double)((-10))),((double)(10)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, 10), src, dst
    note();
    sub__putimage(((double)((-16))),((double)(12)),((double)(0)),((double)(0)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (-16, 12)-(0, 0), src, dst
    note();
}
void steps_290(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    qbg_sub_window(0,0,64,48,3); // WINDOW SCREEN (0, 0)-(64, 48)
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,((double)(4)),((double)(4)),((double)(30)),((double)(20)),617); // _PUTIMAGE (1, 1), src, dst, (4, 4)-(30, 20)
    note();
}
void steps_291(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    qbg_sub_window((-16),(-12),16,12,1); // WINDOW (-16, -12)-(16, 12)
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,((double)((-10))),((double)(10)),((double)(10)),((double)((-10))),617); // _PUTIMAGE (1, 1), src, dst, (-10, 10)-(10, -10)
    note();
}
void steps_292(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    qbg_sub_view(2,2,30,20,NULL,NULL,1); // VIEW (2, 2)-(30, 20)
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,((double)(0)),((double)(0)),((double)(10)),((double)(10)),617); // _PUTIMAGE (1, 1), src, dst, (0, 0)-(10, 10)
    note();
}
void steps_293(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),NULL,NULL,src,src,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (5, 5), src, src
    note();
}
void steps_294(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(20)),((double)(15)),src,src,((double)(0)),((double)(0)),((double)(10)),((double)(10)),621); // _PUTIMAGE (5, 5)-(20, 15), src, src, (0, 0)-(10, 10)
    note();
}
void steps_295(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,12345,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), 12345, dst
    note();
}
void steps_296(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,(-12345),dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), -12345, dst
    note();
}
void steps_297(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,(-12345),NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, -12345
    note();
}
void steps_298(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__setalpha(100u,NULL,NULL,src,2); // _SETALPHA 100, , src
    note();
    sub__putimage(((double)(3)),((double)(3)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (3, 3), src, dst
    note();
}
void steps_299(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, dst
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_300(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(dst,33,1); // h = _COPYIMAGE(dst, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,h,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, h
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_301(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),((double)(20)),((double)(20)),h,h,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (1, 1)-(20, 20), h, h
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_302(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(NULL,NULL,NULL,NULL,h,h,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , h, h
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,h,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, h
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,h,((double)(0)),((double)(0)),((double)(5)),((double)(5)),617); // _PUTIMAGE (1, 1), h, h, (0, 0)-(5, 5)
    note();
    sub__putimage(NULL,NULL,NULL,NULL,h,h,((double)(0)),((double)(0)),((double)(5)),((double)(5)),616); // _PUTIMAGE , h, h, (0, 0)-(5, 5)
    note();
    sub__putimage(((double)(8)),((double)(8)),((double)(1)),((double)(1)),h,h,((double)(5)),((double)(5)),((double)(0)),((double)(0)),621); // _PUTIMAGE (8, 8)-(1, 1), h, h, (5, 5)-(0, 0)
    note();
    sub__putimage(((double)(1)),((double)(1)),((double)(9)),((double)(9)),h,h,((double)(0)),((double)(0)),((double)(5)),((double)(5)),749); // _PUTIMAGE (1, 1)-(9, 9), h, h, (0, 0)-(5, 5), _SMOOTH
    note();
    sub__putimage(((double)(1)),((double)(1)),((double)(4)),((double)(4)),h,h,NULL,NULL,NULL,NULL,63); // _PUTIMAGE STEP(1, 1)-STEP(4, 4), h, h
    note();
    sub__putimage(NULL,NULL,NULL,NULL,h,h,((double)(0)),((double)(0)),NULL,NULL,104); // _PUTIMAGE , h, h, (0, 0)
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_303(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,0,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, 0
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,1,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, 1
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,2,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, 2
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_304(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,0,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, 0
    note();
}
void steps_305(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,((double)(3)),((double)(3)),NULL,NULL,104); // _PUTIMAGE , src, dst, (3, 3)
    note();
}
void steps_306(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(20)),((double)(20)),src,dst,((double)(1)),((double)(1)),((double)(10)),((double)(10)),1919); // _PUTIMAGE STEP(5, 5)-STEP(20, 20), src, dst, STEP(1, 1)-STEP(10, 10)
    note();
}
void steps_307(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,43); // _PUTIMAGE STEP(5, 5), src, dst
    note();
    sub__putimage(((double)(3)),((double)(2)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,43); // _PUTIMAGE STEP(3, 2), src, dst
    note();
}
void steps_308(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,NULL,NULL,NULL,NULL,NULL,9); // _PUTIMAGE (1, 1), src
    note();
}
void steps_309(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,NULL,dst,NULL,NULL,NULL,NULL,33); // _PUTIMAGE (1, 1), , dst
    note();
}
void steps_310(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,NULL,NULL,((double)(0)),((double)(0)),((double)(3)),((double)(3)),576); // _PUTIMAGE , , , (0, 0)-(3, 3)
    note();
}
void steps_311(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,0); // _PUTIMAGE
    note();
}
void steps_312(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),((double)(9)),((double)(9)),src,dst,((double)(0)),((double)(0)),((double)(3)),((double)(3)),749); // _PUTIMAGE (1, 1)-(9, 9), src, dst, (0, 0)-(3, 3), _SMOOTH
    note();
}
void steps_313(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(dst); // _DEST dst
    note();
    qbg_sub_view(10,8,50,40,NULL,NULL,1); // VIEW (10, 8)-(50, 40)
    note();
    sub__putimage(((double)(2)),((double)(2)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (2, 2), src, dst
    note();
    sub__putimage(((double)(0)),((double)(0)),((double)(60)),((double)(45)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (0, 0)-(60, 45), src, dst
    note();
}
void steps_314(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(dst); // _DEST dst
    note();
    qbg_sub_view(10,8,50,40,NULL,NULL,3); // VIEW SCREEN (10, 8)-(50, 40)
    note();
    sub__putimage(((double)(2)),((double)(2)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (2, 2), src, dst
    note();
}
void steps_315(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(dst); // _DEST dst
    note();
    qbg_sub_window((-16),(-12),16,12,1); // WINDOW (-16, -12)-(16, 12)
    note();
    sub__putimage(((double)((-10))),((double)(10)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-10, 10), src, dst
    note();
    sub__putimage(((double)((-16))),((double)(12)),((double)(0)),((double)(0)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (-16, 12)-(0, 0), src, dst
    note();
}
void steps_316(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    qbg_sub_window(0,0,64,48,3); // WINDOW SCREEN (0, 0)-(64, 48)
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,((double)(4)),((double)(4)),((double)(30)),((double)(20)),617); // _PUTIMAGE (1, 1), src, dst, (4, 4)-(30, 20)
    note();
}
void steps_317(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    qbg_sub_window((-16),(-12),16,12,1); // WINDOW (-16, -12)-(16, 12)
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,((double)((-10))),((double)(10)),((double)(10)),((double)((-10))),617); // _PUTIMAGE (1, 1), src, dst, (-10, 10)-(10, -10)
    note();
}
void steps_318(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    qbg_sub_view(2,2,30,20,NULL,NULL,1); // VIEW (2, 2)-(30, 20)
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,((double)(0)),((double)(0)),((double)(10)),((double)(10)),617); // _PUTIMAGE (1, 1), src, dst, (0, 0)-(10, 10)
    note();
}
void steps_319(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),NULL,NULL,src,src,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (5, 5), src, src
    note();
}
void steps_320(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(5)),((double)(5)),((double)(20)),((double)(15)),src,src,((double)(0)),((double)(0)),((double)(10)),((double)(10)),621); // _PUTIMAGE (5, 5)-(20, 15), src, src, (0, 0)-(10, 10)
    note();
}
void steps_321(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,12345,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), 12345, dst
    note();
}
void steps_322(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,(-12345),dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), -12345, dst
    note();
}
void steps_323(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,(-12345),NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, -12345
    note();
}
void steps_324(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__setalpha(100u,NULL,NULL,src,2); // _SETALPHA 100, , src
    note();
    sub__putimage(((double)(3)),((double)(3)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (3, 3), src, dst
    note();
}
void steps_325(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, dst
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_326(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(dst,33,1); // h = _COPYIMAGE(dst, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,h,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, h
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_327(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),((double)(20)),((double)(20)),h,h,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (1, 1)-(20, 20), h, h
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_328(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(NULL,NULL,NULL,NULL,h,h,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , h, h
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,h,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, h
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,h,((double)(0)),((double)(0)),((double)(5)),((double)(5)),617); // _PUTIMAGE (1, 1), h, h, (0, 0)-(5, 5)
    note();
    sub__putimage(NULL,NULL,NULL,NULL,h,h,((double)(0)),((double)(0)),((double)(5)),((double)(5)),616); // _PUTIMAGE , h, h, (0, 0)-(5, 5)
    note();
    sub__putimage(((double)(8)),((double)(8)),((double)(1)),((double)(1)),h,h,((double)(5)),((double)(5)),((double)(0)),((double)(0)),621); // _PUTIMAGE (8, 8)-(1, 1), h, h, (5, 5)-(0, 0)
    note();
    sub__putimage(((double)(1)),((double)(1)),((double)(9)),((double)(9)),h,h,((double)(0)),((double)(0)),((double)(5)),((double)(5)),749); // _PUTIMAGE (1, 1)-(9, 9), h, h, (0, 0)-(5, 5), _SMOOTH
    note();
    sub__putimage(((double)(1)),((double)(1)),((double)(4)),((double)(4)),h,h,NULL,NULL,NULL,NULL,63); // _PUTIMAGE STEP(1, 1)-STEP(4, 4), h, h
    note();
    sub__putimage(NULL,NULL,NULL,NULL,h,h,((double)(0)),((double)(0)),NULL,NULL,104); // _PUTIMAGE , h, h, (0, 0)
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_329(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    h=func__copyimage(src,33,1); // h = _COPYIMAGE(src, 33)
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,0,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, 0
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,1,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, 1
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,h,2,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), h, 2
    note();
    sub__freeimage(h,1); // _FREEIMAGE h
    note();
}
void steps_330(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,0,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, 0
    note();
}
void steps_331(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,((double)(3)),((double)(3)),NULL,NULL,104); // _PUTIMAGE , src, dst, (3, 3)
    note();
}
void steps_332(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    sub__font(8,NULL,0); // _FONT 8
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, dst
    note();
}
void steps_333(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__dest(src); // _DEST src
    note();
    sub__font(14,NULL,0); // _FONT 14
    note();
    sub__dest(dst); // _DEST dst
    note();
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, dst
    note();
}
void steps_334(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, dst
    note();
}
void steps_335(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, dst
    note();
}
void steps_336(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, dst
    note();
}
void steps_337(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(9)),((double)(4)),((double)(2)),((double)(2)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (9, 4)-(2, 2), src, dst
    note();
}
void steps_338(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)(6)),((double)(2)),((double)(1)),((double)(0)),617); // _PUTIMAGE (2, 1), src, dst, (6, 2)-(1, 0)
    note();
}
void steps_339(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)((-3))),((double)(0)),((double)(5)),((double)(2)),617); // _PUTIMAGE (2, 1), src, dst, (-3, 0)-(5, 2)
    note();
}
void steps_340(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)(4)),((double)(1)),((double)(12)),((double)(6)),617); // _PUTIMAGE (2, 1), src, dst, (4, 1)-(12, 6)
    note();
}
void steps_341(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)(12)),((double)(6)),((double)((-3))),((double)((-2))),617); // _PUTIMAGE (2, 1), src, dst, (12, 6)-(-3, -2)
    note();
}
void steps_342(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)(20)),((double)(20)),((double)(25)),((double)(25)),617); // _PUTIMAGE (2, 1), src, dst, (20, 20)-(25, 25)
    note();
}
void steps_343(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(60)),((double)(40)),((double)(1)),((double)(1)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (60, 40)-(1, 1), src, dst
    note();
}
void steps_344(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, dst
    note();
}
void steps_345(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_346(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (2, 1), src, dst
    note();
}
void steps_347(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),((double)(15)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (2, 1)-(15, 8), src, dst
    note();
}
void steps_348(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)(1)),((double)(1)),((double)(5)),((double)(2)),617); // _PUTIMAGE (2, 1), src, dst, (1, 1)-(5, 2)
    note();
}
void steps_349(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-3))),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-3, 1), src, dst
    note();
}
void steps_350(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_351(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (2, 1), src, dst
    note();
}
void steps_352(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),((double)(15)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (2, 1)-(15, 8), src, dst
    note();
}
void steps_353(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)(1)),((double)(1)),((double)(5)),((double)(2)),617); // _PUTIMAGE (2, 1), src, dst, (1, 1)-(5, 2)
    note();
}
void steps_354(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-3))),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-3, 1), src, dst
    note();
}
void steps_355(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(NULL,NULL,NULL,NULL,src,dst,NULL,NULL,NULL,NULL,40); // _PUTIMAGE , src, dst
    note();
}
void steps_356(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (2, 1), src, dst
    note();
}
void steps_357(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),((double)(15)),((double)(8)),src,dst,NULL,NULL,NULL,NULL,45); // _PUTIMAGE (2, 1)-(15, 8), src, dst
    note();
}
void steps_358(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(2)),((double)(1)),NULL,NULL,src,dst,((double)(1)),((double)(1)),((double)(5)),((double)(2)),617); // _PUTIMAGE (2, 1), src, dst, (1, 1)-(5, 2)
    note();
}
void steps_359(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)((-3))),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (-3, 1), src, dst
    note();
}
void steps_360(int32_t src, int32_t dst) {
    int32_t h = 0;
    (void)h;
    sub__putimage(((double)(1)),((double)(1)),NULL,NULL,src,dst,NULL,NULL,NULL,NULL,41); // _PUTIMAGE (1, 1), src, dst
    note();
}

const pi_case cases[] = {
    {"32 onto 32, whole", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_0, 0, 632752633, 670301609},
    {"32 onto 32, at a point", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_1, 0, 116773041, 670301609},
    {"32 onto 32, stretched", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_2, 0, 515264867, 670301609},
    {"32 onto 32, mirrored both ways", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_3, 0, 651345996, 670301609},
    {"32 onto 32, mirrored left to right", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_4, 0, 761263525, 670301609},
    {"32 onto 32, part of the source", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_5, 0, 315871568, 670301609},
    {"32 onto 32, source reversed", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_6, 0, 449329386, 670301609},
    {"32 onto 32, off the left and top", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_7, 0, 370207604, 670301609},
    {"32 onto 32, off the right and bottom", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_8, 0, 502175906, 670301609},
    {"32 onto 32, far off", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_9, 0, 598653030, 670301609},
    {"32 onto 32, a few pixels stretched to all", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_10, 0, 784293628, 670301609},
    {"32 onto 32, to one pixel", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_11, 0, 598653030, 670301609},
    {"32 onto 32, source off its left and top", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_12, 0, 72984139, 670301609},
    {"32 onto 32, source off its right and bottom", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_13, 0, 540769473, 670301609},
    {"32 onto 32, mirrored at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_14, 0, 213188247, 670301609},
    {"32 onto 32, mirrored left to right at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_15, 0, 31072382, 670301609},
    {"32 onto 32, flipped at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_16, 0, 218719415, 670301609},
    {"32 onto 32, source reversed at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_17, 0, 582024529, 670301609},
    {"32 onto 32, mirrored at its size off the left", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_18, 0, 630879486, 670301609},
    {"32 onto 32, mirrored at its size off the bottom right", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_19, 0, 5350596, 670301609},
    {"32 onto 32, mirrored and stretched off the left", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_20, 0, 789222709, 670301609},
    {"32 onto 32, mirrored and stretched off the right", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_21, 0, 366729492, 670301609},
    {"32 onto 32, flipped and stretched off the top", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_22, 0, 77598707, 670301609},
    {"32 onto 32, stretched from off the source", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_23, 0, 277936384, 670301609},
    {"32 onto 32, mirrored from off the source", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_24, 0, 637203403, 670301609},
    {"13 onto 32, whole", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_25, 0, 61598606, 33173095},
    {"13 onto 32, at a point", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_26, 0, 357142500, 33173095},
    {"13 onto 32, stretched", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_27, 0, 164353865, 33173095},
    {"13 onto 32, mirrored both ways", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_28, 0, 969056374, 33173095},
    {"13 onto 32, mirrored left to right", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_29, 0, 662626742, 33173095},
    {"13 onto 32, part of the source", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_30, 0, 75903049, 33173095},
    {"13 onto 32, source reversed", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_31, 0, 94759267, 33173095},
    {"13 onto 32, off the left and top", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_32, 0, 654053910, 33173095},
    {"13 onto 32, off the right and bottom", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_33, 0, 501816726, 33173095},
    {"13 onto 32, far off", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_34, 0, 598653030, 33173095},
    {"13 onto 32, a few pixels stretched to all", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_35, 0, 385985760, 33173095},
    {"13 onto 32, to one pixel", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_36, 0, 142704504, 33173095},
    {"13 onto 32, source off its left and top", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_37, 0, 637278388, 33173095},
    {"13 onto 32, source off its right and bottom", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_38, 0, 433797658, 33173095},
    {"13 onto 32, mirrored at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_39, 0, 313969600, 33173095},
    {"13 onto 32, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_40, 0, 541251718, 33173095},
    {"13 onto 32, flipped at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_41, 0, 100786094, 33173095},
    {"13 onto 32, source reversed at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_42, 0, 947325144, 33173095},
    {"13 onto 32, mirrored at its size off the left", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_43, 0, 221872520, 33173095},
    {"13 onto 32, mirrored at its size off the bottom right", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_44, 0, 690380451, 33173095},
    {"13 onto 32, mirrored and stretched off the left", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_45, 0, 150253375, 33173095},
    {"13 onto 32, mirrored and stretched off the right", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_46, 0, 513275413, 33173095},
    {"13 onto 32, flipped and stretched off the top", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_47, 0, 99852806, 33173095},
    {"13 onto 32, stretched from off the source", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_48, 0, 202846145, 33173095},
    {"13 onto 32, mirrored from off the source", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_49, 0, 762525278, 33173095},
    {"256 onto 32, whole", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_50, 0, 61598606, 33173095},
    {"256 onto 32, at a point", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_51, 0, 357142500, 33173095},
    {"256 onto 32, stretched", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_52, 0, 164353865, 33173095},
    {"256 onto 32, mirrored both ways", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_53, 0, 969056374, 33173095},
    {"256 onto 32, mirrored left to right", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_54, 0, 662626742, 33173095},
    {"256 onto 32, part of the source", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_55, 0, 75903049, 33173095},
    {"256 onto 32, source reversed", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_56, 0, 94759267, 33173095},
    {"256 onto 32, off the left and top", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_57, 0, 654053910, 33173095},
    {"256 onto 32, off the right and bottom", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_58, 0, 501816726, 33173095},
    {"256 onto 32, far off", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_59, 0, 598653030, 33173095},
    {"256 onto 32, a few pixels stretched to all", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_60, 0, 385985760, 33173095},
    {"256 onto 32, to one pixel", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_61, 0, 142704504, 33173095},
    {"256 onto 32, source off its left and top", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_62, 0, 637278388, 33173095},
    {"256 onto 32, source off its right and bottom", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_63, 0, 433797658, 33173095},
    {"256 onto 32, mirrored at its size", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_64, 0, 313969600, 33173095},
    {"256 onto 32, mirrored left to right at its size", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_65, 0, 541251718, 33173095},
    {"256 onto 32, flipped at its size", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_66, 0, 100786094, 33173095},
    {"256 onto 32, source reversed at its size", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_67, 0, 947325144, 33173095},
    {"256 onto 32, mirrored at its size off the left", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_68, 0, 221872520, 33173095},
    {"256 onto 32, mirrored at its size off the bottom right", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_69, 0, 690380451, 33173095},
    {"256 onto 32, mirrored and stretched off the left", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_70, 0, 150253375, 33173095},
    {"256 onto 32, mirrored and stretched off the right", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_71, 0, 513275413, 33173095},
    {"256 onto 32, flipped and stretched off the top", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_72, 0, 99852806, 33173095},
    {"256 onto 32, stretched from off the source", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_73, 0, 202846145, 33173095},
    {"256 onto 32, mirrored from off the source", {32, 24, 256, 1}, {64, 48, 32, 2}, steps_74, 0, 762525278, 33173095},
    {"13 onto 13, whole", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_75, 0, 255337790, 33173095},
    {"13 onto 13, at a point", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_76, 0, 322225602, 33173095},
    {"13 onto 13, stretched", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_77, 0, 982418748, 33173095},
    {"13 onto 13, mirrored both ways", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_78, 0, 433516980, 33173095},
    {"13 onto 13, mirrored left to right", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_79, 0, 133583998, 33173095},
    {"13 onto 13, part of the source", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_80, 0, 523622942, 33173095},
    {"13 onto 13, source reversed", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_81, 0, 785402644, 33173095},
    {"13 onto 13, off the left and top", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_82, 0, 442485825, 33173095},
    {"13 onto 13, off the right and bottom", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_83, 0, 588648183, 33173095},
    {"13 onto 13, far off", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_84, 0, 588209169, 33173095},
    {"13 onto 13, a few pixels stretched to all", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_85, 0, 820103770, 33173095},
    {"13 onto 13, to one pixel", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_86, 0, 770560556, 33173095},
    {"13 onto 13, source off its left and top", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_87, 0, 145698751, 33173095},
    {"13 onto 13, source off its right and bottom", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_88, 0, 788746261, 33173095},
    {"13 onto 13, mirrored at its size", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_89, 0, 520239868, 33173095},
    {"13 onto 13, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_90, 0, 888192435, 33173095},
    {"13 onto 13, flipped at its size", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_91, 0, 358016662, 33173095},
    {"13 onto 13, source reversed at its size", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_92, 0, 480329125, 33173095},
    {"13 onto 13, mirrored at its size off the left", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_93, 0, 217554983, 33173095},
    {"13 onto 13, mirrored at its size off the bottom right", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_94, 0, 571329308, 33173095},
    {"13 onto 13, mirrored and stretched off the left", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_95, 0, 70212891, 33173095},
    {"13 onto 13, mirrored and stretched off the right", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_96, 0, 69485954, 33173095},
    {"13 onto 13, flipped and stretched off the top", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_97, 0, 372752767, 33173095},
    {"13 onto 13, stretched from off the source", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_98, 0, 116169810, 33173095},
    {"13 onto 13, mirrored from off the source", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_99, 0, 636633611, 33173095},
    {"12 onto 12, whole", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_100, 0, 828779366, 323253792},
    {"12 onto 12, at a point", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_101, 0, 778457957, 323253792},
    {"12 onto 12, stretched", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_102, 0, 742783843, 323253792},
    {"12 onto 12, mirrored both ways", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_103, 0, 163947011, 323253792},
    {"12 onto 12, mirrored left to right", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_104, 0, 205016704, 323253792},
    {"12 onto 12, part of the source", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_105, 0, 351235211, 323253792},
    {"12 onto 12, source reversed", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_106, 0, 553183859, 323253792},
    {"12 onto 12, off the left and top", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_107, 0, 243150403, 323253792},
    {"12 onto 12, off the right and bottom", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_108, 0, 942317384, 323253792},
    {"12 onto 12, far off", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_109, 0, 912026683, 323253792},
    {"12 onto 12, a few pixels stretched to all", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_110, 0, 665439309, 323253792},
    {"12 onto 12, to one pixel", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_111, 0, 537420887, 323253792},
    {"12 onto 12, source off its left and top", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_112, 0, 104218177, 323253792},
    {"12 onto 12, source off its right and bottom", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_113, 0, 665952380, 323253792},
    {"12 onto 12, mirrored at its size", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_114, 0, 898088128, 323253792},
    {"12 onto 12, mirrored left to right at its size", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_115, 0, 254395139, 323253792},
    {"12 onto 12, flipped at its size", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_116, 0, 173641414, 323253792},
    {"12 onto 12, source reversed at its size", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_117, 0, 878543284, 323253792},
    {"12 onto 12, mirrored at its size off the left", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_118, 0, 101708789, 323253792},
    {"12 onto 12, mirrored at its size off the bottom right", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_119, 0, 647269512, 323253792},
    {"12 onto 12, mirrored and stretched off the left", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_120, 0, 660761047, 323253792},
    {"12 onto 12, mirrored and stretched off the right", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_121, 0, 610877880, 323253792},
    {"12 onto 12, flipped and stretched off the top", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_122, 0, 598762131, 323253792},
    {"12 onto 12, stretched from off the source", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_123, 0, 853680333, 323253792},
    {"12 onto 12, mirrored from off the source", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_124, 0, 903341614, 323253792},
    {"1 onto 1, whole", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_125, 0, 734585076, 547976477},
    {"1 onto 1, at a point", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_126, 0, 992558238, 547976477},
    {"1 onto 1, stretched", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_127, 0, 150607092, 547976477},
    {"1 onto 1, mirrored both ways", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_128, 0, 464755471, 547976477},
    {"1 onto 1, mirrored left to right", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_129, 0, 981156655, 547976477},
    {"1 onto 1, part of the source", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_130, 0, 928411939, 547976477},
    {"1 onto 1, source reversed", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_131, 0, 358041850, 547976477},
    {"1 onto 1, off the left and top", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_132, 0, 667988798, 547976477},
    {"1 onto 1, off the right and bottom", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_133, 0, 416057640, 547976477},
    {"1 onto 1, far off", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_134, 0, 540635225, 547976477},
    {"1 onto 1, a few pixels stretched to all", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_135, 0, 288300735, 547976477},
    {"1 onto 1, to one pixel", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_136, 0, 276790135, 547976477},
    {"1 onto 1, source off its left and top", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_137, 0, 39799613, 547976477},
    {"1 onto 1, source off its right and bottom", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_138, 0, 540635225, 547976477},
    {"1 onto 1, mirrored at its size", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_139, 0, 390358236, 547976477},
    {"1 onto 1, mirrored left to right at its size", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_140, 0, 55193635, 547976477},
    {"1 onto 1, flipped at its size", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_141, 0, 470223665, 547976477},
    {"1 onto 1, source reversed at its size", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_142, 0, 120043742, 547976477},
    {"1 onto 1, mirrored at its size off the left", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_143, 0, 817200859, 547976477},
    {"1 onto 1, mirrored at its size off the bottom right", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_144, 0, 750038074, 547976477},
    {"1 onto 1, mirrored and stretched off the left", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_145, 0, 93497966, 547976477},
    {"1 onto 1, mirrored and stretched off the right", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_146, 0, 824021101, 547976477},
    {"1 onto 1, flipped and stretched off the top", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_147, 0, 902400797, 547976477},
    {"1 onto 1, stretched from off the source", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_148, 0, 960495692, 547976477},
    {"1 onto 1, mirrored from off the source", {32, 24, 1, 1}, {64, 48, 1, 2}, steps_149, 0, 710245676, 547976477},
    {"13 onto 256, whole", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_150, 0, 255337790, 33173095},
    {"13 onto 256, at a point", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_151, 0, 322225602, 33173095},
    {"13 onto 256, stretched", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_152, 0, 982418748, 33173095},
    {"13 onto 256, mirrored both ways", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_153, 0, 433516980, 33173095},
    {"13 onto 256, mirrored left to right", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_154, 0, 133583998, 33173095},
    {"13 onto 256, part of the source", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_155, 0, 523622942, 33173095},
    {"13 onto 256, source reversed", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_156, 0, 785402644, 33173095},
    {"13 onto 256, off the left and top", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_157, 0, 442485825, 33173095},
    {"13 onto 256, off the right and bottom", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_158, 0, 588648183, 33173095},
    {"13 onto 256, far off", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_159, 0, 588209169, 33173095},
    {"13 onto 256, a few pixels stretched to all", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_160, 0, 820103770, 33173095},
    {"13 onto 256, to one pixel", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_161, 0, 770560556, 33173095},
    {"13 onto 256, source off its left and top", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_162, 0, 145698751, 33173095},
    {"13 onto 256, source off its right and bottom", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_163, 0, 788746261, 33173095},
    {"13 onto 256, mirrored at its size", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_164, 0, 520239868, 33173095},
    {"13 onto 256, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_165, 0, 888192435, 33173095},
    {"13 onto 256, flipped at its size", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_166, 0, 358016662, 33173095},
    {"13 onto 256, source reversed at its size", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_167, 0, 480329125, 33173095},
    {"13 onto 256, mirrored at its size off the left", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_168, 0, 217554983, 33173095},
    {"13 onto 256, mirrored at its size off the bottom right", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_169, 0, 571329308, 33173095},
    {"13 onto 256, mirrored and stretched off the left", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_170, 0, 70212891, 33173095},
    {"13 onto 256, mirrored and stretched off the right", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_171, 0, 69485954, 33173095},
    {"13 onto 256, flipped and stretched off the top", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_172, 0, 372752767, 33173095},
    {"13 onto 256, stretched from off the source", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_173, 0, 116169810, 33173095},
    {"13 onto 256, mirrored from off the source", {32, 24, 13, 1}, {64, 48, 256, 2}, steps_174, 0, 636633611, 33173095},
    {"12 onto 13, whole", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_175, 0, 828779366, 323253792},
    {"12 onto 13, at a point", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_176, 0, 979020415, 323253792},
    {"12 onto 13, stretched", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_177, 0, 687600873, 323253792},
    {"12 onto 13, mirrored both ways", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_178, 0, 108764041, 323253792},
    {"12 onto 13, mirrored left to right", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_179, 0, 149833734, 323253792},
    {"12 onto 13, part of the source", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_180, 0, 78530741, 323253792},
    {"12 onto 13, source reversed", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_181, 0, 584300108, 323253792},
    {"12 onto 13, off the left and top", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_182, 0, 311981428, 323253792},
    {"12 onto 13, off the right and bottom", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_183, 0, 608744783, 323253792},
    {"12 onto 13, far off", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_184, 0, 588209169, 323253792},
    {"12 onto 13, a few pixels stretched to all", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_185, 0, 665439309, 323253792},
    {"12 onto 13, to one pixel", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_186, 0, 770560556, 323253792},
    {"12 onto 13, source off its left and top", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_187, 0, 16184031, 323253792},
    {"12 onto 13, source off its right and bottom", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_188, 0, 546565712, 323253792},
    {"12 onto 13, mirrored at its size", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_189, 0, 98650579, 323253792},
    {"12 onto 13, mirrored left to right at its size", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_190, 0, 454957597, 323253792},
    {"12 onto 13, flipped at its size", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_191, 0, 374203872, 323253792},
    {"12 onto 13, source reversed at its size", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_192, 0, 605838814, 323253792},
    {"12 onto 13, mirrored at its size off the left", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_193, 0, 882133771, 323253792},
    {"12 onto 13, mirrored at its size off the bottom right", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_194, 0, 593466966, 323253792},
    {"12 onto 13, mirrored and stretched off the left", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_195, 0, 308721418, 323253792},
    {"12 onto 13, mirrored and stretched off the right", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_196, 0, 222234960, 323253792},
    {"12 onto 13, flipped and stretched off the top", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_197, 0, 567123146, 323253792},
    {"12 onto 13, stretched from off the source", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_198, 0, 670276104, 323253792},
    {"12 onto 13, mirrored from off the source", {32, 24, 12, 1}, {64, 48, 13, 2}, steps_199, 0, 25298036, 323253792},
    {"32 onto 32, onto see-through, whole", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_200, 0, 851266196, 670301609},
    {"32 onto 32, onto see-through, at a point", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_201, 0, 982781648, 670301609},
    {"32 onto 32, onto see-through, stretched", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_202, 0, 553207170, 670301609},
    {"32 onto 32, onto see-through, mirrored both ways", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_203, 0, 636323481, 670301609},
    {"32 onto 32, onto see-through, mirrored left to right", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_204, 0, 528082728, 670301609},
    {"32 onto 32, onto see-through, mirrored at its size", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_205, 0, 1527927, 670301609},
    {"32 onto 32, onto see-through, mirrored left to right at its size", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_206, 0, 908138546, 670301609},
    {"32 onto 32, onto see-through, flipped at its size", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_207, 0, 386887428, 670301609},
    {"32 onto 32, _DONTBLEND, whole", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_208, 0, 866613486, 670301609},
    {"32 onto 32, _DONTBLEND, at a point", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_209, 0, 650020034, 670301609},
    {"32 onto 32, _DONTBLEND, stretched", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_210, 0, 735392934, 670301609},
    {"32 onto 32, _DONTBLEND, mirrored both ways", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_211, 0, 709993709, 670301609},
    {"32 onto 32, _DONTBLEND, mirrored left to right", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_212, 0, 814173216, 670301609},
    {"32 onto 32, _DONTBLEND, mirrored at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_213, 0, 296925588, 670301609},
    {"32 onto 32, _DONTBLEND, mirrored left to right at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_214, 0, 648652442, 670301609},
    {"32 onto 32, _DONTBLEND, flipped at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_215, 0, 689179070, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, whole", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_216, 0, 866613486, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, at a point", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_217, 0, 589281652, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, stretched", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_218, 0, 691224306, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, mirrored both ways", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_219, 0, 665825081, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, mirrored left to right", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_220, 0, 770004588, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, mirrored at its size", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_221, 0, 236187206, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, mirrored left to right at its size", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_222, 0, 587914060, 670301609},
    {"32 onto 32, _DONTBLEND onto see-through, flipped at its size", {32, 24, 32, 1}, {64, 48, 32, 3}, steps_223, 0, 628440688, 670301609},
    {"32 onto 32, _CLEARCOLOR, whole", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_224, 0, 632752633, 670301609},
    {"32 onto 32, _CLEARCOLOR, at a point", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_225, 0, 116773041, 670301609},
    {"32 onto 32, _CLEARCOLOR, stretched", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_226, 0, 515264867, 670301609},
    {"32 onto 32, _CLEARCOLOR, mirrored both ways", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_227, 0, 651345996, 670301609},
    {"32 onto 32, _CLEARCOLOR, mirrored left to right", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_228, 0, 761263525, 670301609},
    {"32 onto 32, _CLEARCOLOR, mirrored at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_229, 0, 213188247, 670301609},
    {"32 onto 32, _CLEARCOLOR, mirrored left to right at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_230, 0, 31072382, 670301609},
    {"32 onto 32, _CLEARCOLOR, flipped at its size", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_231, 0, 218719415, 670301609},
    {"13 onto 32, _CLEARCOLOR, whole", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_232, 0, 747898469, 33173095},
    {"13 onto 32, _CLEARCOLOR, at a point", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_233, 0, 279145119, 33173095},
    {"13 onto 32, _CLEARCOLOR, stretched", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_234, 0, 493346824, 33173095},
    {"13 onto 32, _CLEARCOLOR, mirrored both ways", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_235, 0, 687631152, 33173095},
    {"13 onto 32, _CLEARCOLOR, mirrored left to right", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_236, 0, 509367270, 33173095},
    {"13 onto 32, _CLEARCOLOR, mirrored at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_237, 0, 678950301, 33173095},
    {"13 onto 32, _CLEARCOLOR, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_238, 0, 316579686, 33173095},
    {"13 onto 32, _CLEARCOLOR, flipped at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_239, 0, 203523523, 33173095},
    {"13 onto 32, _DONTBLEND, whole", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_240, 0, 61598606, 33173095},
    {"13 onto 32, _DONTBLEND, at a point", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_241, 0, 357142500, 33173095},
    {"13 onto 32, _DONTBLEND, stretched", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_242, 0, 164353865, 33173095},
    {"13 onto 32, _DONTBLEND, mirrored both ways", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_243, 0, 969056374, 33173095},
    {"13 onto 32, _DONTBLEND, mirrored left to right", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_244, 0, 662626742, 33173095},
    {"13 onto 32, _DONTBLEND, mirrored at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_245, 0, 313969600, 33173095},
    {"13 onto 32, _DONTBLEND, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_246, 0, 541251718, 33173095},
    {"13 onto 32, _DONTBLEND, flipped at its size", {32, 24, 13, 1}, {64, 48, 32, 2}, steps_247, 0, 100786094, 33173095},
    {"13 onto 32, onto see-through, whole", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_248, 0, 61598606, 33173095},
    {"13 onto 32, onto see-through, at a point", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_249, 0, 296404118, 33173095},
    {"13 onto 32, onto see-through, stretched", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_250, 0, 120185237, 33173095},
    {"13 onto 32, onto see-through, mirrored both ways", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_251, 0, 924887746, 33173095},
    {"13 onto 32, onto see-through, mirrored left to right", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_252, 0, 618458114, 33173095},
    {"13 onto 32, onto see-through, mirrored at its size", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_253, 0, 253231218, 33173095},
    {"13 onto 32, onto see-through, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_254, 0, 480513336, 33173095},
    {"13 onto 32, onto see-through, flipped at its size", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_255, 0, 40047712, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, whole", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_256, 0, 942351419, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, at a point", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_257, 0, 182583650, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, stretched", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_258, 0, 535686160, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, mirrored both ways", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_259, 0, 444359896, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, mirrored left to right", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_260, 0, 119884153, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, mirrored at its size", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_261, 0, 987956425, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_262, 0, 661724045, 33173095},
    {"13 onto 32, _CLEARCOLOR and _DONTBLEND, flipped at its size", {32, 24, 13, 1}, {64, 48, 32, 3}, steps_263, 0, 1517537, 33173095},
    {"13 onto 13, _CLEARCOLOR, whole", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_264, 0, 595116333, 33173095},
    {"13 onto 13, _CLEARCOLOR, at a point", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_265, 0, 277721771, 33173095},
    {"13 onto 13, _CLEARCOLOR, stretched", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_266, 0, 571688345, 33173095},
    {"13 onto 13, _CLEARCOLOR, mirrored both ways", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_267, 0, 75404008, 33173095},
    {"13 onto 13, _CLEARCOLOR, mirrored left to right", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_268, 0, 327629433, 33173095},
    {"13 onto 13, _CLEARCOLOR, mirrored at its size", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_269, 0, 574303642, 33173095},
    {"13 onto 13, _CLEARCOLOR, mirrored left to right at its size", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_270, 0, 890074629, 33173095},
    {"13 onto 13, _CLEARCOLOR, flipped at its size", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_271, 0, 638806386, 33173095},
    {"12 onto 12, _CLEARCOLOR, whole", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_272, 0, 653495998, 323253792},
    {"12 onto 12, _CLEARCOLOR, at a point", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_273, 0, 602012278, 323253792},
    {"12 onto 12, _CLEARCOLOR, stretched", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_274, 0, 286601236, 323253792},
    {"12 onto 12, _CLEARCOLOR, mirrored both ways", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_275, 0, 337770243, 323253792},
    {"12 onto 12, _CLEARCOLOR, mirrored left to right", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_276, 0, 732974989, 323253792},
    {"12 onto 12, _CLEARCOLOR, mirrored at its size", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_277, 0, 803556113, 323253792},
    {"12 onto 12, _CLEARCOLOR, mirrored left to right at its size", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_278, 0, 281172169, 323253792},
    {"12 onto 12, _CLEARCOLOR, flipped at its size", {32, 24, 12, 1}, {64, 48, 12, 2}, steps_279, 0, 942247361, 323253792},
    {"32 STEP", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_280, 0, 318085549, 670301609},
    {"32 STEP twice", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_281, 0, 865958003, 670301609},
    {"32 no destination", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_282, 0, 244873890, 670301609},
    {"32 no source", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_283, 0, 244873890, 670301609},
    {"32 only the source's corners", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_284, 0, 784293628, 670301609},
    {"32 nothing", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_285, 0, 632752633, 670301609},
    {"32 _SMOOTH", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_286, 0, 867906960, 670301609},
    {"32 view on the destination", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_287, 0, 244552665, 670301609},
    {"32 view screen on the destination", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_288, 0, 873388126, 670301609},
    {"32 window on the destination", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_289, 0, 89513842, 670301609},
    {"32 window on the source", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_290, 0, 905623381, 670301609},
    {"32 window on the source, both corners", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_291, 0, 912693610, 670301609},
    {"32 view on the source", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_292, 0, 546165807, 670301609},
    {"32 onto itself", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_293, 0, 598653030, 670301609},
    {"32 onto itself stretched", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_294, 5, 598653030, 670301609},
    {"32 from a screen page that is not there", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_295, 0, 63696384, 670301609},
    {"32 from a handle that is not there", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_296, 258, 598653030, 670301609},
    {"32 onto a handle that is not there", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_297, 258, 598653030, 670301609},
    {"32 _SETALPHA first", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_298, 0, 3983190, 51407161},
    {"32 from a hardware image", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_299, 258, 598653030, 670301609},
    {"32 onto a hardware image", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_300, 258, 598653030, 670301609},
    {"32 hardware onto hardware", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_301, 0, 598653030, 670301609},
    {"32 hardware, every form", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_302, 5, 598653030, 670301609},
    {"32 hardware onto the screen", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_303, 5, 598653030, 670301609},
    {"32 onto screen page 0", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_304, 5, 598653030, 670301609},
    {"32 only the source's first corner", {32, 24, 32, 1}, {64, 48, 32, 2}, steps_305, 5, 598653030, 670301609},
    {"13 STEP", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_306, 0, 666019349, 33173095},
    {"13 STEP twice", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_307, 0, 331415087, 33173095},
    {"13 no destination", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_308, 0, 472366913, 33173095},
    {"13 no source", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_309, 0, 472366913, 33173095},
    {"13 only the source's corners", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_310, 0, 820103770, 33173095},
    {"13 nothing", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_311, 0, 255337790, 33173095},
    {"13 _SMOOTH", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_312, 0, 156181702, 33173095},
    {"13 view on the destination", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_313, 0, 500738462, 33173095},
    {"13 view screen on the destination", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_314, 0, 658856164, 33173095},
    {"13 window on the destination", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_315, 0, 152607781, 33173095},
    {"13 window on the source", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_316, 0, 622484446, 33173095},
    {"13 window on the source, both corners", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_317, 0, 477215925, 33173095},
    {"13 view on the source", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_318, 0, 757795326, 33173095},
    {"13 onto itself", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_319, 0, 588209169, 33173095},
    {"13 onto itself stretched", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_320, 5, 588209169, 33173095},
    {"13 from a screen page that is not there", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_321, 0, 285635793, 33173095},
    {"13 from a handle that is not there", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_322, 258, 588209169, 33173095},
    {"13 onto a handle that is not there", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_323, 258, 588209169, 33173095},
    {"13 _SETALPHA first", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_324, 5, 903955851, 33173095},
    {"13 from a hardware image", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_325, 258, 588209169, 33173095},
    {"13 onto a hardware image", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_326, 258, 588209169, 33173095},
    {"13 hardware onto hardware", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_327, 258, 588209169, 33173095},
    {"13 hardware, every form", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_328, 258, 588209169, 33173095},
    {"13 hardware onto the screen", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_329, 258, 588209169, 33173095},
    {"13 onto screen page 0", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_330, 5, 588209169, 33173095},
    {"13 only the source's first corner", {32, 24, 13, 1}, {64, 48, 13, 2}, steps_331, 5, 588209169, 33173095},
    {"text with a font 8 high onto 32", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_332, 0, 924560434, 720928040},
    {"text with a font 14 high onto 32", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_333, 0, 860386731, 720928040},
    {"text onto 1", {8, 3, 0, 1}, {64, 48, 1, 2}, steps_334, 5, 540635225, 720928040},
    {"text onto 2", {8, 3, 0, 1}, {64, 48, 2, 2}, steps_335, 5, 783028038, 720928040},
    {"text onto 12", {8, 3, 0, 1}, {64, 48, 12, 2}, steps_336, 0, 823256931, 720928040},
    {"text onto text, mirrored", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_337, 0, 321988151, 720928040},
    {"text onto text, source reversed", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_338, 0, 904912041, 720928040},
    {"text onto text, source off its left", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_339, 0, 225771205, 720928040},
    {"text onto text, source off its right", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_340, 0, 286439557, 720928040},
    {"text onto text, reversed off both sides", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_341, 0, 867280401, 720928040},
    {"text onto text, entirely off the source", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_342, 0, 572669770, 720928040},
    {"text onto 32, mirrored", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_343, 5, 598653030, 720928040},
    {"32 onto 13", {32, 24, 32, 1}, {64, 48, 13, 2}, steps_344, 5, 588209169, 670301609},
    {"text onto 0, whole", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_345, 0, 979918445, 720928040},
    {"text onto 0, at a point", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_346, 0, 998916131, 720928040},
    {"text onto 0, stretched", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_347, 5, 572669770, 720928040},
    {"text onto 0, part of the source", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_348, 0, 966392764, 720928040},
    {"text onto 0, off the left", {8, 3, 0, 1}, {20, 10, 0, 2}, steps_349, 0, 264868455, 720928040},
    {"text onto 32, whole", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_350, 0, 954235798, 720928040},
    {"text onto 32, at a point", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_351, 0, 616947258, 720928040},
    {"text onto 32, stretched", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_352, 5, 598653030, 720928040},
    {"text onto 32, part of the source", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_353, 0, 83261661, 720928040},
    {"text onto 32, off the left", {8, 3, 0, 1}, {64, 48, 32, 2}, steps_354, 0, 850411885, 720928040},
    {"text onto 13, whole", {8, 3, 0, 1}, {64, 48, 13, 2}, steps_355, 0, 589845458, 720928040},
    {"text onto 13, at a point", {8, 3, 0, 1}, {64, 48, 13, 2}, steps_356, 0, 63458698, 720928040},
    {"text onto 13, stretched", {8, 3, 0, 1}, {64, 48, 13, 2}, steps_357, 5, 588209169, 720928040},
    {"text onto 13, part of the source", {8, 3, 0, 1}, {64, 48, 13, 2}, steps_358, 0, 199660503, 720928040},
    {"text onto 13, off the left", {8, 3, 0, 1}, {64, 48, 13, 2}, steps_359, 0, 644022794, 720928040},
    {"32 onto text", {32, 24, 32, 1}, {20, 10, 0, 2}, steps_360, 5, 572669770, 670301609},
};

// The image of a handle, as _MEMIMAGE finds it.
img_struct *image_of(int32_t handle) {
    return &img[-handle];
}

// A new image filled with pattern `which`, written straight into its memory as the recording program writes it.
int32_t patterned(const int32_t (&spec)[4]) {
    int32_t w = spec[0], h = spec[1], mode = spec[2], which = spec[3];
    int32_t handle = func__newimage(w, h, mode, 1);
    img_struct *im = image_of(handle);
    uint32_t mask = mode == 12 ? 15 : mode == 1 ? 3 : mode == 2 ? 1 : 255;
    for (int32_t i = 0; i < w * h; i++) {
        uint32_t x = i % w, y = i / w;
        if (mode == 32) {
            uint32_t r, g, b, a;
            if (which == 1) {
                r = (x * 4) & 255;
                g = (y * 5) & 255;
                b = ((x + y) * 3) & 255;
                const uint32_t alphas[4] = {0, 128, 255, 127};
                a = alphas[(x + y) % 4];
            } else {
                r = 200 - x;
                g = 100 + y;
                b = 50;
                a = which == 3 ? (x * 4) & 255 : 255;
            }
            im->offset32[i] = (a << 24) | (r << 16) | (g << 8) | b;
        } else if (mode == 0) {
            im->offset[i * 2] = which == 1 ? 65 + i % 26 : 46;
            im->offset[i * 2 + 1] = which == 1 ? (i * 7) & 255 : 7;
        } else {
            im->offset[i] = (which == 1 ? x * 7 + y * 13 : x * 3 + y * 5 + 1) & mask;
        }
    }
    return handle;
}

// The sum of an image's bytes that the recording program printed.
int64_t image_sum(int32_t handle) {
    img_struct *im = image_of(handle);
    const uint8_t *p = (const uint8_t *)im->offset;
    int64_t size = (int64_t)im->bytes_per_pixel * im->width * im->height, s = 0;
    for (int64_t i = 0; i < size; i++)
        s = (s * 31 + p[i]) % 1000000007;
    return s;
}

void check_cases() {
    for (const pi_case &c : cases) {
        std::string name = c.name;
        int32_t dest = func__dest(), source = func__source();
        int32_t src = patterned(c.src), dst = patterned(c.dst);
        sub__source(src);
        sub__dest(dst);
        last_error = 0;
        c.steps(src, dst);
        CHECK_INT((name + ": error").c_str(), last_error, c.error);
        CHECK_INT((name + ": destination").c_str(), image_sum(dst), c.dst_sum);
        CHECK_INT((name + ": source").c_str(), image_sum(src), c.src_sum);
        sub__dest(dest);
        sub__source(source);
        sub__freeimage(src, 1);
        sub__freeimage(dst, 1);
    }
}

// A call made while an error is pending draws as one made without it, and leaves the error: sub__putimage does not
// test for one, unlike most of libqb's statements.
void check_pending_error() {
    int32_t dest = func__dest(), source = func__source();
    int32_t src = patterned({8, 8, 32, 1}), dst = patterned({8, 8, 32, 2});
    sub__putimage(0, 0, 0, 0, src, dst, 0, 0, 0, 0, 40);
    CHECK_INT("without an error: error", take_error(), 0);
    int64_t drawn = image_sum(dst);
    sub__freeimage(dst, 1);
    dst = patterned({8, 8, 32, 2});
    error(5);
    sub__putimage(0, 0, 0, 0, src, dst, 0, 0, 0, 0, 40);
    CHECK_INT("pending error: error", take_error(), 5);
    CHECK_INT("pending error: destination", image_sum(dst), drawn);
    sub__dest(dest);
    sub__source(source);
    sub__freeimage(src, 1);
    sub__freeimage(dst, 1);
}

} // namespace putimage_test

int32_t putimage_tests() {
    using namespace putimage_test;
    check_cases();
    check_pending_error();
    return libqb_test::finish("putimage");
}
