// Tests of the functions still in libqb.cpp (libqb/internal/c/libqb.cpp), called as generated code calls them: memory,
// RND, line clipping, CALL INTERRUPT, INP and WAIT, TAB and SPC, PMAP, SCREEN(), BSAVE and BLOAD, the functions on
// files (LOF, EOF, SEEK, LOC, INPUT$, LINE INPUT, LOCK), SLEEP, CHAIN's screen state, the KEY line, PALETTE USING,
// STICK and STRIG, and _MEMIMAGE. Every value was recorded from libqb itself on 2026-12-19, before its static variables
// became locals, and read against the code.

#include "check.h"

#include "datetime.h"
#include "font.h"
#include "game_controller.h"
#include "gfs.h"
#include "graphics.h"
#include "key-events.h"
#include "keyboard.h"

#include <atomic>
#include <cstdio>
#include <cstring>
#include <string>
#include <thread>

int32 convert_unicode(int32 src_fmt, void *src_buf, int32 src_size, int32 dest_fmt, void *dest_buf);
void chain_savescreenstate(int32 i);
void chain_restorescreenstate(int32 i);
void sub_seek(int32 i, int64 pos);
void qbg_sub_window(float x1, float y1, float x2, float y2, int32 passed);
void sub_paletteusing(void *element, int32 bits);
void swap_paldata_BGRA_with_RGBA();
void sub_unlock(int32 i, int64 start, int64 end, int32 passed);
extern uint32 paldata[256];
extern int32 lineclip_draw, lineclip_x1, lineclip_y1, lineclip_x2, lineclip_y2, lineclip_skippixels;
extern uint32 rnd_seed;
extern uint8 *defseg;
extern std::atomic<int32> sleep_break;
extern int32 lprint_image, lprint_buffered;
extern int32 tab_spc_cr_size, tab_fileno, tab_LPRINT;
extern uint32 display_page_index, write_page_index;

namespace libqb_core_test {
using namespace libqb_test;

inline const char *file_name() {
    return "libqb_core_test.dat";
}

// The file INPUT$ reads as the standard input.
inline const char *stdin_name() {
    return "libqb_core_stdin.txt";
}

inline qbs *lit(const std::string &s) {
    return qbs_new_txt_len(s.data(), (int32_t)s.size());
}

// A call's text with the error it left as "!<number>" after it, control characters as <number>.
inline std::string shown(const std::string &t) {
    std::string s;
    for (unsigned char c : t)
        if (c < 32 || c > 126)
            s += "<" + std::to_string(c) + ">";
        else
            s += (char)c;
    int32_t e = take_error();
    return e ? s + "!" + std::to_string(e) : s;
}
inline std::string shown(qbs *q) {
    return shown(text(q));
}
inline std::string shown(double v) {
    char b[40];
    snprintf(b, sizeof b, "%.9g", v);
    return shown(std::string(b));
}

// A hash (FNV-1a) of n bytes.
inline uint32_t fnv(const void *p, int64_t n) {
    uint32_t h = 2166136261u;
    for (int64_t k = 0; k < n; k++) {
        h ^= ((const uint8_t *)p)[k];
        h *= 16777619u;
    }
    return h;
}

// Row y (from 1) of a text page, without trailing spaces.
inline std::string row(const img_struct *im, int y) {
    std::string s;
    for (int x = 0; x < im->width; x++)
        s += (char)im->offset[((y - 1) * im->width + x) * 2];
    while (!s.empty() && s.back() == ' ')
        s.pop_back();
    return s;
}

void write_file(const std::string &bytes) {
    FILE *f = fopen(file_name(), "wb");
    fwrite(bytes.data(), 1, bytes.size(), f);
    fclose(f);
}

// OPEN as generated code calls it: 1 RANDOM, 2 BINARY, 3 INPUT, 4 OUTPUT.
void open_file(int32_t number, int32_t mode, int32_t record_length = 0) {
    sub_open(qbs_new_txt(file_name()), mode, 0, 0, number, record_length, record_length ? 1 : 0);
}

void numbers() {
    CHECK_INT("build_int64", build_int64(0xFFFFFFFE, 5), -8589934587LL);
    CHECK_INT("build_uint64", build_uint64(1, 2) == 4294967298ULL, 1);
    uint32 wide[8];
    uint16 narrow[8];
    char cp437[] = {'A', (char)0xE1, 'b'};
    CHECK_INT("CP437 to UTF-32: bytes", convert_unicode(1, cp437, 3, 32, wide), 12);
    CHECK_INT("CP437 to UTF-32: the second", wide[1], 0xDF);
    CHECK_INT("CP437 to UTF-32: the end", wide[3], 0);
    CHECK_INT("UTF-32 to UTF-16, an odd byte cut", convert_unicode(32, wide, 13, 16, narrow), 6);
    CHECK_INT("UTF-32 to UTF-16: the third", narrow[2], 'b');
    CHECK_INT("UTF-16 to UTF-32", convert_unicode(16, narrow, 6, 32, wide), 12);
    CHECK_INT("nothing to convert", convert_unicode(1, cp437, 0, 32, wide), 0);
    paldata[0] = 0x11223344;
    paldata[255] = 0xFF010203;
    swap_paldata_BGRA_with_RGBA();
    CHECK_INT("the first color swapped", paldata[0], 0x11443322);
    CHECK_INT("the last color swapped", paldata[255], 0xFF030201);
}

void random_numbers() {
    rnd_seed = 327680;
    CHECK_TEXT("RND", shown(func_rnd(0, 0)), "0.705547512");
    CHECK_TEXT("RND again", shown(func_rnd(1, 1)), "0.53342402");
    CHECK_TEXT("RND(0)", shown(func_rnd(0, 1)), "0.53342402");
    CHECK_TEXT("RND(-1)", shown(func_rnd(-1, 1)), "0.22400701");
    CHECK_TEXT("RND after it", shown(func_rnd(0, 0)), "0.0358458161");
    sub_randomize(42, 1);
    CHECK_INT("RANDOMIZE 42", rnd_seed, 4212017);
    sub_randomize(42, 3);
    CHECK_INT("RANDOMIZE USING 42", rnd_seed, 4211968);
    sub_randomize(-1.5, 3);
    CHECK_INT("RANDOMIZE USING -1.5", rnd_seed, 12580864);
    new_error = 5;
    CHECK_TEXT("RND with an error pending", shown(func_rnd(0, 0)), "0!5");
}

void conventional_memory() {
    uint8 *a = cmem_dynamic_malloc(100), *b = cmem_dynamic_malloc(16), *c = cmem_dynamic_malloc(40);
    CHECK_INT("blocks go down in 16s", a - b, 16);
    CHECK_INT("and the next", b - c, 48);
    cmem_dynamic_free(b);
    uint8 *d = cmem_dynamic_malloc(10);
    CHECK_INT("a gap is used again", d == b, 1);
    uint8 *top = cmem_dynamic_malloc(0);
    CHECK_INT("an empty block is the top", top - cmem, 655360);
    cmem_dynamic_free(top);
    cmem_dynamic_free(cmem + 5);
    cmem_dynamic_free(a);
    uint8 *e = cmem_dynamic_malloc(112);
    CHECK_INT("the first gap is used", e == a, 1);
    uint8 *f = cmem_dynamic_malloc(200);
    CHECK_INT("too large for a gap: below", c - f, 208);
    cmem_dynamic_free(c);
    cmem_dynamic_free(d);
    cmem_dynamic_free(e);
    cmem_dynamic_free(f);
    cmem_dynamic_free(NULL);
    uint8 *g = cmem_dynamic_malloc(112);
    CHECK_INT("all free again", g == a, 1);
    cmem_dynamic_free(g);
}

// lineclip on the rectangle 0, 0 to 99, 49.
std::string clipped(int32 x1, int32 y1, int32 x2, int32 y2) {
    lineclip_x1 = lineclip_y1 = lineclip_x2 = lineclip_y2 = -1;
    lineclip(x1, y1, x2, y2, 0, 0, 99, 49);
    if (!lineclip_draw)
        return "none";
    return std::to_string(lineclip_x1) + "," + std::to_string(lineclip_y1) + "-" + std::to_string(lineclip_x2) + "," +
           std::to_string(lineclip_y2) + " skip " + std::to_string(lineclip_skippixels);
}

void clipping() {
    CHECK_TEXT("inside", clipped(1, 2, 30, 40), "1,2-30,40 skip 0");
    CHECK_TEXT("a point inside", clipped(5, 5, 5, 5), "5,5-5,5 skip 0");
    CHECK_TEXT("a point outside", clipped(-5, 5, -5, 5), "none");
    CHECK_TEXT("left of it", clipped(-9, 0, -1, 40), "none");
    CHECK_TEXT("right of it", clipped(100, 0, 120, 40), "none");
    CHECK_TEXT("above it", clipped(0, -5, 50, -1), "none");
    CHECK_TEXT("below it", clipped(0, 50, 50, 60), "none");
    CHECK_TEXT("from the left", clipped(-10, 0, 50, 30), "0,5-50,30 skip 10");
    CHECK_TEXT("from the right", clipped(110, 5, 50, 30), "99,10-50,30 skip 11");
    CHECK_TEXT("from above", clipped(20, -10, 40, 30), "25,0-40,30 skip 10");
    CHECK_TEXT("from below", clipped(20, 60, 40, 10), "24,49-40,10 skip 11");
    CHECK_TEXT("to the left", clipped(50, 30, -10, 0), "50,30-0,5 skip 0");
    CHECK_TEXT("to the right", clipped(50, 30, 110, 5), "50,30-99,10 skip 0");
    CHECK_TEXT("to above", clipped(40, 30, 20, -10), "40,30-25,0 skip 0");
    CHECK_TEXT("to below", clipped(40, 10, 20, 60), "40,10-24,49 skip 0");
    CHECK_TEXT("through it", clipped(-10, -10, 120, 60), "9,0-99,49 skip 19");
    CHECK_TEXT("level, through it", clipped(-10, 7, 120, 7), "0,7-99,7 skip 10");
    CHECK_TEXT("upright, through it", clipped(7, -10, 7, 120), "7,0-7,49 skip 10");
    CHECK_TEXT("past a corner", clipped(-10, 10, 10, -30), "none");
}

void interrupts() {
    uint16 in[10] = {0, 2, 3, 4, 5, 6, 7, 8, 9, 10}, out[10] = {};
    byte_element_struct i, o;
    byte_element((uint64)in, 16, &i);
    byte_element((uint64)out, 16, &o);
    call_interrupt(0x33, &i, &o);
    CHECK_INT("INTERRUPT 33h, 0: AX", out[0], 0xFFFF);
    CHECK_INT("INTERRUPT 33h, 0: BX", out[1], 3);
    CHECK_INT("INTERRUPT 33h, 0: DI", out[6], 7);
    in[0] = 7;
    call_interrupt(0x33, &i, &o);
    CHECK_INT("INTERRUPT 33h, 7: AX", out[0], 7);
    call_interruptx(0x33, &i, &o);
    CHECK_INT("INTERRUPTX with 16 bytes", take_error(), 5);
    byte_element((uint64)in, 20, &i);
    call_interruptx(0x33, &i, &o);
    CHECK_INT("INTERRUPTX out of 16 bytes", take_error(), 5);
    byte_element((uint64)out, 20, &o);
    call_interruptx(0x33, &i, &o);
    CHECK_INT("INTERRUPTX: DS", out[8], 9);
    CHECK_INT("INTERRUPTX: ES", out[9], 10);
    byte_element((uint64)in, 14, &i);
    call_interrupt(0x33, &i, &o);
    CHECK_INT("INTERRUPT with 14 bytes", take_error(), 5);
    byte_element((uint64)out, 14, &o);
    call_interrupt(0x33, &i, &o);
    CHECK_INT("INTERRUPT out of 14 bytes", take_error(), 5);
}

void ports() {
    int32_t old = func__dest(), h = func__newimage(32, 32, 256, 1);
    sub__dest(h);
    write_page->pal[5] = 0xFF804020;
    write_page->pal[6] = 0xFF0000FF;
    sub_out(0x3C7, 5);
    std::string values;
    for (int k = 0; k < 6; k++)
        values += std::to_string(func_inp(0x3C9)) + " ";
    CHECK_TEXT("INP(&H3C9), six times", values, "32 16 8 0 0 63 ");
    sub__dest(func__newimage(32, 32, 32, 1));
    CHECK_INT("INP(&H3C9) on an image without a palette", func_inp(0x3C9), 0);
    sub__dest(old);
    CHECK_INT("INP(&H3DA)", func_inp(0x3DA) & ~8, 0);
    CHECK_INT("INP of a port not supported", func_inp(0x10), 0);
    func_inp(70000);
    CHECK_INT("INP(70000)", take_error(), 6);
    keyboard_set_last_port60h_value(17);
    uint8_t v;
    while (keyboard_pop_port60h_event(&v))
        ;
    CHECK_INT("INP(&H60)", func_inp(0x60), 17);
    sub_wait(0x3DA, 8, 0, 0);
    CHECK_INT("WAIT &H3DA, 8", take_error(), 0);
    sub_wait(0x3DA, 8, 8, 1);
    CHECK_INT("WAIT &H3DA, 8, 8", take_error(), 0);
    sub_wait(0x10, 1, 0, 0);
    CHECK_INT("WAIT on a port not supported", take_error(), 0);
    sub_wait(70000, 1, 0, 0);
    CHECK_INT("WAIT 70000", take_error(), 6);
    sub_wait(0x3DA, 70000, 0, 0);
    CHECK_INT("WAIT , 70000", take_error(), 6);
    sub_wait(0x3DA, 1, 70000, 1);
    CHECK_INT("WAIT , , 70000", take_error(), 6);
}

void tab_and_spc() {
    int32_t old = func__dest();
    sub__dest(func__newimage(80, 25, 0, 1));
    write_page->cursor_x = 10;
    CHECK_TEXT("TAB(15)", shown(func_tab(15)), "     ");
    CHECK_TEXT("TAB(5)", shown(func_tab(5)), "<13>    ");
    CHECK_TEXT("TAB(85)", shown(func_tab(85)), "<13>    ");
    CHECK_TEXT("TAB(-3)", shown(func_tab(-3)), "<13>");
    CHECK_TEXT("TAB(40000)", shown(func_tab(40000)), "!6");
    CHECK_TEXT("SPC(5)", shown(func_spc(5)), "     ");
    CHECK_INT("SPC(79) from column 10", func_spc(79)->len, 9);
    CHECK_TEXT("SPC(-5)", shown(func_spc(-5)), "");
    CHECK_TEXT("SPC(40000)", shown(func_spc(40000)), "!6");
    sub__dest(func__newimage(320, 200, 13, 1));
    write_page->cursor_x = 38;
    CHECK_TEXT("SCREEN 13: TAB(40)", shown(func_tab(40)), "  ");
    CHECK_TEXT("SCREEN 13: SPC(6)", shown(func_spc(6)), "<13>   ");
    // A font of varying width: pixels.
    int32_t f = func__loadfont(qbs_new_txt("C:/Windows/Fonts/arial.ttf"), 16, qbs_new_txt(""), 0, 0);
    if (f > 0) {
        sub__font(f, 0, 0);
        write_page->cursor_x = 1;
        CHECK_INT("arial: TAB(100)", func_tab(100)->len, 25);
        CHECK_INT("arial: SPC(5)", func_spc(5)->len, 5);
        write_page->cursor_x = 310;
        CHECK_INT("arial: SPC(5) near the edge", func_spc(5)->len, 4);
    } else {
        printf("libqb_core: no arial.ttf, so TAB and SPC with it are not tested\n");
    }
    take_error();
    new_error = 5;
    CHECK_TEXT("TAB with an error pending", shown(func_tab(3)), "!5");
    new_error = 5;
    CHECK_TEXT("SPC with an error pending", shown(func_spc(3)), "!5");

    // PRINT #: the column is the file's, and a new line is two characters.
    tab_spc_cr_size = 2;
    tab_fileno = 1;
    open_file(1, 4);
    sub_file_print(1, qbs_new_txt("abc"), 0, 0, 0);
    CHECK_TEXT("in a file: TAB(6)", shown(func_tab(6)), "  ");
    CHECK_TEXT("in a file: TAB(2)", shown(func_tab(2)), "<13><10> ");
    CHECK_TEXT("in a file: SPC(3)", shown(func_spc(3)), "   ");
    tab_fileno = 9;
    CHECK_TEXT("a file not open: TAB(3)", shown(func_tab(3)), "  ");
    tab_fileno = -1;
    CHECK_TEXT("a special handle: TAB(2)", shown(func_tab(2)), " ");
    sub_close(1, 1);
    tab_spc_cr_size = 1;

    // LPRINT: the printer's page, here an image of the test's own, so that nothing is printed.
    int32_t before = func__dest(), old_lprint = lprint_image;
    lprint_image = func__newimage(80, 25, 0, 1);
    qbs_lprint(qbs_new_txt("printed"), 0);
    CHECK_TEXT("LPRINT", row(&img[-lprint_image], 1), "printed");
    CHECK_INT("LPRINT keeps the destination", func__dest(), before);
    tab_LPRINT = 1;
    CHECK_TEXT("LPRINT TAB(10)", shown(func_tab(10)), "  ");
    CHECK_TEXT("LPRINT SPC(2)", shown(func_spc(2)), "  ");
    CHECK_TEXT("LPRINT TAB(40000)", shown(func_tab(40000)), "!6");
    CHECK_INT("LPRINT TAB keeps the destination", func__dest(), before);
    tab_LPRINT = 0;
    lprint_buffered = 0;
    lprint_image = old_lprint;
    sub__dest(old);
}

void pmap() {
    int32_t old = func__dest();
    sub__dest(func__newimage(320, 200, 13, 1));
    qbg_sub_window(0, 0, 100, 100, 3);
    CHECK_TEXT("PMAP(50, 0)", shown(func_pmap(50, 0)), "160");
    CHECK_TEXT("PMAP(25, 1)", shown(func_pmap(25, 1)), "50");
    CHECK_TEXT("PMAP(160, 2)", shown(func_pmap(160, 2)), "50.1567383");
    CHECK_TEXT("PMAP(50, 3)", shown(func_pmap(50, 3)), "25.1256275");
    CHECK_TEXT("PMAP(1, 4)", shown(func_pmap(1, 4)), "0!5");
    sub__dest(func__newimage(80, 25, 0, 1));
    CHECK_TEXT("PMAP on a text page", shown(func_pmap(1, 0)), "0!5");
    sub__dest(old);
}

std::string at(int32_t y, int32_t x, int32_t color = 0) {
    return shown((double)func_screen(y, x, color, 1));
}

void screen_function() {
    int32_t old = func__dest(), old_source = func__source();
    for (int font : {8, 14, 16}) {
        int32_t h = func__newimage(320, 200, 256, 1);
        sub__dest(h);
        sub__source(h);
        sub__font(font, 0, 0);
        write_page->color = 12;
        qbs_print(qbs_new_txt("A z"), 0);
        std::string name = "SCREEN() in font " + std::to_string(font);
        CHECK_TEXT(name.c_str(), at(1, 1) + " " + at(1, 1, 1) + " " + at(1, 2) + " " + at(1, 2, 1) + " " + at(1, 3), "65 12 32 1 122");
        CHECK_TEXT((name + ", not given").c_str(), shown((double)func_screen(1, 3, 1, 0)), "122");
        pset(1, 0, 3);
        pset(6, 5, 3);
        CHECK_TEXT((name + ", not a letter").c_str(), at(1, 1) + " " + at(1, 1, 1), "32 0");
        CHECK_TEXT((name + ", off it").c_str(), at(0, 1) + " " + at(99, 1) + " " + at(1, 0) + " " + at(1, 41), "0!5 0!5 0!5 0!5");
    }
    int32_t h = func__newimage(80, 25, 0, 1);
    sub__dest(h);
    sub__source(h);
    write_page->color = 2;
    qbs_print(qbs_new_txt("xy"), 0);
    CHECK_TEXT("SCREEN() on a text page", at(1, 2) + " " + at(1, 2, 1), "121 2");
    CHECK_TEXT("SCREEN() off a text page", at(26, 1) + " " + at(1, 81), "0!5 0!5");
    sub__dest(old);
    sub__source(old_source);
}

void bsave() {
    sub_defseg(0x7000, 1);
    for (int k = 0; k < 100; k++)
        defseg[300 + k] = (uint8)(k * 3);
    sub_bsave(qbs_new_txt(file_name()), 300, 100);
    CHECK_INT("BSAVE", take_error(), 0);
    memset(defseg + 300, 0, 100);
    sub_bload(qbs_new_txt(file_name()), 0, 0);
    CHECK_INT("BLOAD", take_error(), 0);
    CHECK_INT("BLOAD: the bytes", defseg[300 + 50], 150);
    sub_bload(qbs_new_txt(file_name()), 1000, 1);
    CHECK_INT("BLOAD , 1000", defseg[1000 + 99], (99 * 3) & 255);
    sub_bsave(qbs_new_txt(file_name()), 0, 65536);
    CHECK_INT("BSAVE of 65536 bytes", take_error(), 0);
    defseg[65535] = 1;
    sub_bload(qbs_new_txt(file_name()), 0, 0);
    CHECK_INT("BLOAD of 65536 bytes", take_error(), 0);
    CHECK_INT("BLOAD of 65536 bytes: the last", defseg[1099], (99 * 3) & 255);
    sub_bsave(qbs_new_txt(file_name()), 70000, 1);
    CHECK_INT("BSAVE from 70000", take_error(), 6);
    sub_bsave(qbs_new_txt(file_name()), 0, 70000);
    CHECK_INT("BSAVE of 70000", take_error(), 6);
    sub_bsave(qbs_new_txt("no_such_folder/x"), 0, 1);
    CHECK_INT("BSAVE where no file can be", take_error(), 64);
    sub_bload(qbs_new_txt("no_such_file"), 0, 0);
    CHECK_INT("BLOAD of no file", take_error(), 53);
    sub_bload(qbs_new_txt(file_name()), 70000, 1);
    CHECK_INT("BLOAD to 70000", take_error(), 6);
    write_file("short");
    sub_bload(qbs_new_txt(file_name()), 0, 0);
    CHECK_INT("BLOAD of a file too short", take_error(), 54);
    write_file("not a BSAVE file");
    sub_bload(qbs_new_txt(file_name()), 0, 0);
    CHECK_INT("BLOAD of another file", take_error(), 54);
    sub_defseg(0, 0);
}

void files() {
    const std::string crlf = {13, 10};
    write_file("one" + crlf + "two" + crlf + "three");
    open_file(1, 3);
    CHECK_TEXT("LOF", shown((double)func_lof(1)), "15");
    CHECK_INT("EOF at the start", func_eof(1), 0);
    qbs *s = string_of("");
    sub_file_line_input_string(1, s);
    CHECK_TEXT("LINE INPUT #", shown(s), "one");
    CHECK_INT("SEEK()", func_seek(1), 6);
    CHECK_TEXT("INPUT$(3, 1)", shown(func_input(3, 1, 1)), "two");
    CHECK_INT("LOC of an INPUT file", func_loc(1), 0);
    sub_file_line_input_string(1, s);
    sub_file_line_input_string(1, s);
    CHECK_TEXT("LINE INPUT # of the last", shown(s), "three");
    CHECK_INT("EOF at the end", func_eof(1), -1);
    sub_file_line_input_string(1, s);
    CHECK_INT("LINE INPUT # past it", take_error(), 62);
    sub_seek(1, 1);
    CHECK_INT("SEEK", func_seek(1), 1);
    CHECK_TEXT("INPUT$(20, 1)", shown(func_input(20, 1, 1)).substr(0, 3), "one");
    sub_seek(1, 0);
    CHECK_INT("SEEK to 0", take_error(), 63);
    sub_close(1, 1);

    open_file(1, 2);
    sub_file_line_input_string(1, s);
    CHECK_TEXT("BINARY: LINE INPUT #", shown(s), "one");
    CHECK_TEXT("BINARY: INPUT$(2, 1)", shown(func_input(2, 1, 1)), "tw");
    CHECK_INT("BINARY: LOC", func_loc(1), 7);
    CHECK_TEXT("BINARY: INPUT$(50, 1)", shown(func_input(50, 1, 1)), "o<13><10>three");
    CHECK_INT("BINARY: EOF", func_eof(1), -1);
    sub_close(1, 1);

    open_file(1, 1, 4);
    sub_seek(1, 3);
    CHECK_INT("RANDOM: SEEK()", func_seek(1), 3);
    CHECK_INT("RANDOM: LOC", func_loc(1), 2);
    sub_seek(1, 0);
    CHECK_INT("RANDOM: SEEK to 0", take_error(), 63);
    func_input(1, 1, 1);
    CHECK_INT("RANDOM: INPUT$", take_error(), 62);
    sub_file_line_input_string(1, s);
    CHECK_INT("RANDOM: LINE INPUT #", take_error(), 54);
    sub_close(1, 1);

    open_file(1, 4);
    sub_file_line_input_string(1, s);
    CHECK_INT("OUTPUT: LINE INPUT #", take_error(), 75);
    sub_close(1, 1);

    func_lof(9);
    CHECK_INT("LOF of a file not open", take_error(), 52);
    func_eof(9);
    CHECK_INT("EOF of a file not open", take_error(), 52);
    func_seek(9);
    CHECK_INT("SEEK() of a file not open", take_error(), 52);
    sub_seek(9, 1);
    CHECK_INT("SEEK of a file not open", take_error(), 52);
    func_loc(9);
    CHECK_INT("LOC of a file not open", take_error(), 52);
    func_input(1, 9, 1);
    CHECK_INT("INPUT$ of a file not open", take_error(), 52);
    sub_file_line_input_string(9, s);
    CHECK_INT("LINE INPUT # of a file not open", take_error(), 52);
    func_lof(-5);
    CHECK_INT("LOF of a connection not open", take_error(), 52);
    func_eof(-5);
    CHECK_INT("EOF of a connection not open", take_error(), 52);

    sub_open(qbs_new_txt("SCRN:"), 4, 0, 0, 1, 0, 0);
    func_lof(1);
    CHECK_INT("SCRN: LOF", take_error(), 5);
    func_eof(1);
    CHECK_INT("SCRN: EOF", take_error(), 5);
    func_loc(1);
    CHECK_INT("SCRN: LOC", take_error(), 5);
    CHECK_INT("SCRN: SEEK()", func_seek(1), 0);
    sub_close(1, 1);
    take_error();
    qbs_free(s);
}

void input_keyboard() {
    int32_t old = func__dest();
    FILE *f = fopen(stdin_name(), "wb");
    fputs("abcde", f);
    fclose(f);
    freopen(stdin_name(), "rb", stdin);
    CHECK_TEXT("INPUT$(3) of standard input", shown(func_input(3, 0, 0)), "abc");
    CHECK_TEXT("INPUT$(3) at its end", shown(func_input(3, 0, 0)), "de!62");
    CHECK_TEXT("INPUT$(0)", shown(func_input(0, 0, 0)), "");
    CHECK_TEXT("INPUT$(-1)", shown(func_input(-1, 0, 0)), "!52");
    sub__dest(func__newimage(80, 25, 0, 1));
    sub__keyclear(0, 0);
    for (uint32_t k : {(uint32_t)'q', (uint32_t)0x3B00, (uint32_t)'w'}) {
        keyboard_keydown(k);
        keyboard_keyup(k);
    }
    CHECK_TEXT("INPUT$(3) of the keys q, F1 and w", shown(func_input(3, 0, 0)), "q<0>w");
    sub__dest(old);
    fclose(stdin);
    remove(stdin_name());
}

// SLEEP on the page that is read; what ends an untimed one, a key or an event, sets sleep_break in another thread.
// The thread sets it until SLEEP has returned, since SLEEP clears it when it starts. Returns how long it took, in ms.
int64_t slept(int32 seconds, int32 passed, int32 break_after) {
    std::atomic<bool> returned = false;
    int64_t start = GetTicks();
    std::thread breaker;
    if (break_after)
        breaker = std::thread([&] {
            do {
                Sleep(break_after);
                sleep_break = 1;
            } while (!returned);
        });
    sub_sleep(seconds, passed);
    int64_t took = GetTicks() - start;
    returned = true;
    if (breaker.joinable())
        breaker.join();
    return took;
}

void sleeping() {
    int32_t old = func__source();
    sub__source(func__newimage(32, 32, 32, 1));
    CHECK_INT("SLEEP 1 waits a second", slept(1, 1, 0) >= 990, 1);
    CHECK_INT("SLEEP waits until it is broken off", slept(0, 0, 200) >= 150, 1);
    int64_t took = slept(20, 1, 200);
    CHECK_INT("SLEEP 20, broken off", took >= 150 && took < 15000, 1);
    new_error = 5;
    CHECK_INT("SLEEP 20 with an error pending", slept(20, 1, 0) < 15000, 1);
    CHECK_INT("which stays", take_error(), 5);
    sub__source(old);
}

// Outside Windows libqb locks no record, so a second LOCK of one succeeds.
void locks() {
    write_file(std::string(40, 'x'));
    open_file(1, 1, 10);
    open_file(2, 1, 10);
    qbs *s = string_of(std::string(10, ' '));
    take_error();
    sub_lock(1, 2, 3, 3);
    CHECK_INT("LOCK #1, 2 TO 3", take_error(), 0);
    sub_lock(2, 3, 0, 1);
    CHECK_INT("LOCK #2, 3 while locked", take_error(), WINDOWS_OR(70, 0));
    sub_lock(2, 1, 0, 1);
    CHECK_INT("LOCK #2, 1", take_error(), 0);
    sub_unlock(2, 1, 0, 1);
    CHECK_INT("UNLOCK #2, 1", take_error(), 0);
    sub_unlock(1, 2, 3, 3);
    CHECK_INT("UNLOCK #1, 2 TO 3", take_error(), 0);
    sub_lock(2, 3, 0, 1);
    CHECK_INT("LOCK #2, 3 after it", take_error(), 0);
    sub_unlock(2, 3, 0, 1);
    sub_lock(1, 0, 0, 0);
    CHECK_INT("LOCK #1", take_error(), 0);
    sub_lock(2, 1, 0, 1);
    CHECK_INT("LOCK #2, 1 while all is locked", take_error(), WINDOWS_OR(70, 0));
    sub_unlock(1, 0, 0, 0);
    CHECK_INT("UNLOCK #1", take_error(), 0);
    sub_lock(1, 0, 0, 1);
    CHECK_INT("LOCK #1, 0", take_error(), 5);
    sub_lock(1, 0, 0, 2);
    CHECK_INT("LOCK #1, TO 0", take_error(), 5);
    sub_unlock(1, 0, 0, 1);
    CHECK_INT("UNLOCK #1, 0", take_error(), 5);
    sub_unlock(1, 0, 0, 2);
    CHECK_INT("UNLOCK #1, TO 0", take_error(), 5);
    sub_lock(9, 1, 0, 1);
    CHECK_INT("LOCK #9", take_error(), 52);
    sub_unlock(9, 1, 0, 1);
    CHECK_INT("UNLOCK #9", take_error(), 52);
    sub_close(1, 1);
    sub_close(2, 1);
    qbs_free(s);
}

// What an image is, and hashes of its palette and pixels.
std::string describe(const img_struct *im) {
    char b[200];
    int64_t n = (int64_t)im->width * im->height * im->bytes_per_pixel;
    snprintf(b, sizeof b, "%dx%d m%d t%d f%d c%u,%u at %d,%d pal%08X px%08X", im->width, im->height, im->compatible_mode, im->text,
             im->font, im->color, im->background_color, im->cursor_x, im->cursor_y, im->pal && im->bytes_per_pixel == 1 ? fnv(im->pal, 1024) : 0,
             fnv(im->offset, n));
    return b;
}

// Saves the screen as CHAIN does, goes back to SCREEN 0, restores it, and says what differs.
std::string chained() {
    std::string before = describe(&img[display_page_index]);
    remove(file_name());
    open_file(3, 2);
    chain_savescreenstate(3);
    sub_close(3, 1);
    qbg_screen(0, 0, 0, 0, 0, 1);
    qbsub_width(0, 80, 25, 0, 0, 3);
    open_file(3, 2);
    chain_restorescreenstate(3);
    int64 left = func_lof(3) - (func_seek(3) - 1);
    sub_close(3, 1);
    std::string after = describe(&img[display_page_index]);
    return (before == after ? "same" : before + " became " + after) + " left " + std::to_string(left) + shown(std::string());
}

void chain() {
    int32_t old = func__dest();
    sub__dest(0);
    qbg_screen(0, 0, 0, 0, 0, 1);
    qbsub_width(0, 40, 25, 0, 0, 3);
    qbs_print(qbs_new_txt("text of forty columns"), 1);
    CHECK_TEXT("CHAIN in SCREEN 0, 40 columns", chained(), "same left 0");
    qbg_screen(0, 0, 1, 1, 0, 1 | 4 | 8);
    qbs_print(qbs_new_txt("page one"), 1);
    CHECK_TEXT("CHAIN on page 1", chained(), "same left 0");
    qbg_screen(13, 0, 0, 0, 0, 1);
    sub__palettecolor(9, 0xFF102030, 0, 0);
    fast_boxfill(5, 5, 60, 40, 9);
    CHECK_TEXT("CHAIN in SCREEN 13", chained(), "same left 0");
    qbg_screen(func__newimage(100, 60, 32, 1), 0, 0, 0, 0, 1);
    fast_boxfill(5, 5, 60, 40, 0xFF3366CC);
    CHECK_TEXT("CHAIN in SCREEN _NEWIMAGE", chained(), "same left 0");
    qbg_screen(0, 0, 0, 0, 0, 1);
    qbsub_width(0, 80, 25, 0, 0, 3);
    sub__dest(old);
    take_error();
}

void key_line() {
    int32_t old = func__dest();
    sub__dest(0);
    qbg_screen(0, 0, 0, 0, 0, 1);
    key_assign(1, qbs_new_txt("LIST"));
    std::string run = "RUN";
    run += (char)13;
    key_assign(2, lit(run));
    key_assign(30, lit(std::string(1, 7) + "x"));
    key_on();
    img_struct *screen = &img[display_page_index];
    CHECK_TEXT("KEY ON, 80 columns", shown(row(screen, 25)), "1LIST   2RUN<27>   3       4       5       6       7       8       9       10");
    CHECK_INT("KEY ON keeps the cursor", screen->cursor_y, 1);
    key_assign(1, qbs_new_txt("a longer text"));
    CHECK_TEXT("a key changed", shown(row(screen, 25)), "1a long 2RUN<27>   3       4       5       6       7       8       9       10");
    key_off();
    CHECK_TEXT("KEY OFF", shown(row(screen, 25)), "");
    qbsub_width(0, 40, 25, 0, 0, 3);
    screen = &img[display_page_index];
    key_on();
    CHECK_TEXT("KEY ON, 40 columns", shown(row(screen, 25)), "1a long 2RUN<27>   3       4       5");
    key_off();
    for (int mode : {1, 9, 13}) {
        qbg_screen(mode, 0, 0, 0, 0, 1);
        screen = &img[display_page_index];
        key_on();
        uint32_t want = mode == 1 ? 31399849u : mode == 9 ? 3713621405u : 1800814801u;
        CHECK_INT(("KEY ON in SCREEN " + std::to_string(mode)).c_str(), fnv(screen->offset, screen->width * screen->height), want);
        key_off();
    }
    key_list();
    CHECK_INT("KEY LIST in SCREEN 13", fnv(write_page->offset, 64000), 2208803365);
    qbg_screen(0, 0, 0, 0, 0, 1);
    qbsub_width(0, 80, 25, 0, 0, 3);
    sub__dest(0);
    key_list();
    screen = &img[display_page_index];
    CHECK_TEXT("KEY LIST: 1", shown(row(screen, 1)), "F1  a longer text");
    CHECK_TEXT("KEY LIST: 2", shown(row(screen, 2)), "F2  RUN");
    CHECK_TEXT("KEY LIST: 3", shown(row(screen, 3)), "F3");
    CHECK_TEXT("KEY LIST: 11", shown(row(screen, 11)), "F11  x");
    CHECK_TEXT("KEY LIST: 12", shown(row(screen, 12)), "F12");
    key_assign(40, qbs_new_txt("x"));
    CHECK_INT("KEY 40", take_error(), 5);
    sub__dest(old);
}

void palette_using() {
    int32_t old = func__dest();
    int16_t narrow[16];
    int32_t wide[256];
    for (int k = 0; k < 16; k++)
        narrow[k] = (int16_t)(k == 3 ? -1 : 15 - k);
    for (int k = 0; k < 256; k++)
        wide[k] = k == 7 ? -1 : (k & 63) * 65793;
    byte_element_struct e;
    qbg_screen(7, 0, 0, 0, 0, 1);
    byte_element((uint64)narrow, 32, &e);
    sub_paletteusing(&e, 16);
    CHECK_INT("PALETTE USING in SCREEN 7", take_error(), 0);
    CHECK_INT("its palette", fnv(img[display_page_index].pal, 64), 644064629);
    byte_element((uint64)narrow, 30, &e);
    sub_paletteusing(&e, 16);
    CHECK_INT("PALETTE USING with too few", take_error(), 5);
    narrow[4] = -2;
    byte_element((uint64)narrow, 32, &e);
    sub_paletteusing(&e, 16);
    CHECK_INT("PALETTE USING with -2", take_error(), 5);
    qbg_screen(13, 0, 0, 0, 0, 1);
    byte_element((uint64)wide, 1024, &e);
    sub_paletteusing(&e, 32);
    CHECK_INT("PALETTE USING in SCREEN 13", take_error(), 0);
    CHECK_INT("its palette", fnv(img[display_page_index].pal, 1024), 923670186);
    sub_paletteusing(&e, 16);
    CHECK_INT("PALETTE USING with INTEGERs in SCREEN 13", take_error(), 5);
    qbg_screen(func__newimage(32, 32, 32, 1), 0, 0, 0, 0, 1);
    sub_paletteusing(&e, 32);
    CHECK_INT("PALETTE USING in 32-bit color", take_error(), 5);
    qbg_screen(0, 0, 0, 0, 0, 1);
    sub__dest(old);
}

void joysticks() {
    int32_t last = device_last;
    for (int k = 1; k <= 2; k++) {
        device_struct *d = &devices[last + k];
        *d = {};
        d->type = 1;
        d->lastbutton = 3;
        d->lastaxis = 4;
        setupDevice(d);
    }
    device_last = last + 2;
    device_struct *a = &devices[last + 1], *b = &devices[last + 2];
    setDeviceEventAxisValue(a, 1, 0, -1.0);
    setDeviceEventAxisValue(a, 1, 1, 0.005);
    setDeviceEventAxisValue(a, 1, 3, 0.5);
    setDeviceEventAxisValue(b, 1, 0, 1.0);
    CHECK_INT("STICK(0)", func_stick(0, 0, 0), 1);
    CHECK_INT("STICK(1)", func_stick(1, 0, 0), 127);
    CHECK_INT("STICK(1, 2)", func_stick(1, 2, 1), 191);
    CHECK_INT("STICK(2)", func_stick(2, 0, 0), 254);
    CHECK_INT("STICK(4), no such joystick", func_stick(4, 0, 0), 128);
    CHECK_INT("STICK(0, 9), no such axis", func_stick(0, 9, 1), 128);
    func_stick(-1, 0, 0);
    CHECK_INT("STICK(-1)", take_error(), 5);
    func_stick(0, 0, 1);
    CHECK_INT("STICK(0, 0)", take_error(), 5);
    a->STRIG_button_pressed[0] = 1;
    setDeviceEventButtonValue(b, 1, 1, 1);
    CHECK_INT("STRIG(0)", func_strig(0, 0, 0), -1);
    CHECK_INT("STRIG(0) again", func_strig(0, 0, 0), 0);
    CHECK_INT("STRIG(1)", func_strig(1, 0, 0), 0);
    CHECK_INT("STRIG(7), the second's second button", func_strig(7, 0, 0), -1);
    CHECK_INT("STRIG(5, 2)", func_strig(5, 2, 1), -1);
    CHECK_INT("STRIG(1, 5), no such joystick", func_strig(1, 5, 1), 0);
    func_strig(-1, 0, 0);
    CHECK_INT("STRIG(-1)", take_error(), 5);
    func_strig(0, 0, 1);
    CHECK_INT("STRIG(0, 0)", take_error(), 5);
    device_last = last;
}

void image_memory() {
    int32_t old = func__dest(), h = func__newimage(10, 6, 32, 1), other = func__newimage(5, 5, 256, 1);
    mem_block b = func__memimage(h, 1);
    CHECK_INT("_MEMIMAGE(h): size", b.size, 240);
    CHECK_INT("_MEMIMAGE(h): type", b.type, 4 + 128 + 1024 + 2048);
    CHECK_INT("_MEMIMAGE(h): element size", b.elementsize, 4);
    CHECK_INT("_MEMIMAGE(h): image", b.image, h);
    CHECK_INT("_MEMIMAGE(h): sound", b.sound, 0);
    CHECK_INT("_MEMIMAGE(h): offset", b.offset == (intptr_t)img[-h].offset, 1);
    CHECK_INT("_MEMIMAGE(h): the same lock again", func__memimage(h, 1).lock_id == b.lock_id, 1);
    b = func__memimage(0, 1);
    CHECK_INT("_MEMIMAGE(0): image", b.image, -(int32_t)display_page_index);
    // Without an image the block is the destination's, but its image is the one of the call before (as in QB64pe).
    func__memimage(other, 1);
    sub__dest(h);
    b = func__memimage(0, 0);
    CHECK_INT("_MEMIMAGE: size", b.size, 240);
    CHECK_INT("_MEMIMAGE: image", b.image, other);
    b = func__memimage(-9999, 1);
    CHECK_INT("_MEMIMAGE(-9999)", take_error(), 258);
    CHECK_INT("_MEMIMAGE(-9999): image", b.image, -1);
    CHECK_INT("_MEMIMAGE(-9999): size", b.size, 0);
    sub__freeimage(other, 1);
    func__memimage(other, 1);
    CHECK_INT("_MEMIMAGE of a freed image", take_error(), 258);
    new_error = 5;
    b = func__memimage(h, 1);
    CHECK_INT("_MEMIMAGE with an error pending", b.type, 0);
    take_error();
    sub__dest(old);
}

void programs() {
    // Outside Windows this is QB64Rust's own: QB64pe ends the program there (DIVERGENCES-QB64PE.md D-123).
    sub_run(qbs_new_txt("no_such_program_of_the_libqb_tests"));
    CHECK_INT("RUN of no program", take_error(), 53);
#ifndef QB64_WINDOWS
    write_file("no program"); // without the permission to run it
    sub_run(qbs_new_txt((std::string("./") + file_name()).c_str()));
    CHECK_INT("RUN of a file that may not be run", take_error(), 53);
    remove(file_name());
#endif
    CHECK_INT("_EXIT", func__exit(), 0);
}

} // namespace libqb_core_test

int32_t libqb_core_tests() {
    using namespace libqb_core_test;
    numbers();
    random_numbers();
    conventional_memory();
    clipping();
    interrupts();
    ports();
    tab_and_spc();
    pmap();
    screen_function();
    bsave();
    files();
    input_keyboard();
    sleeping();
    locks();
    chain();
    key_line();
    palette_using();
    joysticks();
    image_memory();
    programs();
    remove(file_name());
    return finish("libqb_core");
}
