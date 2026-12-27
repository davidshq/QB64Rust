// Tests of text output (libqb/internal/c/libqb/src/text-output.cpp): PRINT (qbs_print, tab), control characters and
// _CONTROLCHR, LOCATE, CLS, VIEW PRINT, VIEW and WINDOW, on new pages of text and graphics modes, with a loaded font,
// and on the console (its standard output caught in a file). Each check shows the page's cursor, view and a hash of
// its bytes. Every value was recorded from qb64pe.exe (the parity target, 16f629784e) on 2026-12-12, by the same calls
// in a header built with it.

#include "check.h"

#include "font.h"
#include "graphics.h"
#if __has_include("qb64rust-utf8.h")
#    include "qb64rust-utf8.h" // QB64Rust's libqb only: qb64rust_strings_utf8, for the checks of its own
#endif

#include <cstdio>
#include <cstring>
#include <fcntl.h>
#include <string>
#ifdef QB64_WINDOWS
#    include <io.h>
#else
#    include <unistd.h>
#endif

// The functions of text-output.cpp the tests call (libqb.cpp holds them; generated code declares them in qbx.cpp).
void tab();
int32 func_lpos(int32 lpt);
void sub__controlchr(int32 onoff);
int32 func__controlchr();
void qbg_sub_window(float x1, float y1, float x2, float y2, int32 passed);
void qbg_sub_view_print(int32 topline, int32 bottomline, int32 passed);
void qbg_sub_view(int32 x1, int32 y1, int32 x2, int32 y2, int32 fillcolor, int32 bordercolor, int32 passed);
void sub_cls(int32 method, uint32 use_color, int32 passed);
void sub_clsDest(int32 method, uint32 use_color, int32 dest, int32 passed);
void qbg_sub_locate(int32 row, int32 column, int32 cursor, int32 start, int32 stop, int32 passed);
int32_t chrwidth(uint32_t character);
int32 func_pos(int32 ignore);
int32 func_csrlin();
void sub__printmode(int32 mode, int32 i, int32 passed);

namespace text_output_help {

// PRINT text; (no line end).
inline void P(const std::string &text) {
    qbs_print(qbs_new_txt_len(text.data(), (int32_t)text.size()), 0);
}

// PRINT text (with a line end).
inline void PL(const std::string &text) {
    qbs_print(qbs_new_txt_len(text.data(), (int32_t)text.size()), 1);
}

// LOCATE row, column.
inline void LOC(int32_t row, int32_t column) {
    qbg_sub_locate(row, column, 0, 0, 0, 3);
}

// The handle of the console page, the page each test starts from.
int32_t console_page = 0;

// A new page of a mode as the destination: 0 (80 by 25 text), 40 (40 by 25 text), 13, 12, 256 or 32 (320 by 200,
// 640 by 480 for mode 12). Returns its handle.
inline int32_t new_page(int32_t mode) {
    if (!console_page)
        console_page = func__dest();
    int32_t h = mode == 0    ? func__newimage(80, 25, 0, 1)
                : mode == 40 ? func__newimage(40, 25, 0, 1)
                : mode == 12 ? func__newimage(640, 480, 12, 1)
                             : func__newimage(320, 200, mode, 1);
    sub__dest(h);
    sub__source(h);
    return h;
}

// Row y (from 1) of the text page, without trailing spaces.
inline std::string row(int y) {
    std::string s;
    uint8_t *p = write_page->offset + (y - 1) * write_page->width * 2;
    for (int x = 0; x < write_page->width; x++)
        s += (char)p[x * 2];
    while (!s.empty() && s.back() == ' ')
        s.pop_back();
    return s;
}

// A hash (FNV-1a) of the page's bytes: its pixels, or its characters and their attributes.
inline uint32_t hash() {
    int64_t n = write_page->text ? (int64_t)write_page->width * write_page->height * 2
                                 : (int64_t)write_page->width * write_page->height * write_page->bytes_per_pixel;
    uint32_t h = 2166136261u;
    for (int64_t k = 0; k < n; k++) {
        h ^= write_page->offset[k];
        h *= 16777619u;
    }
    return h;
}

// What the page shows and its state: the error, the cursor, VIEW PRINT's rows, VIEW, WINDOW, the hash, and for a text
// page its rows 1 to 3 and the cursor's row. Then the page is freed and the console is the destination again.
inline std::string state(int32_t h) {
    char b[400];
    snprintf(b, sizeof b, "e%d x%d y%d hold%d rows%d-%d view%d,%d,%d,%d cs%d win%g,%g,%g,%g %08X",
             libqb_test::take_error(), write_page->cursor_x, write_page->cursor_y, write_page->holding_cursor,
             write_page->top_row, write_page->bottom_row, write_page->view_x1, write_page->view_y1,
             write_page->view_x2, write_page->view_y2, write_page->clipping_or_scaling, write_page->window_x1,
             write_page->window_y1, write_page->window_x2, write_page->window_y2, hash());
    std::string s = b;
    if (write_page->text) {
        s += " [" + row(1) + "|" + row(2) + "|" + row(3) + "]";
        if (write_page->cursor_y > 3 && write_page->cursor_y <= write_page->height)
            s += " [" + row(write_page->cursor_y) + "]";
    }
    sub__dest(console_page);
    sub__source(console_page);
    sub__freeimage(h, 1);
    return s;
}

// The file the console's output goes to while a test captures it; removed at the end.
inline const char *capture_file() {
    return "libqb_text_output_test.txt";
}

int saved_stdout = -1;

#ifndef QB64_WINDOWS
// Windows' names of the calls; a file has no text mode elsewhere.
constexpr int _O_WRONLY = O_WRONLY, _O_CREAT = O_CREAT, _O_TRUNC = O_TRUNC, _O_BINARY = 0;
inline int _dup(int fd) {
    return dup(fd);
}
inline int _dup2(int from, int to) {
    return dup2(from, to);
}
inline int _open(const char *name, int flags, int mode) {
    return open(name, flags, mode);
}
inline int _close(int fd) {
    return close(fd);
}
#endif

// Sends the console's output (standard output) to capture_file().
inline void capture() {
    fflush(stdout);
    saved_stdout = _dup(1);
    int fd = _open(capture_file(), _O_WRONLY | _O_CREAT | _O_TRUNC | _O_BINARY, 0666);
    _dup2(fd, 1);
    _close(fd);
}

// Ends the capture and returns what was written, with the error raised meanwhile.
inline std::string captured() {
    fflush(stdout);
    _dup2(saved_stdout, 1);
    _close(saved_stdout);
    std::string s = "e" + std::to_string(libqb_test::take_error()) + " ";
    FILE *f = fopen(capture_file(), "rb");
    int c;
    while (f && (c = fgetc(f)) != EOF)
        s += (char)c;
    if (f)
        fclose(f);
    return s;
}

// Whether the font files the loaded-font checks use are there: Courier New (fixed width) and Arial (variable width),
// which every Windows has.
inline bool have_font_files() {
    for (const char *name : {"C:/Windows/Fonts/cour.ttf", "C:/Windows/Fonts/arial.ttf"}) {
        FILE *f = fopen(name, "rb");
        if (!f)
            return false;
        fclose(f);
    }
    return true;
}

// Loads a font file of C:/Windows/Fonts at a size, with requirements ("", "MONOSPACE", "UNICODE", ...), and makes
// it the page's font; the error sub__font raised, if any, stays to be shown.
inline void use_font(const char *file, int32_t size, const char *requirements) {
    int32_t f = func__loadfont(libqb_test::string_of(std::string("C:/Windows/Fonts/") + file), size,
                               libqb_test::string_of(requirements), 0, requirements[0] ? 1 : 0);
    sub__font(f, 0, 0);
}

// PRINT of a number makes room for it first (makefit), then prints it.
inline void N(const std::string &text) {
    qbs *s = qbs_new_txt_len(text.data(), (int32_t)text.size());
    makefit(s);
    qbs_print(s, 0);
}

// The page's last text row and column.
inline int last_row() {
    return write_page->text ? write_page->height : write_page->height / fontheight[write_page->font];
}
inline int last_col() {
    int w = fontwidth[write_page->font];
    return write_page->text ? write_page->width : write_page->width / (w ? w : 8);
}

} // namespace text_output_help
using namespace text_output_help;

namespace text_output_test {

using namespace libqb_test;

void check_mode_0() {
    // Each check runs on a new page of mode 0 and shows the page and its state.
    CHECK_TEXT("mode 0: print", [&] { int32_t h = new_page(0); P("hello"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 2EAADBAF [hello||]");
    CHECK_TEXT("mode 0: print with a line end", [&] { int32_t h = new_page(0); PL("hello"); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 2EAADBAF [hello||]");
    CHECK_TEXT("mode 0: an empty line", [&] { int32_t h = new_page(0); PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: two lines", [&] { int32_t h = new_page(0); PL("one");PL("two"); return state(h); }(), "e0 x1 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 CC81CA65 [one|two|]");
    CHECK_TEXT("mode 0: tabs", [&] { int32_t h = new_page(0); P("a");tab();P("b");tab();P("c"); return state(h); }(), "e0 x30 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 54693385 [a             b             c||]");
    CHECK_TEXT("mode 0: tabs to the line's end", [&] { int32_t h = new_page(0); for (int i = 0; i < 9; i++) { P("x");tab(); }P("end"); return state(h); }(), "e0 x46 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 59B602A6 [x             x             x             x             x                      x|x             x             x             end|]");
    CHECK_TEXT("mode 0: a tab at the line's end", [&] { int32_t h = new_page(0); LOC(1, 75); tab();P("t"); return state(h); }(), "e0 x80 y1 hold1 rows1-24 view0,0,0,0 cs0 win0,0,0,0 27EA22E1 [                                                                               t||]");
    CHECK_TEXT("mode 0: a full line", [&] { int32_t h = new_page(0); P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"); return state(h); }(), "e0 x41 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 448B9C65 [yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy||]");
    CHECK_TEXT("mode 0: a full line of 80", [&] { int32_t h = new_page(0); P("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"); return state(h); }(), "e0 x80 y1 hold1 rows1-24 view0,0,0,0 cs0 win0,0,0,0 D405E0A5 [zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz||]");
    CHECK_TEXT("mode 0: a line one too long", [&] { int32_t h = new_page(0); P("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4341E672 [wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww|w|]");
    CHECK_TEXT("mode 0: a full line, then an empty print", [&] { int32_t h = new_page(0); P("vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv");PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 3CDC9815 [vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv||]");
    CHECK_TEXT("mode 0: a full line, then text", [&] { int32_t h = new_page(0); P("uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu");P("next"); return state(h); }(), "e0 x45 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 58F71EFA [uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuunext||]");
    CHECK_TEXT("mode 0: text that does not fit", [&] { int32_t h = new_page(0); P("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");P("bbbbbbbbbbbb"); return state(h); }(), "e0 x48 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 AA930BF4 [aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbb||]");
    CHECK_TEXT("mode 0: the last row scrolls", [&] { int32_t h = new_page(0); for (int i = 0; i < 30; i++) PL("line");P("last"); return state(h); }(), "e0 x5 y24 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 C42D8379 [line|line|line] [last]");
    CHECK_TEXT("mode 0: scroll from the last row", [&] { int32_t h = new_page(0); LOC(25, 1);PL("bottom");P("after"); return state(h); }(), "e0 x6 y24 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 D63B06D6 [||] [after]");
    CHECK_TEXT("mode 0: bell", [&] { int32_t h = new_page(0); P("a\007b"); return state(h); }(), "e0 x3 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 35F0F362 [ab||]");
    CHECK_TEXT("mode 0: backspace", [&] { int32_t h = new_page(0); P("abc\010d"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B404EC0D [abc\010d||]");
    CHECK_TEXT("mode 0: backspace at the start of a row", [&] { int32_t h = new_page(0); LOC(2, 1);P("\010q"); return state(h); }(), "e0 x3 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 D4111B54 [|\010q|]");
    CHECK_TEXT("mode 0: a tab character", [&] { int32_t h = new_page(0); P("a\011b"); return state(h); }(), "e0 x10 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 EB750CC6 [a       b||]");
    CHECK_TEXT("mode 0: line feed", [&] { int32_t h = new_page(0); P("a\012b"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 1C713686 [a|b|]");
    CHECK_TEXT("mode 0: home", [&] { int32_t h = new_page(0); P("abc\013d"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 8696289C [dbc||]");
    CHECK_TEXT("mode 0: form feed", [&] { int32_t h = new_page(0); P("abc\014d"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 0820C0C1 [d||]");
    CHECK_TEXT("mode 0: carriage return", [&] { int32_t h = new_page(0); P("abc\015d"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 173A11A5 [abc|d|]");
    CHECK_TEXT("mode 0: cursor right, left, up, down", [&] { int32_t h = new_page(0); LOC(5, 5);P("a\034b\035\035c\036d\037\037e"); return state(h); }(), "e0 x9 y6 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 FB3E16E8 [||] [       e]");
    CHECK_TEXT("mode 0: cursor moves at the edges", [&] { int32_t h = new_page(0); LOC(1, 1);P("\035\036f");LOC(25, 40);P("\034\037g"); return state(h); }(), "e0 x42 y25 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 F57121C4 [f||] [                                        g]");
    CHECK_TEXT("mode 0: control characters printed", [&] { int32_t h = new_page(0); sub__controlchr(2);P("a\007\010\011\012\015\034b");sub__controlchr(1); return state(h); }(), "e0 x9 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 BC22015B [a\007\010\011\012\015\034b||]");
    CHECK_TEXT("mode 0: _CONTROLCHR's value", [&] { int32_t h = new_page(0); sub__controlchr(2); P(std::to_string(func__controlchr())); sub__controlchr(1); P(std::to_string(func__controlchr())); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 27A36571 [-10||]");
    CHECK_TEXT("mode 0: high characters", [&] { int32_t h = new_page(0); P("\260\261\262\263\264\265\266\267\270\271"); return state(h); }(), "e0 x11 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 528DD4BC [\260\261\262\263\264\265\266\267\270\271||]");
    CHECK_TEXT("mode 0: LOCATE", [&] { int32_t h = new_page(0); LOC(3, 4);P("here"); return state(h); }(), "e0 x8 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 EFE6E813 [||   here]");
    CHECK_TEXT("mode 0: LOCATE row only", [&] { int32_t h = new_page(0); LOC(3, 4); qbg_sub_locate(6, 0, 0, 0, 0, 1);P("row"); return state(h); }(), "e0 x7 y6 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 61137AAF [||] [   row]");
    CHECK_TEXT("mode 0: LOCATE column only", [&] { int32_t h = new_page(0); LOC(3, 4); qbg_sub_locate(0, 9, 0, 0, 0, 2);P("col"); return state(h); }(), "e0 x12 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 265F2FA1 [||        col]");
    CHECK_TEXT("mode 0: LOCATE row 0", [&] { int32_t h = new_page(0); qbg_sub_locate(0, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: LOCATE past the last row", [&] { int32_t h = new_page(0); qbg_sub_locate(31, 1, 0, 0, 0, 3); return state(h); }(), "e0 x1 y31 hold0 rows1-49 view0,0,0,0 cs0 win0,0,0,0 B4254C45 [||] []");
    CHECK_TEXT("mode 0: LOCATE past the last column", [&] { int32_t h = new_page(0); qbg_sub_locate(1, 81, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: LOCATE column 0", [&] { int32_t h = new_page(0); qbg_sub_locate(1, 0, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: LOCATE the cursor's shape", [&] { int32_t h = new_page(0); qbg_sub_locate(0, 0, 1, 2, 3, 28); P(std::to_string(write_page->cursor_show) + std::to_string(write_page->cursor_firstvalue) + std::to_string(write_page->cursor_lastvalue)); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 582802D1 [123||]");
    CHECK_TEXT("mode 0: LOCATE a bad shape", [&] { int32_t h = new_page(0); qbg_sub_locate(0, 0, 2, 0, 0, 4); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: LOCATE a start of 32", [&] { int32_t h = new_page(0); qbg_sub_locate(0, 0, 1, 32, 3, 28); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: LOCATE the cursor only", [&] { int32_t h = new_page(0); qbg_sub_locate(0, 0, 0, 0, 0, 4); P(std::to_string(write_page->cursor_show)); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 80C90D15 [0||]");
    CHECK_TEXT("mode 0: LOCATE outside VIEW PRINT", [&] { int32_t h = new_page(0); qbg_sub_view_print(5, 10, 1); LOC(2, 1); return state(h); }(), "e5 x1 y5 hold0 rows5-10 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||] []");
    CHECK_TEXT("mode 0: VIEW PRINT", [&] { int32_t h = new_page(0); qbg_sub_view_print(5, 10, 1);P("in"); return state(h); }(), "e0 x3 y5 hold0 rows5-10 view0,0,0,0 cs0 win0,0,0,0 8039A6AE [||] [in]");
    CHECK_TEXT("mode 0: VIEW PRINT scrolls", [&] { int32_t h = new_page(0); qbg_sub_view_print(5, 10, 1); for (int i = 0; i < 12; i++) PL("s"); return state(h); }(), "e0 x1 y10 hold0 rows5-10 view0,0,0,0 cs0 win0,0,0,0 B88629D6 [||] []");
    CHECK_TEXT("mode 0: VIEW PRINT, then VIEW PRINT", [&] { int32_t h = new_page(0); qbg_sub_view_print(5, 10, 1); qbg_sub_view_print(0, 0, 0);P("all"); return state(h); }(), "e0 x4 y1 hold0 rows1-25 view0,0,0,0 cs0 win0,0,0,0 C15BCDA4 [all||]");
    CHECK_TEXT("mode 0: VIEW PRINT one row", [&] { int32_t h = new_page(0); qbg_sub_view_print(7, 7, 1);PL("a");PL("b"); return state(h); }(), "e0 x1 y7 hold0 rows7-7 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||] []");
    CHECK_TEXT("mode 0: VIEW PRINT 0", [&] { int32_t h = new_page(0); qbg_sub_view_print(0, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW PRINT past the last row", [&] { int32_t h = new_page(0); qbg_sub_view_print(5, 31, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW PRINT upside down", [&] { int32_t h = new_page(0); qbg_sub_view_print(10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: CLS", [&] { int32_t h = new_page(0); P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: CLS 0", [&] { int32_t h = new_page(0); P("text");sub_cls(0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: CLS 1", [&] { int32_t h = new_page(0); P("text");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 F255BC30 [text||]");
    CHECK_TEXT("mode 0: CLS 2", [&] { int32_t h = new_page(0); P("text");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: CLS 3", [&] { int32_t h = new_page(0); sub_cls(3, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: CLS with a color", [&] { int32_t h = new_page(0); P("text");sub_cls(0, 3, 2); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 2874C505 [||]");
    CHECK_TEXT("mode 0: CLS 2 with a color", [&] { int32_t h = new_page(0); P("text");sub_cls(2, 5, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4DC5E505 [||]");
    CHECK_TEXT("mode 0: CLS with VIEW PRINT", [&] { int32_t h = new_page(0); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 4CF01975 [one||]");
    CHECK_TEXT("mode 0: CLS 2 with VIEW PRINT", [&] { int32_t h = new_page(0); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 4CF01975 [one||]");
    CHECK_TEXT("mode 0: CLS 1 with VIEW PRINT", [&] { int32_t h = new_page(0); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 CC81CA65 [one|two|]");
    CHECK_TEXT("mode 0: CLS by its destination", [&] { int32_t h = new_page(0); P("text");sub_clsDest(0, 0, func__dest(), 4); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: CLS with a background", [&] { int32_t h = new_page(0); write_page->background_color = 1;P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7232505 [||]");
    CHECK_TEXT("mode 0: VIEW", [&] { int32_t h = new_page(0); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW with fill and border", [&] { int32_t h = new_page(0); qbg_sub_view(10, 10, 100, 80, 3, 4, 13); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW SCREEN", [&] { int32_t h = new_page(0); qbg_sub_view(10, 10, 100, 80, 2, 0, 7); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW, then CLS", [&] { int32_t h = new_page(0); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(0, 0, 0); return state(h); }(), "e5 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 F255BC30 [text||]");
    CHECK_TEXT("mode 0: VIEW, then CLS 1", [&] { int32_t h = new_page(0); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(1, 0, 1); return state(h); }(), "e5 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 F255BC30 [text||]");
    CHECK_TEXT("mode 0: VIEW, then VIEW", [&] { int32_t h = new_page(0); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_view(0, 0, 0, 0, 0, 0, 0); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW upside down", [&] { int32_t h = new_page(0); qbg_sub_view(100, 80, 10, 10, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW off the image", [&] { int32_t h = new_page(0); qbg_sub_view(-5, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW past the image", [&] { int32_t h = new_page(0); qbg_sub_view(10, 10, 1000, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW a border off the image", [&] { int32_t h = new_page(0); qbg_sub_view(0, 0, 50, 50, 1, 4, 9); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: WINDOW", [&] { int32_t h = new_page(0); qbg_sub_window(0, 0, 10, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: WINDOW SCREEN", [&] { int32_t h = new_page(0); qbg_sub_window(0, 0, 10, 10, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: WINDOW upside down", [&] { int32_t h = new_page(0); qbg_sub_window(10, 10, 0, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: WINDOW of no width", [&] { int32_t h = new_page(0); qbg_sub_window(5, 0, 5, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: WINDOW of no height", [&] { int32_t h = new_page(0); qbg_sub_window(0, 5, 10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: WINDOW, then WINDOW", [&] { int32_t h = new_page(0); qbg_sub_window(0, 0, 10, 10, 1); qbg_sub_window(0, 0, 0, 0, 0); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: VIEW, then WINDOW", [&] { int32_t h = new_page(0); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_window(-1, -1, 1, 1, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: WINDOW, then VIEW", [&] { int32_t h = new_page(0); qbg_sub_window(-1, -1, 1, 1, 1); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: colors", [&] { int32_t h = new_page(0); write_page->color = 14; write_page->background_color = 1;P("color"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4BF65053 [color||]");
    CHECK_TEXT("mode 0: a blinking color", [&] { int32_t h = new_page(0); write_page->color = 20; write_page->background_color = 2;P("blink"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 720252AA [blink||]");
    CHECK_TEXT("mode 0: print modes", [&] { int32_t h = new_page(0); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0); write_page->background_color = 2;P("m");} return state(h); }(), "e5 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 709203A8 [m||]");
    CHECK_TEXT("mode 0: the character widths", [&] { int32_t h = new_page(0); P(std::to_string(chrwidth('A')) + std::to_string(chrwidth(' ')) + std::to_string(chrwidth(200))); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A8B5EDD [888||]");
    CHECK_TEXT("mode 0: POS and CSRLIN", [&] { int32_t h = new_page(0); LOC(4, 7); P(std::to_string(func_pos(0)) + "," + std::to_string(func_csrlin())); return state(h); }(), "e0 x10 y4 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 C58B51A2 [||] [      7,4]");
    CHECK_TEXT("mode 0: LPOS", [&] { int32_t h = new_page(0); P(std::to_string(func_lpos(1))); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 FD9FBF14 [1||]");
    CHECK_TEXT("mode 0: a pending error", [&] { int32_t h = new_page(0); error(5);P("not printed");LOC(5, 5); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("mode 0: makefit", [&] { int32_t h = new_page(0); LOC(1, 37); N("12345"); LOC(3, 30); N("1234567890"); N("abc"); return state(h); }(), "e0 x43 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 834B508D [                                    12345||                             1234567890abc]");
    CHECK_TEXT("mode 0: makefit at the line's start and while holding", [&] { int32_t h = new_page(0); N("12");P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy");N("1234"); LOC(9, 1); N(std::string(90, 'n')); return state(h); }(), "e0 x11 y10 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 48F216EE [12yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy1234||] [nnnnnnnnnn]");
    CHECK_TEXT("mode 0: cursor moves at every edge", [&] { int32_t h = new_page(0); LOC(1, 1);P("\035\036");LOC(last_row(), last_col());P("\034\037");LOC(2, 1);P("\035");LOC(3, last_col());P("\034z"); return state(h); }(), "e0 x2 y4 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 F7891D5F [||] [z]");
    CHECK_TEXT("mode 0: cursor right at the bottom", [&] { int32_t h = new_page(0); qbg_sub_view_print(3, 5, 1); LOC(5, last_col());P("\034r"); return state(h); }(), "e0 x80 y5 hold1 rows3-5 view0,0,0,0 cs0 win0,0,0,0 04ACD7C3 [||] [                                                                               r]");
    CHECK_TEXT("mode 0: tab characters to the line's end", [&] { int32_t h = new_page(0); LOC(1, last_col() - 3);P("\011t\011u"); return state(h); }(), "e0 x10 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 95B07FC4 [|t       u|]");
    CHECK_TEXT("mode 0: form feed with VIEW PRINT", [&] { int32_t h = new_page(0); PL("x");qbg_sub_view_print(2, 4, 1);PL("y");P("\014z"); return state(h); }(), "e0 x2 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 5E8EA087 [x|z|]");
    CHECK_TEXT("mode 0: home with VIEW PRINT", [&] { int32_t h = new_page(0); qbg_sub_view_print(3, 6, 1); LOC(5, 5);P("\013h"); return state(h); }(), "e0 x2 y3 hold0 rows3-6 view0,0,0,0 cs0 win0,0,0,0 ECB9B0CD [||h]");
}

void check_mode_40() {
    // Each check runs on a new page of mode 40 and shows the page and its state.
    CHECK_TEXT("mode 40: print", [&] { int32_t h = new_page(40); P("hello"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 0893EF8F [hello||]");
    CHECK_TEXT("mode 40: print with a line end", [&] { int32_t h = new_page(40); PL("hello"); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 0893EF8F [hello||]");
    CHECK_TEXT("mode 40: an empty line", [&] { int32_t h = new_page(40); PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: two lines", [&] { int32_t h = new_page(40); PL("one");PL("two"); return state(h); }(), "e0 x1 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 318A9205 [one|two|]");
    CHECK_TEXT("mode 40: tabs", [&] { int32_t h = new_page(40); P("a");tab();P("b");tab();P("c"); return state(h); }(), "e0 x40 y1 hold1 rows1-24 view0,0,0,0 cs0 win0,0,0,0 5C19C991 [a             b                        c||]");
    CHECK_TEXT("mode 40: tabs to the line's end", [&] { int32_t h = new_page(40); for (int i = 0; i < 9; i++) { P("x");tab(); }P("end"); return state(h); }(), "e0 x4 y4 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 CE394576 [x             x                        x|x             x                        x|x             x                        x] [end]");
    CHECK_TEXT("mode 40: a tab at the line's end", [&] { int32_t h = new_page(40); LOC(1, 75); tab();P("t"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: a full line", [&] { int32_t h = new_page(40); P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"); return state(h); }(), "e0 x40 y1 hold1 rows1-24 view0,0,0,0 cs0 win0,0,0,0 07EE8685 [yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy||]");
    CHECK_TEXT("mode 40: a full line of 80", [&] { int32_t h = new_page(40); P("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"); return state(h); }(), "e0 x40 y2 hold1 rows1-24 view0,0,0,0 cs0 win0,0,0,0 C3197AC5 [zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz|zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz|]");
    CHECK_TEXT("mode 40: a line one too long", [&] { int32_t h = new_page(40); P("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); return state(h); }(), "e0 x2 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 FF0AA652 [wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww|wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww|w]");
    CHECK_TEXT("mode 40: a full line, then an empty print", [&] { int32_t h = new_page(40); P("vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv");PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 AB8636B5 [vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv||]");
    CHECK_TEXT("mode 40: a full line, then text", [&] { int32_t h = new_page(40); P("uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu");P("next"); return state(h); }(), "e0 x5 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 D607E6DA [uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu|next|]");
    CHECK_TEXT("mode 40: text that does not fit", [&] { int32_t h = new_page(40); P("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");P("bbbbbbbbbbbb"); return state(h); }(), "e0 x8 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4236C6D4 [aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbb|bbbbbbb|]");
    CHECK_TEXT("mode 40: the last row scrolls", [&] { int32_t h = new_page(40); for (int i = 0; i < 30; i++) PL("line");P("last"); return state(h); }(), "e0 x5 y24 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 212C1999 [line|line|line] [last]");
    CHECK_TEXT("mode 40: scroll from the last row", [&] { int32_t h = new_page(40); LOC(25, 1);PL("bottom");P("after"); return state(h); }(), "e0 x6 y24 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4E589076 [||] [after]");
    CHECK_TEXT("mode 40: bell", [&] { int32_t h = new_page(40); P("a\007b"); return state(h); }(), "e0 x3 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 48521242 [ab||]");
    CHECK_TEXT("mode 40: backspace", [&] { int32_t h = new_page(40); P("abc\010d"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4D5E7AAD [abc\010d||]");
    CHECK_TEXT("mode 40: backspace at the start of a row", [&] { int32_t h = new_page(40); LOC(2, 1);P("\010q"); return state(h); }(), "e0 x3 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 EF198234 [|\010q|]");
    CHECK_TEXT("mode 40: a tab character", [&] { int32_t h = new_page(40); P("a\011b"); return state(h); }(), "e0 x10 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 58A832E6 [a       b||]");
    CHECK_TEXT("mode 40: line feed", [&] { int32_t h = new_page(40); P("a\012b"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 0AE442E6 [a|b|]");
    CHECK_TEXT("mode 40: home", [&] { int32_t h = new_page(40); P("abc\013d"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 E6779BFC [dbc||]");
    CHECK_TEXT("mode 40: form feed", [&] { int32_t h = new_page(40); P("abc\014d"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 F88BDD61 [d||]");
    CHECK_TEXT("mode 40: carriage return", [&] { int32_t h = new_page(40); P("abc\015d"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 D67E0245 [abc|d|]");
    CHECK_TEXT("mode 40: cursor right, left, up, down", [&] { int32_t h = new_page(40); LOC(5, 5);P("a\034b\035\035c\036d\037\037e"); return state(h); }(), "e0 x9 y6 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 A1D99088 [||] [       e]");
    CHECK_TEXT("mode 40: cursor moves at the edges", [&] { int32_t h = new_page(40); LOC(1, 1);P("\035\036f");LOC(25, 40);P("\034\037g"); return state(h); }(), "e0 x40 y25 hold1 rows1-24 view0,0,0,0 cs0 win0,0,0,0 6CD647B8 [f||] [                                       g]");
    CHECK_TEXT("mode 40: control characters printed", [&] { int32_t h = new_page(40); sub__controlchr(2);P("a\007\010\011\012\015\034b");sub__controlchr(1); return state(h); }(), "e0 x9 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 0CB3E57B [a\007\010\011\012\015\034b||]");
    CHECK_TEXT("mode 40: _CONTROLCHR's value", [&] { int32_t h = new_page(40); sub__controlchr(2); P(std::to_string(func__controlchr())); sub__controlchr(1); P(std::to_string(func__controlchr())); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 DB432A11 [-10||]");
    CHECK_TEXT("mode 40: high characters", [&] { int32_t h = new_page(40); P("\260\261\262\263\264\265\266\267\270\271"); return state(h); }(), "e0 x11 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 951E9C1C [\260\261\262\263\264\265\266\267\270\271||]");
    CHECK_TEXT("mode 40: LOCATE", [&] { int32_t h = new_page(40); LOC(3, 4);P("here"); return state(h); }(), "e0 x8 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 ACF1F6B3 [||   here]");
    CHECK_TEXT("mode 40: LOCATE row only", [&] { int32_t h = new_page(40); LOC(3, 4); qbg_sub_locate(6, 0, 0, 0, 0, 1);P("row"); return state(h); }(), "e0 x7 y6 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 047997CF [||] [   row]");
    CHECK_TEXT("mode 40: LOCATE column only", [&] { int32_t h = new_page(40); LOC(3, 4); qbg_sub_locate(0, 9, 0, 0, 0, 2);P("col"); return state(h); }(), "e0 x12 y3 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 9F031F41 [||        col]");
    CHECK_TEXT("mode 40: LOCATE row 0", [&] { int32_t h = new_page(40); qbg_sub_locate(0, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: LOCATE past the last row", [&] { int32_t h = new_page(40); qbg_sub_locate(31, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: LOCATE past the last column", [&] { int32_t h = new_page(40); qbg_sub_locate(1, 81, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: LOCATE column 0", [&] { int32_t h = new_page(40); qbg_sub_locate(1, 0, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: LOCATE the cursor's shape", [&] { int32_t h = new_page(40); qbg_sub_locate(0, 0, 1, 2, 3, 28); P(std::to_string(write_page->cursor_show) + std::to_string(write_page->cursor_firstvalue) + std::to_string(write_page->cursor_lastvalue)); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 750A72F1 [123||]");
    CHECK_TEXT("mode 40: LOCATE a bad shape", [&] { int32_t h = new_page(40); qbg_sub_locate(0, 0, 2, 0, 0, 4); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: LOCATE a start of 32", [&] { int32_t h = new_page(40); qbg_sub_locate(0, 0, 1, 32, 3, 28); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: LOCATE the cursor only", [&] { int32_t h = new_page(40); qbg_sub_locate(0, 0, 0, 0, 0, 4); P(std::to_string(write_page->cursor_show)); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 DD586BB5 [0||]");
    CHECK_TEXT("mode 40: LOCATE outside VIEW PRINT", [&] { int32_t h = new_page(40); qbg_sub_view_print(5, 10, 1); LOC(2, 1); return state(h); }(), "e5 x1 y5 hold0 rows5-10 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||] []");
    CHECK_TEXT("mode 40: VIEW PRINT", [&] { int32_t h = new_page(40); qbg_sub_view_print(5, 10, 1);P("in"); return state(h); }(), "e0 x3 y5 hold0 rows5-10 view0,0,0,0 cs0 win0,0,0,0 603533CE [||] [in]");
    CHECK_TEXT("mode 40: VIEW PRINT scrolls", [&] { int32_t h = new_page(40); qbg_sub_view_print(5, 10, 1); for (int i = 0; i < 12; i++) PL("s"); return state(h); }(), "e0 x1 y10 hold0 rows5-10 view0,0,0,0 cs0 win0,0,0,0 27DBB4F6 [||] []");
    CHECK_TEXT("mode 40: VIEW PRINT, then VIEW PRINT", [&] { int32_t h = new_page(40); qbg_sub_view_print(5, 10, 1); qbg_sub_view_print(0, 0, 0);P("all"); return state(h); }(), "e0 x4 y1 hold0 rows1-25 view0,0,0,0 cs0 win0,0,0,0 CC8C8884 [all||]");
    CHECK_TEXT("mode 40: VIEW PRINT one row", [&] { int32_t h = new_page(40); qbg_sub_view_print(7, 7, 1);PL("a");PL("b"); return state(h); }(), "e0 x1 y7 hold0 rows7-7 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||] []");
    CHECK_TEXT("mode 40: VIEW PRINT 0", [&] { int32_t h = new_page(40); qbg_sub_view_print(0, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW PRINT past the last row", [&] { int32_t h = new_page(40); qbg_sub_view_print(5, 31, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW PRINT upside down", [&] { int32_t h = new_page(40); qbg_sub_view_print(10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: CLS", [&] { int32_t h = new_page(40); P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: CLS 0", [&] { int32_t h = new_page(40); P("text");sub_cls(0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: CLS 1", [&] { int32_t h = new_page(40); P("text");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 A1587190 [text||]");
    CHECK_TEXT("mode 40: CLS 2", [&] { int32_t h = new_page(40); P("text");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: CLS 3", [&] { int32_t h = new_page(40); sub_cls(3, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: CLS with a color", [&] { int32_t h = new_page(40); P("text");sub_cls(0, 3, 2); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 6ADF3025 [||]");
    CHECK_TEXT("mode 40: CLS 2 with a color", [&] { int32_t h = new_page(40); P("text");sub_cls(2, 5, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 5DD3C3A5 [||]");
    CHECK_TEXT("mode 40: CLS with VIEW PRINT", [&] { int32_t h = new_page(40); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 F6451B95 [one||]");
    CHECK_TEXT("mode 40: CLS 2 with VIEW PRINT", [&] { int32_t h = new_page(40); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 F6451B95 [one||]");
    CHECK_TEXT("mode 40: CLS 1 with VIEW PRINT", [&] { int32_t h = new_page(40); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 318A9205 [one|two|]");
    CHECK_TEXT("mode 40: CLS by its destination", [&] { int32_t h = new_page(40); P("text");sub_clsDest(0, 0, func__dest(), 4); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: CLS with a background", [&] { int32_t h = new_page(40); write_page->background_color = 1;P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 5A066BA5 [||]");
    CHECK_TEXT("mode 40: VIEW", [&] { int32_t h = new_page(40); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW with fill and border", [&] { int32_t h = new_page(40); qbg_sub_view(10, 10, 100, 80, 3, 4, 13); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW SCREEN", [&] { int32_t h = new_page(40); qbg_sub_view(10, 10, 100, 80, 2, 0, 7); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW, then CLS", [&] { int32_t h = new_page(40); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(0, 0, 0); return state(h); }(), "e5 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 A1587190 [text||]");
    CHECK_TEXT("mode 40: VIEW, then CLS 1", [&] { int32_t h = new_page(40); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(1, 0, 1); return state(h); }(), "e5 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 A1587190 [text||]");
    CHECK_TEXT("mode 40: VIEW, then VIEW", [&] { int32_t h = new_page(40); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_view(0, 0, 0, 0, 0, 0, 0); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW upside down", [&] { int32_t h = new_page(40); qbg_sub_view(100, 80, 10, 10, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW off the image", [&] { int32_t h = new_page(40); qbg_sub_view(-5, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW past the image", [&] { int32_t h = new_page(40); qbg_sub_view(10, 10, 1000, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW a border off the image", [&] { int32_t h = new_page(40); qbg_sub_view(0, 0, 50, 50, 1, 4, 9); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: WINDOW", [&] { int32_t h = new_page(40); qbg_sub_window(0, 0, 10, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: WINDOW SCREEN", [&] { int32_t h = new_page(40); qbg_sub_window(0, 0, 10, 10, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: WINDOW upside down", [&] { int32_t h = new_page(40); qbg_sub_window(10, 10, 0, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: WINDOW of no width", [&] { int32_t h = new_page(40); qbg_sub_window(5, 0, 5, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: WINDOW of no height", [&] { int32_t h = new_page(40); qbg_sub_window(0, 5, 10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: WINDOW, then WINDOW", [&] { int32_t h = new_page(40); qbg_sub_window(0, 0, 10, 10, 1); qbg_sub_window(0, 0, 0, 0, 0); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: VIEW, then WINDOW", [&] { int32_t h = new_page(40); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_window(-1, -1, 1, 1, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: WINDOW, then VIEW", [&] { int32_t h = new_page(40); qbg_sub_window(-1, -1, 1, 1, 1); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: colors", [&] { int32_t h = new_page(40); write_page->color = 14; write_page->background_color = 1;P("color"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4BBA68F3 [color||]");
    CHECK_TEXT("mode 40: a blinking color", [&] { int32_t h = new_page(40); write_page->color = 20; write_page->background_color = 2;P("blink"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 98651E0A [blink||]");
    CHECK_TEXT("mode 40: print modes", [&] { int32_t h = new_page(40); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0); write_page->background_color = 2;P("m");} return state(h); }(), "e5 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 E44A5908 [m||]");
    CHECK_TEXT("mode 40: the character widths", [&] { int32_t h = new_page(40); P(std::to_string(chrwidth('A')) + std::to_string(chrwidth(' ')) + std::to_string(chrwidth(200))); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 5DD13D7D [888||]");
    CHECK_TEXT("mode 40: POS and CSRLIN", [&] { int32_t h = new_page(40); LOC(4, 7); P(std::to_string(func_pos(0)) + "," + std::to_string(func_csrlin())); return state(h); }(), "e0 x10 y4 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 FC32ECC2 [||] [      7,4]");
    CHECK_TEXT("mode 40: LPOS", [&] { int32_t h = new_page(40); P(std::to_string(func_lpos(1))); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 690DA2F4 [1||]");
    CHECK_TEXT("mode 40: a pending error", [&] { int32_t h = new_page(40); error(5);P("not printed");LOC(5, 5); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7DCC3A5 [||]");
    CHECK_TEXT("mode 40: makefit", [&] { int32_t h = new_page(40); LOC(1, 37); N("12345"); LOC(3, 30); N("1234567890"); N("abc"); return state(h); }(), "e0 x4 y4 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 C92B9885 [|12345|                             1234567890] [abc]");
    CHECK_TEXT("mode 40: makefit at the line's start and while holding", [&] { int32_t h = new_page(40); N("12");P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy");N("1234"); LOC(9, 1); N(std::string(90, 'n')); return state(h); }(), "e0 x11 y11 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 D2B4C80E [12yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy|1234|] [nnnnnnnnnn]");
    CHECK_TEXT("mode 40: cursor moves at every edge", [&] { int32_t h = new_page(40); LOC(1, 1);P("\035\036");LOC(last_row(), last_col());P("\034\037");LOC(2, 1);P("\035");LOC(3, last_col());P("\034z"); return state(h); }(), "e0 x2 y4 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 A28C3F7F [||] [z]");
    CHECK_TEXT("mode 40: cursor right at the bottom", [&] { int32_t h = new_page(40); qbg_sub_view_print(3, 5, 1); LOC(5, last_col());P("\034r"); return state(h); }(), "e0 x40 y5 hold1 rows3-5 view0,0,0,0 cs0 win0,0,0,0 1FC84E63 [||] [                                       r]");
    CHECK_TEXT("mode 40: tab characters to the line's end", [&] { int32_t h = new_page(40); LOC(1, last_col() - 3);P("\011t\011u"); return state(h); }(), "e0 x10 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 7A591B64 [|t       u|]");
    CHECK_TEXT("mode 40: form feed with VIEW PRINT", [&] { int32_t h = new_page(40); PL("x");qbg_sub_view_print(2, 4, 1);PL("y");P("\014z"); return state(h); }(), "e0 x2 y2 hold0 rows2-4 view0,0,0,0 cs0 win0,0,0,0 CD9EAF27 [x|z|]");
    CHECK_TEXT("mode 40: home with VIEW PRINT", [&] { int32_t h = new_page(40); qbg_sub_view_print(3, 6, 1); LOC(5, 5);P("\013h"); return state(h); }(), "e0 x2 y3 hold0 rows3-6 view0,0,0,0 cs0 win0,0,0,0 8387C3ED [||h]");
}

void check_mode_13() {
    // Each check runs on a new page of mode 13 and shows the page and its state.
    CHECK_TEXT("mode 13: print", [&] { int32_t h = new_page(13); P("hello"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 B637EBC8");
    CHECK_TEXT("mode 13: print with a line end", [&] { int32_t h = new_page(13); PL("hello"); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 B637EBC8");
    CHECK_TEXT("mode 13: an empty line", [&] { int32_t h = new_page(13); PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: two lines", [&] { int32_t h = new_page(13); PL("one");PL("two"); return state(h); }(), "e0 x1 y3 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 8CEDB484");
    CHECK_TEXT("mode 13: tabs", [&] { int32_t h = new_page(13); P("a");tab();P("b");tab();P("c"); return state(h); }(), "e0 x40 y1 hold1 rows1-24 view0,0,319,199 cs0 win0,0,319,199 14E836AC");
    CHECK_TEXT("mode 13: tabs to the line's end", [&] { int32_t h = new_page(13); for (int i = 0; i < 9; i++) { P("x");tab(); }P("end"); return state(h); }(), "e0 x4 y4 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 DC14F01C");
    CHECK_TEXT("mode 13: a tab at the line's end", [&] { int32_t h = new_page(13); LOC(1, 75); tab();P("t"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: a full line", [&] { int32_t h = new_page(13); P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"); return state(h); }(), "e0 x40 y1 hold1 rows1-24 view0,0,319,199 cs0 win0,0,319,199 D54477B5");
    CHECK_TEXT("mode 13: a full line of 80", [&] { int32_t h = new_page(13); P("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"); return state(h); }(), "e0 x40 y2 hold1 rows1-24 view0,0,319,199 cs0 win0,0,319,199 218CFDA5");
    CHECK_TEXT("mode 13: a line one too long", [&] { int32_t h = new_page(13); P("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); return state(h); }(), "e0 x2 y3 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 4858E564");
    CHECK_TEXT("mode 13: a full line, then an empty print", [&] { int32_t h = new_page(13); P("vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv");PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 2C84B095");
    CHECK_TEXT("mode 13: a full line, then text", [&] { int32_t h = new_page(13); P("uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu");P("next"); return state(h); }(), "e0 x5 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 7B91E264");
    CHECK_TEXT("mode 13: text that does not fit", [&] { int32_t h = new_page(13); P("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");P("bbbbbbbbbbbb"); return state(h); }(), "e0 x8 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 0BE50E17");
    CHECK_TEXT("mode 13: the last row scrolls", [&] { int32_t h = new_page(13); for (int i = 0; i < 30; i++) PL("line");P("last"); return state(h); }(), "e0 x5 y24 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 6B7766E6");
    CHECK_TEXT("mode 13: scroll from the last row", [&] { int32_t h = new_page(13); LOC(25, 1);PL("bottom");P("after"); return state(h); }(), "e0 x6 y24 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 AC4988F9");
    CHECK_TEXT("mode 13: bell", [&] { int32_t h = new_page(13); P("a\007b"); return state(h); }(), "e0 x3 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 820D279E");
    CHECK_TEXT("mode 13: backspace", [&] { int32_t h = new_page(13); P("abc\010d"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 D067296B");
    CHECK_TEXT("mode 13: backspace at the start of a row", [&] { int32_t h = new_page(13); LOC(2, 1);P("\010q"); return state(h); }(), "e0 x3 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 760CAF33");
    CHECK_TEXT("mode 13: a tab character", [&] { int32_t h = new_page(13); P("a\011b"); return state(h); }(), "e0 x10 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 C9E5D17E");
    CHECK_TEXT("mode 13: line feed", [&] { int32_t h = new_page(13); P("a\012b"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 5527385A");
    CHECK_TEXT("mode 13: home", [&] { int32_t h = new_page(13); P("abc\013d"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 C771A579");
    CHECK_TEXT("mode 13: form feed", [&] { int32_t h = new_page(13); P("abc\014d"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 F0F76A1E");
    CHECK_TEXT("mode 13: carriage return", [&] { int32_t h = new_page(13); P("abc\015d"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 06AAD517");
    CHECK_TEXT("mode 13: cursor right, left, up, down", [&] { int32_t h = new_page(13); LOC(5, 5);P("a\034b\035\035c\036d\037\037e"); return state(h); }(), "e0 x9 y6 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 F8B6049F");
    CHECK_TEXT("mode 13: cursor moves at the edges", [&] { int32_t h = new_page(13); LOC(1, 1);P("\035\036f");LOC(25, 40);P("\034\037g"); return state(h); }(), "e0 x40 y25 hold1 rows1-24 view0,0,319,199 cs0 win0,0,319,199 A0B46A47");
    CHECK_TEXT("mode 13: control characters printed", [&] { int32_t h = new_page(13); sub__controlchr(2);P("a\007\010\011\012\015\034b");sub__controlchr(1); return state(h); }(), "e0 x9 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 9693525B");
    CHECK_TEXT("mode 13: _CONTROLCHR's value", [&] { int32_t h = new_page(13); sub__controlchr(2); P(std::to_string(func__controlchr())); sub__controlchr(1); P(std::to_string(func__controlchr())); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 1D071400");
    CHECK_TEXT("mode 13: high characters", [&] { int32_t h = new_page(13); P("\260\261\262\263\264\265\266\267\270\271"); return state(h); }(), "e0 x11 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 120B2DD1");
    CHECK_TEXT("mode 13: LOCATE", [&] { int32_t h = new_page(13); LOC(3, 4);P("here"); return state(h); }(), "e0 x8 y3 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 ECFD6722");
    CHECK_TEXT("mode 13: LOCATE row only", [&] { int32_t h = new_page(13); LOC(3, 4); qbg_sub_locate(6, 0, 0, 0, 0, 1);P("row"); return state(h); }(), "e0 x7 y6 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 05C0598E");
    CHECK_TEXT("mode 13: LOCATE column only", [&] { int32_t h = new_page(13); LOC(3, 4); qbg_sub_locate(0, 9, 0, 0, 0, 2);P("col"); return state(h); }(), "e0 x12 y3 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 206D32BA");
    CHECK_TEXT("mode 13: LOCATE row 0", [&] { int32_t h = new_page(13); qbg_sub_locate(0, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: LOCATE past the last row", [&] { int32_t h = new_page(13); qbg_sub_locate(31, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: LOCATE past the last column", [&] { int32_t h = new_page(13); qbg_sub_locate(1, 81, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: LOCATE column 0", [&] { int32_t h = new_page(13); qbg_sub_locate(1, 0, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: LOCATE the cursor's shape", [&] { int32_t h = new_page(13); qbg_sub_locate(0, 0, 1, 2, 3, 28); P(std::to_string(write_page->cursor_show) + std::to_string(write_page->cursor_firstvalue) + std::to_string(write_page->cursor_lastvalue)); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 892821BC");
    CHECK_TEXT("mode 13: LOCATE a bad shape", [&] { int32_t h = new_page(13); qbg_sub_locate(0, 0, 2, 0, 0, 4); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: LOCATE a start of 32", [&] { int32_t h = new_page(13); qbg_sub_locate(0, 0, 1, 32, 3, 28); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: LOCATE the cursor only", [&] { int32_t h = new_page(13); qbg_sub_locate(0, 0, 0, 0, 0, 4); P(std::to_string(write_page->cursor_show)); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 3110D71D");
    CHECK_TEXT("mode 13: LOCATE outside VIEW PRINT", [&] { int32_t h = new_page(13); qbg_sub_view_print(5, 10, 1); LOC(2, 1); return state(h); }(), "e5 x1 y5 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW PRINT", [&] { int32_t h = new_page(13); qbg_sub_view_print(5, 10, 1);P("in"); return state(h); }(), "e0 x3 y5 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 E65AD479");
    CHECK_TEXT("mode 13: VIEW PRINT scrolls", [&] { int32_t h = new_page(13); qbg_sub_view_print(5, 10, 1); for (int i = 0; i < 12; i++) PL("s"); return state(h); }(), "e0 x1 y10 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 FFD6745F");
    CHECK_TEXT("mode 13: VIEW PRINT, then VIEW PRINT", [&] { int32_t h = new_page(13); qbg_sub_view_print(5, 10, 1); qbg_sub_view_print(0, 0, 0);P("all"); return state(h); }(), "e0 x4 y1 hold0 rows1-25 view0,0,319,199 cs0 win0,0,319,199 2FDD18A3");
    CHECK_TEXT("mode 13: VIEW PRINT one row", [&] { int32_t h = new_page(13); qbg_sub_view_print(7, 7, 1);PL("a");PL("b"); return state(h); }(), "e0 x1 y7 hold0 rows7-7 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW PRINT 0", [&] { int32_t h = new_page(13); qbg_sub_view_print(0, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW PRINT past the last row", [&] { int32_t h = new_page(13); qbg_sub_view_print(5, 31, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW PRINT upside down", [&] { int32_t h = new_page(13); qbg_sub_view_print(10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS", [&] { int32_t h = new_page(13); P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS 0", [&] { int32_t h = new_page(13); P("text");sub_cls(0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS 1", [&] { int32_t h = new_page(13); P("text");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS 2", [&] { int32_t h = new_page(13); P("text");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS 3", [&] { int32_t h = new_page(13); sub_cls(3, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS with a color", [&] { int32_t h = new_page(13); P("text");sub_cls(0, 3, 2); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 C0B2AFC5");
    CHECK_TEXT("mode 13: CLS 2 with a color", [&] { int32_t h = new_page(13); P("text");sub_cls(2, 5, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 A8CA55C5");
    CHECK_TEXT("mode 13: CLS with VIEW PRINT", [&] { int32_t h = new_page(13); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS 2 with VIEW PRINT", [&] { int32_t h = new_page(13); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 068D756E");
    CHECK_TEXT("mode 13: CLS 1 with VIEW PRINT", [&] { int32_t h = new_page(13); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS by its destination", [&] { int32_t h = new_page(13); P("text");sub_clsDest(0, 0, func__dest(), 4); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: CLS with a background", [&] { int32_t h = new_page(13); write_page->background_color = 1;P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 2CC4FFC5");
    CHECK_TEXT("mode 13: VIEW", [&] { int32_t h = new_page(13); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs1 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW with fill and border", [&] { int32_t h = new_page(13); qbg_sub_view(10, 10, 100, 80, 3, 4, 13); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs1 win0,0,319,199 AD5C6DC0");
    CHECK_TEXT("mode 13: VIEW SCREEN", [&] { int32_t h = new_page(13); qbg_sub_view(10, 10, 100, 80, 2, 0, 7); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs1 win0,0,319,199 3758983F");
    CHECK_TEXT("mode 13: VIEW, then CLS", [&] { int32_t h = new_page(13); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs1 win0,0,319,199 205B6724");
    CHECK_TEXT("mode 13: VIEW, then CLS 1", [&] { int32_t h = new_page(13); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs1 win0,0,319,199 205B6724");
    CHECK_TEXT("mode 13: VIEW, then VIEW", [&] { int32_t h = new_page(13); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_view(0, 0, 0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW upside down", [&] { int32_t h = new_page(13); qbg_sub_view(100, 80, 10, 10, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs1 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW off the image", [&] { int32_t h = new_page(13); qbg_sub_view(-5, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW past the image", [&] { int32_t h = new_page(13); qbg_sub_view(10, 10, 1000, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW a border off the image", [&] { int32_t h = new_page(13); qbg_sub_view(0, 0, 50, 50, 1, 4, 9); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,50,50 cs1 win0,0,319,199 F9EADBE9");
    CHECK_TEXT("mode 13: WINDOW", [&] { int32_t h = new_page(13); qbg_sub_window(0, 0, 10, 10, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs2 win0,10,10,0 38C165C5");
    CHECK_TEXT("mode 13: WINDOW SCREEN", [&] { int32_t h = new_page(13); qbg_sub_window(0, 0, 10, 10, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs2 win0,0,10,10 38C165C5");
    CHECK_TEXT("mode 13: WINDOW upside down", [&] { int32_t h = new_page(13); qbg_sub_window(10, 10, 0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs2 win0,10,10,0 38C165C5");
    CHECK_TEXT("mode 13: WINDOW of no width", [&] { int32_t h = new_page(13); qbg_sub_window(5, 0, 5, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: WINDOW of no height", [&] { int32_t h = new_page(13); qbg_sub_window(0, 5, 10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: WINDOW, then WINDOW", [&] { int32_t h = new_page(13); qbg_sub_window(0, 0, 10, 10, 1); qbg_sub_window(0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: VIEW, then WINDOW", [&] { int32_t h = new_page(13); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_window(-1, -1, 1, 1, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs2 win-1,1,1,-1 38C165C5");
    CHECK_TEXT("mode 13: WINDOW, then VIEW", [&] { int32_t h = new_page(13); qbg_sub_window(-1, -1, 1, 1, 1); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-24 view10,10,100,80 cs2 win-1,1,1,-1 38C165C5");
    CHECK_TEXT("mode 13: colors", [&] { int32_t h = new_page(13); write_page->color = 14; write_page->background_color = 1;P("color"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 EFDA3C74");
    CHECK_TEXT("mode 13: a blinking color", [&] { int32_t h = new_page(13); write_page->color = 20; write_page->background_color = 2;P("blink"); return state(h); }(), "e0 x6 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 4D9D29C5");
    CHECK_TEXT("mode 13: print modes", [&] { int32_t h = new_page(13); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0); write_page->background_color = 2;P("m");} return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 EE343425");
    CHECK_TEXT("mode 13: the character widths", [&] { int32_t h = new_page(13); P(std::to_string(chrwidth('A')) + std::to_string(chrwidth(' ')) + std::to_string(chrwidth(200))); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 4C0E22C9");
    CHECK_TEXT("mode 13: POS and CSRLIN", [&] { int32_t h = new_page(13); LOC(4, 7); P(std::to_string(func_pos(0)) + "," + std::to_string(func_csrlin())); return state(h); }(), "e0 x10 y4 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 75C51383");
    CHECK_TEXT("mode 13: LPOS", [&] { int32_t h = new_page(13); P(std::to_string(func_lpos(1))); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 4DE039AA");
    CHECK_TEXT("mode 13: a pending error", [&] { int32_t h = new_page(13); error(5);P("not printed");LOC(5, 5); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 13: makefit", [&] { int32_t h = new_page(13); LOC(1, 37); N("12345"); LOC(3, 30); N("1234567890"); N("abc"); return state(h); }(), "e0 x4 y4 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 394B78F4");
    CHECK_TEXT("mode 13: makefit at the line's start and while holding", [&] { int32_t h = new_page(13); N("12");P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy");N("1234"); LOC(9, 1); N(std::string(90, 'n')); return state(h); }(), "e0 x11 y11 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 70033B18");
    CHECK_TEXT("mode 13: cursor moves at every edge", [&] { int32_t h = new_page(13); LOC(1, 1);P("\035\036");LOC(last_row(), last_col());P("\034\037");LOC(2, 1);P("\035");LOC(3, last_col());P("\034z"); return state(h); }(), "e0 x2 y4 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 8F985AB5");
    CHECK_TEXT("mode 13: cursor right at the bottom", [&] { int32_t h = new_page(13); qbg_sub_view_print(3, 5, 1); LOC(5, last_col());P("\034r"); return state(h); }(), "e0 x40 y5 hold1 rows3-5 view0,0,319,199 cs0 win0,0,319,199 F9F02627");
    CHECK_TEXT("mode 13: tab characters to the line's end", [&] { int32_t h = new_page(13); LOC(1, last_col() - 3);P("\011t\011u"); return state(h); }(), "e0 x10 y2 hold0 rows1-24 view0,0,319,199 cs0 win0,0,319,199 DF26CF23");
    CHECK_TEXT("mode 13: form feed with VIEW PRINT", [&] { int32_t h = new_page(13); PL("x");qbg_sub_view_print(2, 4, 1);PL("y");P("\014z"); return state(h); }(), "e0 x2 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 A31B5AB5");
    CHECK_TEXT("mode 13: home with VIEW PRINT", [&] { int32_t h = new_page(13); qbg_sub_view_print(3, 6, 1); LOC(5, 5);P("\013h"); return state(h); }(), "e0 x2 y3 hold0 rows3-6 view0,0,319,199 cs0 win0,0,319,199 8C512F74");
}

void check_mode_12() {
    // Each check runs on a new page of mode 12 and shows the page and its state.
    CHECK_TEXT("mode 12: print", [&] { int32_t h = new_page(12); P("hello"); return state(h); }(), "e0 x6 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 E5906ECF");
    CHECK_TEXT("mode 12: print with a line end", [&] { int32_t h = new_page(12); PL("hello"); return state(h); }(), "e0 x1 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 E5906ECF");
    CHECK_TEXT("mode 12: an empty line", [&] { int32_t h = new_page(12); PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: two lines", [&] { int32_t h = new_page(12); PL("one");PL("two"); return state(h); }(), "e0 x1 y3 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 126D08AD");
    CHECK_TEXT("mode 12: tabs", [&] { int32_t h = new_page(12); P("a");tab();P("b");tab();P("c"); return state(h); }(), "e0 x30 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 66EECD9D");
    CHECK_TEXT("mode 12: tabs to the line's end", [&] { int32_t h = new_page(12); for (int i = 0; i < 9; i++) { P("x");tab(); }P("end"); return state(h); }(), "e0 x46 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 994C7B02");
    CHECK_TEXT("mode 12: a tab at the line's end", [&] { int32_t h = new_page(12); LOC(1, 75); tab();P("t"); return state(h); }(), "e0 x80 y1 hold1 rows1-29 view0,0,639,479 cs0 win0,0,639,479 A3B3CC0D");
    CHECK_TEXT("mode 12: a full line", [&] { int32_t h = new_page(12); P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"); return state(h); }(), "e0 x41 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 0824C895");
    CHECK_TEXT("mode 12: a full line of 80", [&] { int32_t h = new_page(12); P("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"); return state(h); }(), "e0 x80 y1 hold1 rows1-29 view0,0,639,479 cs0 win0,0,639,479 DDE84F65");
    CHECK_TEXT("mode 12: a line one too long", [&] { int32_t h = new_page(12); P("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); return state(h); }(), "e0 x2 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 183B77D9");
    CHECK_TEXT("mode 12: a full line, then an empty print", [&] { int32_t h = new_page(12); P("vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv");PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 99E90875");
    CHECK_TEXT("mode 12: a full line, then text", [&] { int32_t h = new_page(12); P("uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu");P("next"); return state(h); }(), "e0 x45 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 A1D58F74");
    CHECK_TEXT("mode 12: text that does not fit", [&] { int32_t h = new_page(12); P("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");P("bbbbbbbbbbbb"); return state(h); }(), "e0 x48 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 2D352383");
    CHECK_TEXT("mode 12: the last row scrolls", [&] { int32_t h = new_page(12); for (int i = 0; i < 30; i++) PL("line");P("last"); return state(h); }(), "e0 x5 y29 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 0FFE47EF");
    CHECK_TEXT("mode 12: scroll from the last row", [&] { int32_t h = new_page(12); LOC(25, 1);PL("bottom");P("after"); return state(h); }(), "e0 x6 y26 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 572CECDE");
    CHECK_TEXT("mode 12: bell", [&] { int32_t h = new_page(12); P("a\007b"); return state(h); }(), "e0 x3 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 7C9AA923");
    CHECK_TEXT("mode 12: backspace", [&] { int32_t h = new_page(12); P("abc\010d"); return state(h); }(), "e0 x6 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 C2FCA10B");
    CHECK_TEXT("mode 12: backspace at the start of a row", [&] { int32_t h = new_page(12); LOC(2, 1);P("\010q"); return state(h); }(), "e0 x3 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 69A42F61");
    CHECK_TEXT("mode 12: a tab character", [&] { int32_t h = new_page(12); P("a\011b"); return state(h); }(), "e0 x10 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 07C02AA3");
    CHECK_TEXT("mode 12: line feed", [&] { int32_t h = new_page(12); P("a\012b"); return state(h); }(), "e0 x2 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 1CD19067");
    CHECK_TEXT("mode 12: home", [&] { int32_t h = new_page(12); P("abc\013d"); return state(h); }(), "e0 x2 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 31B4E84D");
    CHECK_TEXT("mode 12: form feed", [&] { int32_t h = new_page(12); P("abc\014d"); return state(h); }(), "e0 x2 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 667435DF");
    CHECK_TEXT("mode 12: carriage return", [&] { int32_t h = new_page(12); P("abc\015d"); return state(h); }(), "e0 x2 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 80B005B7");
    CHECK_TEXT("mode 12: cursor right, left, up, down", [&] { int32_t h = new_page(12); LOC(5, 5);P("a\034b\035\035c\036d\037\037e"); return state(h); }(), "e0 x9 y6 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 77F1B352");
    CHECK_TEXT("mode 12: cursor moves at the edges", [&] { int32_t h = new_page(12); LOC(1, 1);P("\035\036f");LOC(25, 40);P("\034\037g"); return state(h); }(), "e0 x42 y26 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 C8D65247");
    CHECK_TEXT("mode 12: control characters printed", [&] { int32_t h = new_page(12); sub__controlchr(2);P("a\007\010\011\012\015\034b");sub__controlchr(1); return state(h); }(), "e0 x9 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 CEC8C5E6");
    CHECK_TEXT("mode 12: _CONTROLCHR's value", [&] { int32_t h = new_page(12); sub__controlchr(2); P(std::to_string(func__controlchr())); sub__controlchr(1); P(std::to_string(func__controlchr())); return state(h); }(), "e0 x4 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 2A7940B1");
    CHECK_TEXT("mode 12: high characters", [&] { int32_t h = new_page(12); P("\260\261\262\263\264\265\266\267\270\271"); return state(h); }(), "e0 x11 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 004A025B");
    CHECK_TEXT("mode 12: LOCATE", [&] { int32_t h = new_page(12); LOC(3, 4);P("here"); return state(h); }(), "e0 x8 y3 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 71F0A640");
    CHECK_TEXT("mode 12: LOCATE row only", [&] { int32_t h = new_page(12); LOC(3, 4); qbg_sub_locate(6, 0, 0, 0, 0, 1);P("row"); return state(h); }(), "e0 x7 y6 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 F4318093");
    CHECK_TEXT("mode 12: LOCATE column only", [&] { int32_t h = new_page(12); LOC(3, 4); qbg_sub_locate(0, 9, 0, 0, 0, 2);P("col"); return state(h); }(), "e0 x12 y3 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 911139BA");
    CHECK_TEXT("mode 12: LOCATE row 0", [&] { int32_t h = new_page(12); qbg_sub_locate(0, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: LOCATE past the last row", [&] { int32_t h = new_page(12); qbg_sub_locate(31, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: LOCATE past the last column", [&] { int32_t h = new_page(12); qbg_sub_locate(1, 81, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: LOCATE column 0", [&] { int32_t h = new_page(12); qbg_sub_locate(1, 0, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: LOCATE the cursor's shape", [&] { int32_t h = new_page(12); qbg_sub_locate(0, 0, 1, 2, 3, 28); P(std::to_string(write_page->cursor_show) + std::to_string(write_page->cursor_firstvalue) + std::to_string(write_page->cursor_lastvalue)); return state(h); }(), "e0 x4 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 E458C9F2");
    CHECK_TEXT("mode 12: LOCATE a bad shape", [&] { int32_t h = new_page(12); qbg_sub_locate(0, 0, 2, 0, 0, 4); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: LOCATE a start of 32", [&] { int32_t h = new_page(12); qbg_sub_locate(0, 0, 1, 32, 3, 28); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: LOCATE the cursor only", [&] { int32_t h = new_page(12); qbg_sub_locate(0, 0, 0, 0, 0, 4); P(std::to_string(write_page->cursor_show)); return state(h); }(), "e0 x2 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 BDE81715");
    CHECK_TEXT("mode 12: LOCATE outside VIEW PRINT", [&] { int32_t h = new_page(12); qbg_sub_view_print(5, 10, 1); LOC(2, 1); return state(h); }(), "e5 x1 y5 hold0 rows5-10 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW PRINT", [&] { int32_t h = new_page(12); qbg_sub_view_print(5, 10, 1);P("in"); return state(h); }(), "e0 x3 y5 hold0 rows5-10 view0,0,639,479 cs0 win0,0,639,479 FAA03B5B");
    CHECK_TEXT("mode 12: VIEW PRINT scrolls", [&] { int32_t h = new_page(12); qbg_sub_view_print(5, 10, 1); for (int i = 0; i < 12; i++) PL("s"); return state(h); }(), "e0 x1 y10 hold0 rows5-10 view0,0,639,479 cs0 win0,0,639,479 10640910");
    CHECK_TEXT("mode 12: VIEW PRINT, then VIEW PRINT", [&] { int32_t h = new_page(12); qbg_sub_view_print(5, 10, 1); qbg_sub_view_print(0, 0, 0);P("all"); return state(h); }(), "e0 x4 y1 hold0 rows1-30 view0,0,639,479 cs0 win0,0,639,479 DCF2A86F");
    CHECK_TEXT("mode 12: VIEW PRINT one row", [&] { int32_t h = new_page(12); qbg_sub_view_print(7, 7, 1);PL("a");PL("b"); return state(h); }(), "e0 x1 y7 hold0 rows7-7 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW PRINT 0", [&] { int32_t h = new_page(12); qbg_sub_view_print(0, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW PRINT past the last row", [&] { int32_t h = new_page(12); qbg_sub_view_print(5, 31, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW PRINT upside down", [&] { int32_t h = new_page(12); qbg_sub_view_print(10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS", [&] { int32_t h = new_page(12); P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS 0", [&] { int32_t h = new_page(12); P("text");sub_cls(0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS 1", [&] { int32_t h = new_page(12); P("text");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS 2", [&] { int32_t h = new_page(12); P("text");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS 3", [&] { int32_t h = new_page(12); sub_cls(3, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS with a color", [&] { int32_t h = new_page(12); P("text");sub_cls(0, 3, 2); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 08C68DC5");
    CHECK_TEXT("mode 12: CLS 2 with a color", [&] { int32_t h = new_page(12); P("text");sub_cls(2, 5, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 46C0E5C5");
    CHECK_TEXT("mode 12: CLS with VIEW PRINT", [&] { int32_t h = new_page(12); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS 2 with VIEW PRINT", [&] { int32_t h = new_page(12); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,639,479 cs0 win0,0,639,479 8F779929");
    CHECK_TEXT("mode 12: CLS 1 with VIEW PRINT", [&] { int32_t h = new_page(12); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS by its destination", [&] { int32_t h = new_page(12); P("text");sub_clsDest(0, 0, func__dest(), 4); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: CLS with a background", [&] { int32_t h = new_page(12); write_page->background_color = 1;P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 74B80DC5");
    CHECK_TEXT("mode 12: VIEW", [&] { int32_t h = new_page(12); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs1 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW with fill and border", [&] { int32_t h = new_page(12); qbg_sub_view(10, 10, 100, 80, 3, 4, 13); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs1 win0,0,639,479 4360DAC0");
    CHECK_TEXT("mode 12: VIEW SCREEN", [&] { int32_t h = new_page(12); qbg_sub_view(10, 10, 100, 80, 2, 0, 7); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs1 win0,0,639,479 0A1D363F");
    CHECK_TEXT("mode 12: VIEW, then CLS", [&] { int32_t h = new_page(12); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs1 win0,0,639,479 E8662168");
    CHECK_TEXT("mode 12: VIEW, then CLS 1", [&] { int32_t h = new_page(12); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs1 win0,0,639,479 E8662168");
    CHECK_TEXT("mode 12: VIEW, then VIEW", [&] { int32_t h = new_page(12); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_view(0, 0, 0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW upside down", [&] { int32_t h = new_page(12); qbg_sub_view(100, 80, 10, 10, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs1 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW off the image", [&] { int32_t h = new_page(12); qbg_sub_view(-5, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW past the image", [&] { int32_t h = new_page(12); qbg_sub_view(10, 10, 1000, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW a border off the image", [&] { int32_t h = new_page(12); qbg_sub_view(0, 0, 50, 50, 1, 4, 9); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,50,50 cs1 win0,0,639,479 E7DF1FE9");
    CHECK_TEXT("mode 12: WINDOW", [&] { int32_t h = new_page(12); qbg_sub_window(0, 0, 10, 10, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs2 win0,10,10,0 B6005DC5");
    CHECK_TEXT("mode 12: WINDOW SCREEN", [&] { int32_t h = new_page(12); qbg_sub_window(0, 0, 10, 10, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs2 win0,0,10,10 B6005DC5");
    CHECK_TEXT("mode 12: WINDOW upside down", [&] { int32_t h = new_page(12); qbg_sub_window(10, 10, 0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs2 win0,10,10,0 B6005DC5");
    CHECK_TEXT("mode 12: WINDOW of no width", [&] { int32_t h = new_page(12); qbg_sub_window(5, 0, 5, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: WINDOW of no height", [&] { int32_t h = new_page(12); qbg_sub_window(0, 5, 10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: WINDOW, then WINDOW", [&] { int32_t h = new_page(12); qbg_sub_window(0, 0, 10, 10, 1); qbg_sub_window(0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: VIEW, then WINDOW", [&] { int32_t h = new_page(12); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_window(-1, -1, 1, 1, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs2 win-1,1,1,-1 B6005DC5");
    CHECK_TEXT("mode 12: WINDOW, then VIEW", [&] { int32_t h = new_page(12); qbg_sub_window(-1, -1, 1, 1, 1); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-29 view10,10,100,80 cs2 win-1,1,1,-1 B6005DC5");
    CHECK_TEXT("mode 12: colors", [&] { int32_t h = new_page(12); write_page->color = 14; write_page->background_color = 1;P("color"); return state(h); }(), "e0 x6 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 98C23C18");
    CHECK_TEXT("mode 12: a blinking color", [&] { int32_t h = new_page(12); write_page->color = 20; write_page->background_color = 2;P("blink"); return state(h); }(), "e0 x6 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 3EFDAF13");
    CHECK_TEXT("mode 12: print modes", [&] { int32_t h = new_page(12); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0); write_page->background_color = 2;P("m");} return state(h); }(), "e0 x4 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 32A1E9BD");
    CHECK_TEXT("mode 12: the character widths", [&] { int32_t h = new_page(12); P(std::to_string(chrwidth('A')) + std::to_string(chrwidth(' ')) + std::to_string(chrwidth(200))); return state(h); }(), "e0 x4 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 C9B07AF4");
    CHECK_TEXT("mode 12: POS and CSRLIN", [&] { int32_t h = new_page(12); LOC(4, 7); P(std::to_string(func_pos(0)) + "," + std::to_string(func_csrlin())); return state(h); }(), "e0 x10 y4 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 8DD637FE");
    CHECK_TEXT("mode 12: LPOS", [&] { int32_t h = new_page(12); P(std::to_string(func_lpos(1))); return state(h); }(), "e0 x2 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 879297C8");
    CHECK_TEXT("mode 12: a pending error", [&] { int32_t h = new_page(12); error(5);P("not printed");LOC(5, 5); return state(h); }(), "e5 x1 y1 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 B6005DC5");
    CHECK_TEXT("mode 12: makefit", [&] { int32_t h = new_page(12); LOC(1, 37); N("12345"); LOC(3, 30); N("1234567890"); N("abc"); return state(h); }(), "e0 x43 y3 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 FED9A966");
    CHECK_TEXT("mode 12: makefit at the line's start and while holding", [&] { int32_t h = new_page(12); N("12");P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy");N("1234"); LOC(9, 1); N(std::string(90, 'n')); return state(h); }(), "e0 x11 y10 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 49FC58F9");
    CHECK_TEXT("mode 12: cursor moves at every edge", [&] { int32_t h = new_page(12); LOC(1, 1);P("\035\036");LOC(last_row(), last_col());P("\034\037");LOC(2, 1);P("\035");LOC(3, last_col());P("\034z"); return state(h); }(), "e0 x2 y4 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 68D452E7");
    CHECK_TEXT("mode 12: cursor right at the bottom", [&] { int32_t h = new_page(12); qbg_sub_view_print(3, 5, 1); LOC(5, last_col());P("\034r"); return state(h); }(), "e0 x80 y5 hold1 rows3-5 view0,0,639,479 cs0 win0,0,639,479 7C3557AB");
    CHECK_TEXT("mode 12: tab characters to the line's end", [&] { int32_t h = new_page(12); LOC(1, last_col() - 3);P("\011t\011u"); return state(h); }(), "e0 x10 y2 hold0 rows1-29 view0,0,639,479 cs0 win0,0,639,479 98085768");
    CHECK_TEXT("mode 12: form feed with VIEW PRINT", [&] { int32_t h = new_page(12); PL("x");qbg_sub_view_print(2, 4, 1);PL("y");P("\014z"); return state(h); }(), "e0 x2 y2 hold0 rows2-4 view0,0,639,479 cs0 win0,0,639,479 8342D2E7");
    CHECK_TEXT("mode 12: home with VIEW PRINT", [&] { int32_t h = new_page(12); qbg_sub_view_print(3, 6, 1); LOC(5, 5);P("\013h"); return state(h); }(), "e0 x2 y3 hold0 rows3-6 view0,0,639,479 cs0 win0,0,639,479 D27CF76E");
}

void check_mode_256() {
    // Each check runs on a new page of mode 256 and shows the page and its state.
    CHECK_TEXT("mode 256: print", [&] { int32_t h = new_page(256); P("hello"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E9332CCF");
    CHECK_TEXT("mode 256: print with a line end", [&] { int32_t h = new_page(256); PL("hello"); return state(h); }(), "e0 x1 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E9332CCF");
    CHECK_TEXT("mode 256: an empty line", [&] { int32_t h = new_page(256); PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: two lines", [&] { int32_t h = new_page(256); PL("one");PL("two"); return state(h); }(), "e0 x1 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 897443AD");
    CHECK_TEXT("mode 256: tabs", [&] { int32_t h = new_page(256); P("a");tab();P("b");tab();P("c"); return state(h); }(), "e0 x40 y1 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 A7A5621D");
    CHECK_TEXT("mode 256: tabs to the line's end", [&] { int32_t h = new_page(256); for (int i = 0; i < 9; i++) { P("x");tab(); }P("end"); return state(h); }(), "e0 x4 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 9D6D6A2A");
    CHECK_TEXT("mode 256: a tab at the line's end", [&] { int32_t h = new_page(256); LOC(1, 75); tab();P("t"); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: a full line", [&] { int32_t h = new_page(256); P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"); return state(h); }(), "e0 x40 y1 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 6E17D095");
    CHECK_TEXT("mode 256: a full line of 80", [&] { int32_t h = new_page(256); P("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"); return state(h); }(), "e0 x40 y2 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 14726765");
    CHECK_TEXT("mode 256: a line one too long", [&] { int32_t h = new_page(256); P("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); return state(h); }(), "e0 x2 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 1A8101D9");
    CHECK_TEXT("mode 256: a full line, then an empty print", [&] { int32_t h = new_page(256); P("vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv");PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 2FEF4075");
    CHECK_TEXT("mode 256: a full line, then text", [&] { int32_t h = new_page(256); P("uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu");P("next"); return state(h); }(), "e0 x5 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 EA00ECB4");
    CHECK_TEXT("mode 256: text that does not fit", [&] { int32_t h = new_page(256); P("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");P("bbbbbbbbbbbb"); return state(h); }(), "e0 x8 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 6AE4DA07");
    CHECK_TEXT("mode 256: the last row scrolls", [&] { int32_t h = new_page(256); for (int i = 0; i < 30; i++) PL("line");P("last"); return state(h); }(), "e0 x5 y11 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 3195FE83");
    CHECK_TEXT("mode 256: scroll from the last row", [&] { int32_t h = new_page(256); LOC(25, 1);PL("bottom");P("after"); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: bell", [&] { int32_t h = new_page(256); P("a\007b"); return state(h); }(), "e0 x3 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 84C13823");
    CHECK_TEXT("mode 256: backspace", [&] { int32_t h = new_page(256); P("abc\010d"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 F09D7D0B");
    CHECK_TEXT("mode 256: backspace at the start of a row", [&] { int32_t h = new_page(256); LOC(2, 1);P("\010q"); return state(h); }(), "e0 x3 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 67053161");
    CHECK_TEXT("mode 256: a tab character", [&] { int32_t h = new_page(256); P("a\011b"); return state(h); }(), "e0 x10 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 04CB19A3");
    CHECK_TEXT("mode 256: line feed", [&] { int32_t h = new_page(256); P("a\012b"); return state(h); }(), "e0 x2 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 670E3767");
    CHECK_TEXT("mode 256: home", [&] { int32_t h = new_page(256); P("abc\013d"); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 D956024D");
    CHECK_TEXT("mode 256: form feed", [&] { int32_t h = new_page(256); P("abc\014d"); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E96A3CDF");
    CHECK_TEXT("mode 256: carriage return", [&] { int32_t h = new_page(256); P("abc\015d"); return state(h); }(), "e0 x2 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E46DE5B7");
    CHECK_TEXT("mode 256: cursor right, left, up, down", [&] { int32_t h = new_page(256); LOC(5, 5);P("a\034b\035\035c\036d\037\037e"); return state(h); }(), "e0 x9 y6 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 CD925852");
    CHECK_TEXT("mode 256: cursor moves at the edges", [&] { int32_t h = new_page(256); LOC(1, 1);P("\035\036f");LOC(25, 40);P("\034\037g"); return state(h); }(), "e5 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 0FFFA2F9");
    CHECK_TEXT("mode 256: control characters printed", [&] { int32_t h = new_page(256); sub__controlchr(2);P("a\007\010\011\012\015\034b");sub__controlchr(1); return state(h); }(), "e0 x9 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 67FD61E6");
    CHECK_TEXT("mode 256: _CONTROLCHR's value", [&] { int32_t h = new_page(256); sub__controlchr(2); P(std::to_string(func__controlchr())); sub__controlchr(1); P(std::to_string(func__controlchr())); return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 04CFA2B1");
    CHECK_TEXT("mode 256: high characters", [&] { int32_t h = new_page(256); P("\260\261\262\263\264\265\266\267\270\271"); return state(h); }(), "e0 x11 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 0688905B");
    CHECK_TEXT("mode 256: LOCATE", [&] { int32_t h = new_page(256); LOC(3, 4);P("here"); return state(h); }(), "e0 x8 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 D4B63C40");
    CHECK_TEXT("mode 256: LOCATE row only", [&] { int32_t h = new_page(256); LOC(3, 4); qbg_sub_locate(6, 0, 0, 0, 0, 1);P("row"); return state(h); }(), "e0 x7 y6 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 C2472593");
    CHECK_TEXT("mode 256: LOCATE column only", [&] { int32_t h = new_page(256); LOC(3, 4); qbg_sub_locate(0, 9, 0, 0, 0, 2);P("col"); return state(h); }(), "e0 x12 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 25A30BBA");
    CHECK_TEXT("mode 256: LOCATE row 0", [&] { int32_t h = new_page(256); qbg_sub_locate(0, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: LOCATE past the last row", [&] { int32_t h = new_page(256); qbg_sub_locate(31, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: LOCATE past the last column", [&] { int32_t h = new_page(256); qbg_sub_locate(1, 81, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: LOCATE column 0", [&] { int32_t h = new_page(256); qbg_sub_locate(1, 0, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: LOCATE the cursor's shape", [&] { int32_t h = new_page(256); qbg_sub_locate(0, 0, 1, 2, 3, 28); P(std::to_string(write_page->cursor_show) + std::to_string(write_page->cursor_firstvalue) + std::to_string(write_page->cursor_lastvalue)); return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E67876F2");
    CHECK_TEXT("mode 256: LOCATE a bad shape", [&] { int32_t h = new_page(256); qbg_sub_locate(0, 0, 2, 0, 0, 4); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: LOCATE a start of 32", [&] { int32_t h = new_page(256); qbg_sub_locate(0, 0, 1, 32, 3, 28); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: LOCATE the cursor only", [&] { int32_t h = new_page(256); qbg_sub_locate(0, 0, 0, 0, 0, 4); P(std::to_string(write_page->cursor_show)); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 3B60EF15");
    CHECK_TEXT("mode 256: LOCATE outside VIEW PRINT", [&] { int32_t h = new_page(256); qbg_sub_view_print(5, 10, 1); LOC(2, 1); return state(h); }(), "e5 x1 y5 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW PRINT", [&] { int32_t h = new_page(256); qbg_sub_view_print(5, 10, 1);P("in"); return state(h); }(), "e0 x3 y5 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 38E8D95B");
    CHECK_TEXT("mode 256: VIEW PRINT scrolls", [&] { int32_t h = new_page(256); qbg_sub_view_print(5, 10, 1); for (int i = 0; i < 12; i++) PL("s"); return state(h); }(), "e0 x1 y10 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 1ABFFD10");
    CHECK_TEXT("mode 256: VIEW PRINT, then VIEW PRINT", [&] { int32_t h = new_page(256); qbg_sub_view_print(5, 10, 1); qbg_sub_view_print(0, 0, 0);P("all"); return state(h); }(), "e0 x4 y1 hold0 rows1-12 view0,0,319,199 cs0 win0,0,319,199 0DCF646F");
    CHECK_TEXT("mode 256: VIEW PRINT one row", [&] { int32_t h = new_page(256); qbg_sub_view_print(7, 7, 1);PL("a");PL("b"); return state(h); }(), "e0 x1 y7 hold0 rows7-7 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW PRINT 0", [&] { int32_t h = new_page(256); qbg_sub_view_print(0, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW PRINT past the last row", [&] { int32_t h = new_page(256); qbg_sub_view_print(5, 31, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW PRINT upside down", [&] { int32_t h = new_page(256); qbg_sub_view_print(10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS", [&] { int32_t h = new_page(256); P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS 0", [&] { int32_t h = new_page(256); P("text");sub_cls(0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS 1", [&] { int32_t h = new_page(256); P("text");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS 2", [&] { int32_t h = new_page(256); P("text");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS 3", [&] { int32_t h = new_page(256); sub_cls(3, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS with a color", [&] { int32_t h = new_page(256); P("text");sub_cls(0, 3, 2); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 C0B2AFC5");
    CHECK_TEXT("mode 256: CLS 2 with a color", [&] { int32_t h = new_page(256); P("text");sub_cls(2, 5, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 58D441C5");
    CHECK_TEXT("mode 256: CLS with VIEW PRINT", [&] { int32_t h = new_page(256); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS 2 with VIEW PRINT", [&] { int32_t h = new_page(256); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 DC09E529");
    CHECK_TEXT("mode 256: CLS 1 with VIEW PRINT", [&] { int32_t h = new_page(256); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS by its destination", [&] { int32_t h = new_page(256); P("text");sub_clsDest(0, 0, func__dest(), 4); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: CLS with a background", [&] { int32_t h = new_page(256); write_page->background_color = 1;P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 2CC4FFC5");
    CHECK_TEXT("mode 256: VIEW", [&] { int32_t h = new_page(256); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW with fill and border", [&] { int32_t h = new_page(256); qbg_sub_view(10, 10, 100, 80, 3, 4, 13); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 AD5C6DC0");
    CHECK_TEXT("mode 256: VIEW SCREEN", [&] { int32_t h = new_page(256); qbg_sub_view(10, 10, 100, 80, 2, 0, 7); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 3758983F");
    CHECK_TEXT("mode 256: VIEW, then CLS", [&] { int32_t h = new_page(256); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 43D85F68");
    CHECK_TEXT("mode 256: VIEW, then CLS 1", [&] { int32_t h = new_page(256); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 43D85F68");
    CHECK_TEXT("mode 256: VIEW, then VIEW", [&] { int32_t h = new_page(256); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_view(0, 0, 0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW upside down", [&] { int32_t h = new_page(256); qbg_sub_view(100, 80, 10, 10, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW off the image", [&] { int32_t h = new_page(256); qbg_sub_view(-5, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW past the image", [&] { int32_t h = new_page(256); qbg_sub_view(10, 10, 1000, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW a border off the image", [&] { int32_t h = new_page(256); qbg_sub_view(0, 0, 50, 50, 1, 4, 9); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,50,50 cs1 win0,0,319,199 F9EADBE9");
    CHECK_TEXT("mode 256: WINDOW", [&] { int32_t h = new_page(256); qbg_sub_window(0, 0, 10, 10, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs2 win0,10,10,0 38C165C5");
    CHECK_TEXT("mode 256: WINDOW SCREEN", [&] { int32_t h = new_page(256); qbg_sub_window(0, 0, 10, 10, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs2 win0,0,10,10 38C165C5");
    CHECK_TEXT("mode 256: WINDOW upside down", [&] { int32_t h = new_page(256); qbg_sub_window(10, 10, 0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs2 win0,10,10,0 38C165C5");
    CHECK_TEXT("mode 256: WINDOW of no width", [&] { int32_t h = new_page(256); qbg_sub_window(5, 0, 5, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: WINDOW of no height", [&] { int32_t h = new_page(256); qbg_sub_window(0, 5, 10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: WINDOW, then WINDOW", [&] { int32_t h = new_page(256); qbg_sub_window(0, 0, 10, 10, 1); qbg_sub_window(0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: VIEW, then WINDOW", [&] { int32_t h = new_page(256); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_window(-1, -1, 1, 1, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs2 win-1,1,1,-1 38C165C5");
    CHECK_TEXT("mode 256: WINDOW, then VIEW", [&] { int32_t h = new_page(256); qbg_sub_window(-1, -1, 1, 1, 1); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs2 win-1,1,1,-1 38C165C5");
    CHECK_TEXT("mode 256: colors", [&] { int32_t h = new_page(256); write_page->color = 14; write_page->background_color = 1;P("color"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 ED0F6718");
    CHECK_TEXT("mode 256: a blinking color", [&] { int32_t h = new_page(256); write_page->color = 20; write_page->background_color = 2;P("blink"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 F7783543");
    CHECK_TEXT("mode 256: print modes", [&] { int32_t h = new_page(256); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0); write_page->background_color = 2;P("m");} return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 C5DBB9BD");
    CHECK_TEXT("mode 256: the character widths", [&] { int32_t h = new_page(256); P(std::to_string(chrwidth('A')) + std::to_string(chrwidth(' ')) + std::to_string(chrwidth(200))); return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 35A877F4");
    CHECK_TEXT("mode 256: POS and CSRLIN", [&] { int32_t h = new_page(256); LOC(4, 7); P(std::to_string(func_pos(0)) + "," + std::to_string(func_csrlin())); return state(h); }(), "e0 x10 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 56CC8DFE");
    CHECK_TEXT("mode 256: LPOS", [&] { int32_t h = new_page(256); P(std::to_string(func_lpos(1))); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 F00C64C8");
    CHECK_TEXT("mode 256: a pending error", [&] { int32_t h = new_page(256); error(5);P("not printed");LOC(5, 5); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 38C165C5");
    CHECK_TEXT("mode 256: makefit", [&] { int32_t h = new_page(256); LOC(1, 37); N("12345"); LOC(3, 30); N("1234567890"); N("abc"); return state(h); }(), "e0 x4 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 363456B6");
    CHECK_TEXT("mode 256: makefit at the line's start and while holding", [&] { int32_t h = new_page(256); N("12");P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy");N("1234"); LOC(9, 1); N(std::string(90, 'n')); return state(h); }(), "e0 x11 y11 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 AD26E0E5");
    CHECK_TEXT("mode 256: cursor moves at every edge", [&] { int32_t h = new_page(256); LOC(1, 1);P("\035\036");LOC(last_row(), last_col());P("\034\037");LOC(2, 1);P("\035");LOC(3, last_col());P("\034z"); return state(h); }(), "e0 x2 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 20D164E7");
    CHECK_TEXT("mode 256: cursor right at the bottom", [&] { int32_t h = new_page(256); qbg_sub_view_print(3, 5, 1); LOC(5, last_col());P("\034r"); return state(h); }(), "e0 x40 y5 hold1 rows3-5 view0,0,319,199 cs0 win0,0,319,199 978724AB");
    CHECK_TEXT("mode 256: tab characters to the line's end", [&] { int32_t h = new_page(256); LOC(1, last_col() - 3);P("\011t\011u"); return state(h); }(), "e0 x10 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 D7436F68");
    CHECK_TEXT("mode 256: form feed with VIEW PRINT", [&] { int32_t h = new_page(256); PL("x");qbg_sub_view_print(2, 4, 1);PL("y");P("\014z"); return state(h); }(), "e0 x2 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 3A48A4E7");
    CHECK_TEXT("mode 256: home with VIEW PRINT", [&] { int32_t h = new_page(256); qbg_sub_view_print(3, 6, 1); LOC(5, 5);P("\013h"); return state(h); }(), "e0 x2 y3 hold0 rows3-6 view0,0,319,199 cs0 win0,0,319,199 1898A06E");
}

void check_mode_32() {
    // Each check runs on a new page of mode 32 and shows the page and its state.
    CHECK_TEXT("mode 32: print", [&] { int32_t h = new_page(32); P("hello"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 91B617DD");
    CHECK_TEXT("mode 32: print with a line end", [&] { int32_t h = new_page(32); PL("hello"); return state(h); }(), "e0 x1 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 91B617DD");
    CHECK_TEXT("mode 32: an empty line", [&] { int32_t h = new_page(32); PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: two lines", [&] { int32_t h = new_page(32); PL("one");PL("two"); return state(h); }(), "e0 x1 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 5B861385");
    CHECK_TEXT("mode 32: tabs", [&] { int32_t h = new_page(32); P("a");tab();P("b");tab();P("c"); return state(h); }(), "e0 x40 y1 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 015EB685");
    CHECK_TEXT("mode 32: tabs to the line's end", [&] { int32_t h = new_page(32); for (int i = 0; i < 9; i++) { P("x");tab(); }P("end"); return state(h); }(), "e0 x4 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 8827F3DC");
    CHECK_TEXT("mode 32: a tab at the line's end", [&] { int32_t h = new_page(32); LOC(1, 75); tab();P("t"); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: a full line", [&] { int32_t h = new_page(32); P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"); return state(h); }(), "e0 x40 y1 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 177B7005");
    CHECK_TEXT("mode 32: a full line of 80", [&] { int32_t h = new_page(32); P("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"); return state(h); }(), "e0 x40 y2 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 BFD06045");
    CHECK_TEXT("mode 32: a line one too long", [&] { int32_t h = new_page(32); P("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); return state(h); }(), "e0 x2 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E7D81135");
    CHECK_TEXT("mode 32: a full line, then an empty print", [&] { int32_t h = new_page(32); P("vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv");PL(""); return state(h); }(), "e0 x1 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 20EFEC85");
    CHECK_TEXT("mode 32: a full line, then text", [&] { int32_t h = new_page(32); P("uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu");P("next"); return state(h); }(), "e0 x5 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 2F1DF3D4");
    CHECK_TEXT("mode 32: text that does not fit", [&] { int32_t h = new_page(32); P("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");P("bbbbbbbbbbbb"); return state(h); }(), "e0 x8 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 217565FD");
    CHECK_TEXT("mode 32: the last row scrolls", [&] { int32_t h = new_page(32); for (int i = 0; i < 30; i++) PL("line");P("last"); return state(h); }(), "e0 x5 y11 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 9A6413CD");
    CHECK_TEXT("mode 32: scroll from the last row", [&] { int32_t h = new_page(32); LOC(25, 1);PL("bottom");P("after"); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: bell", [&] { int32_t h = new_page(32); P("a\007b"); return state(h); }(), "e0 x3 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 3202BF4D");
    CHECK_TEXT("mode 32: backspace", [&] { int32_t h = new_page(32); P("abc\010d"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 04E02F8D");
    CHECK_TEXT("mode 32: backspace at the start of a row", [&] { int32_t h = new_page(32); LOC(2, 1);P("\010q"); return state(h); }(), "e0 x3 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 1C7FC935");
    CHECK_TEXT("mode 32: a tab character", [&] { int32_t h = new_page(32); P("a\011b"); return state(h); }(), "e0 x10 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 A5D85ECD");
    CHECK_TEXT("mode 32: line feed", [&] { int32_t h = new_page(32); P("a\012b"); return state(h); }(), "e0 x2 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 00DED23D");
    CHECK_TEXT("mode 32: home", [&] { int32_t h = new_page(32); P("abc\013d"); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 CAE15205");
    CHECK_TEXT("mode 32: form feed", [&] { int32_t h = new_page(32); P("abc\014d"); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 28A9F31D");
    CHECK_TEXT("mode 32: carriage return", [&] { int32_t h = new_page(32); P("abc\015d"); return state(h); }(), "e0 x2 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 569DE0DD");
    CHECK_TEXT("mode 32: cursor right, left, up, down", [&] { int32_t h = new_page(32); LOC(5, 5);P("a\034b\035\035c\036d\037\037e"); return state(h); }(), "e0 x9 y6 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 36E5D2FC");
    CHECK_TEXT("mode 32: cursor moves at the edges", [&] { int32_t h = new_page(32); LOC(1, 1);P("\035\036f");LOC(25, 40);P("\034\037g"); return state(h); }(), "e5 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 8B741AD5");
    CHECK_TEXT("mode 32: control characters printed", [&] { int32_t h = new_page(32); sub__controlchr(2);P("a\007\010\011\012\015\034b");sub__controlchr(1); return state(h); }(), "e0 x9 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E49285EC");
    CHECK_TEXT("mode 32: _CONTROLCHR's value", [&] { int32_t h = new_page(32); sub__controlchr(2); P(std::to_string(func__controlchr())); sub__controlchr(1); P(std::to_string(func__controlchr())); return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 2DB7EEB5");
    CHECK_TEXT("mode 32: high characters", [&] { int32_t h = new_page(32); P("\260\261\262\263\264\265\266\267\270\271"); return state(h); }(), "e0 x11 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E8B99D6D");
    CHECK_TEXT("mode 32: LOCATE", [&] { int32_t h = new_page(32); LOC(3, 4);P("here"); return state(h); }(), "e0 x8 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 B52B5A04");
    CHECK_TEXT("mode 32: LOCATE row only", [&] { int32_t h = new_page(32); LOC(3, 4); qbg_sub_locate(6, 0, 0, 0, 0, 1);P("row"); return state(h); }(), "e0 x7 y6 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 9909022D");
    CHECK_TEXT("mode 32: LOCATE column only", [&] { int32_t h = new_page(32); LOC(3, 4); qbg_sub_locate(0, 9, 0, 0, 0, 2);P("col"); return state(h); }(), "e0 x12 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 B31E825C");
    CHECK_TEXT("mode 32: LOCATE row 0", [&] { int32_t h = new_page(32); qbg_sub_locate(0, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: LOCATE past the last row", [&] { int32_t h = new_page(32); qbg_sub_locate(31, 1, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: LOCATE past the last column", [&] { int32_t h = new_page(32); qbg_sub_locate(1, 81, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: LOCATE column 0", [&] { int32_t h = new_page(32); qbg_sub_locate(1, 0, 0, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: LOCATE the cursor's shape", [&] { int32_t h = new_page(32); qbg_sub_locate(0, 0, 1, 2, 3, 28); P(std::to_string(write_page->cursor_show) + std::to_string(write_page->cursor_firstvalue) + std::to_string(write_page->cursor_lastvalue)); return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 3F89B5BC");
    CHECK_TEXT("mode 32: LOCATE a bad shape", [&] { int32_t h = new_page(32); qbg_sub_locate(0, 0, 2, 0, 0, 4); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: LOCATE a start of 32", [&] { int32_t h = new_page(32); qbg_sub_locate(0, 0, 1, 32, 3, 28); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: LOCATE the cursor only", [&] { int32_t h = new_page(32); qbg_sub_locate(0, 0, 0, 0, 0, 4); P(std::to_string(write_page->cursor_show)); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 357588C5");
    CHECK_TEXT("mode 32: LOCATE outside VIEW PRINT", [&] { int32_t h = new_page(32); qbg_sub_view_print(5, 10, 1); LOC(2, 1); return state(h); }(), "e5 x1 y5 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW PRINT", [&] { int32_t h = new_page(32); qbg_sub_view_print(5, 10, 1);P("in"); return state(h); }(), "e0 x3 y5 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 E60ECC0D");
    CHECK_TEXT("mode 32: VIEW PRINT scrolls", [&] { int32_t h = new_page(32); qbg_sub_view_print(5, 10, 1); for (int i = 0; i < 12; i++) PL("s"); return state(h); }(), "e0 x1 y10 hold0 rows5-10 view0,0,319,199 cs0 win0,0,319,199 1EADDD64");
    CHECK_TEXT("mode 32: VIEW PRINT, then VIEW PRINT", [&] { int32_t h = new_page(32); qbg_sub_view_print(5, 10, 1); qbg_sub_view_print(0, 0, 0);P("all"); return state(h); }(), "e0 x4 y1 hold0 rows1-12 view0,0,319,199 cs0 win0,0,319,199 E836315D");
    CHECK_TEXT("mode 32: VIEW PRINT one row", [&] { int32_t h = new_page(32); qbg_sub_view_print(7, 7, 1);PL("a");PL("b"); return state(h); }(), "e0 x1 y7 hold0 rows7-7 view0,0,319,199 cs0 win0,0,319,199 7B1F9DC5");
    CHECK_TEXT("mode 32: VIEW PRINT 0", [&] { int32_t h = new_page(32); qbg_sub_view_print(0, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW PRINT past the last row", [&] { int32_t h = new_page(32); qbg_sub_view_print(5, 31, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW PRINT upside down", [&] { int32_t h = new_page(32); qbg_sub_view_print(10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: CLS", [&] { int32_t h = new_page(32); P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 F5662DC5");
    CHECK_TEXT("mode 32: CLS 0", [&] { int32_t h = new_page(32); P("text");sub_cls(0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 F5662DC5");
    CHECK_TEXT("mode 32: CLS 1", [&] { int32_t h = new_page(32); P("text");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 F5662DC5");
    CHECK_TEXT("mode 32: CLS 2", [&] { int32_t h = new_page(32); P("text");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 027E5DC5");
    CHECK_TEXT("mode 32: CLS 3", [&] { int32_t h = new_page(32); sub_cls(3, 0, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: CLS with a color", [&] { int32_t h = new_page(32); P("text");sub_cls(0, 3, 2); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 C1028DC5");
    CHECK_TEXT("mode 32: CLS 2 with a color", [&] { int32_t h = new_page(32); P("text");sub_cls(2, 5, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 6AC35DC5");
    CHECK_TEXT("mode 32: CLS with VIEW PRINT", [&] { int32_t h = new_page(32); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 F5662DC5");
    CHECK_TEXT("mode 32: CLS 2 with VIEW PRINT", [&] { int32_t h = new_page(32); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(2, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 1B35E895");
    CHECK_TEXT("mode 32: CLS 1 with VIEW PRINT", [&] { int32_t h = new_page(32); PL("one");qbg_sub_view_print(2, 4, 1);PL("two");sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 F5662DC5");
    CHECK_TEXT("mode 32: CLS by its destination", [&] { int32_t h = new_page(32); P("text");sub_clsDest(0, 0, func__dest(), 4); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 F5662DC5");
    CHECK_TEXT("mode 32: CLS with a background", [&] { int32_t h = new_page(32); write_page->background_color = 1;P("text");sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 355CEDC5");
    CHECK_TEXT("mode 32: VIEW", [&] { int32_t h = new_page(32); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW with fill and border", [&] { int32_t h = new_page(32); qbg_sub_view(10, 10, 100, 80, 3, 4, 13); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW SCREEN", [&] { int32_t h = new_page(32); qbg_sub_view(10, 10, 100, 80, 2, 0, 7); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW, then CLS", [&] { int32_t h = new_page(32); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 0EB5D979");
    CHECK_TEXT("mode 32: VIEW, then CLS 1", [&] { int32_t h = new_page(32); P("text");qbg_sub_view(10, 10, 100, 80, 2, 0, 5); sub_cls(1, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 0EB5D979");
    CHECK_TEXT("mode 32: VIEW, then VIEW", [&] { int32_t h = new_page(32); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_view(0, 0, 0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW upside down", [&] { int32_t h = new_page(32); qbg_sub_view(100, 80, 10, 10, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs1 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW off the image", [&] { int32_t h = new_page(32); qbg_sub_view(-5, 10, 100, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW past the image", [&] { int32_t h = new_page(32); qbg_sub_view(10, 10, 1000, 80, 0, 0, 3); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW a border off the image", [&] { int32_t h = new_page(32); qbg_sub_view(0, 0, 50, 50, 1, 4, 9); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,50,50 cs1 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: WINDOW", [&] { int32_t h = new_page(32); qbg_sub_window(0, 0, 10, 10, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs2 win0,10,10,0 FB2FBDC5");
    CHECK_TEXT("mode 32: WINDOW SCREEN", [&] { int32_t h = new_page(32); qbg_sub_window(0, 0, 10, 10, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs2 win0,0,10,10 FB2FBDC5");
    CHECK_TEXT("mode 32: WINDOW upside down", [&] { int32_t h = new_page(32); qbg_sub_window(10, 10, 0, 0, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs2 win0,10,10,0 FB2FBDC5");
    CHECK_TEXT("mode 32: WINDOW of no width", [&] { int32_t h = new_page(32); qbg_sub_window(5, 0, 5, 10, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: WINDOW of no height", [&] { int32_t h = new_page(32); qbg_sub_window(0, 5, 10, 5, 1); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: WINDOW, then WINDOW", [&] { int32_t h = new_page(32); qbg_sub_window(0, 0, 10, 10, 1); qbg_sub_window(0, 0, 0, 0, 0); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: VIEW, then WINDOW", [&] { int32_t h = new_page(32); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); qbg_sub_window(-1, -1, 1, 1, 1); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs2 win-1,1,1,-1 FB2FBDC5");
    CHECK_TEXT("mode 32: WINDOW, then VIEW", [&] { int32_t h = new_page(32); qbg_sub_window(-1, -1, 1, 1, 1); qbg_sub_view(10, 10, 100, 80, 0, 0, 3); return state(h); }(), "e0 x1 y1 hold0 rows1-11 view10,10,100,80 cs2 win-1,1,1,-1 FB2FBDC5");
    CHECK_TEXT("mode 32: colors", [&] { int32_t h = new_page(32); write_page->color = 14; write_page->background_color = 1;P("color"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: a blinking color", [&] { int32_t h = new_page(32); write_page->color = 20; write_page->background_color = 2;P("blink"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: print modes", [&] { int32_t h = new_page(32); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0); write_page->background_color = 2;P("m");} return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 A3A1D225");
    CHECK_TEXT("mode 32: the character widths", [&] { int32_t h = new_page(32); P(std::to_string(chrwidth('A')) + std::to_string(chrwidth(' ')) + std::to_string(chrwidth(200))); return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 E90E0554");
    CHECK_TEXT("mode 32: POS and CSRLIN", [&] { int32_t h = new_page(32); LOC(4, 7); P(std::to_string(func_pos(0)) + "," + std::to_string(func_csrlin())); return state(h); }(), "e0 x10 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 B66418CC");
    CHECK_TEXT("mode 32: LPOS", [&] { int32_t h = new_page(32); P(std::to_string(func_lpos(1))); return state(h); }(), "e0 x2 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 6975A3E4");
    CHECK_TEXT("mode 32: a pending error", [&] { int32_t h = new_page(32); error(5);P("not printed");LOC(5, 5); return state(h); }(), "e5 x1 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FB2FBDC5");
    CHECK_TEXT("mode 32: makefit", [&] { int32_t h = new_page(32); LOC(1, 37); N("12345"); LOC(3, 30); N("1234567890"); N("abc"); return state(h); }(), "e0 x4 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 0EB949AC");
    CHECK_TEXT("mode 32: makefit at the line's start and while holding", [&] { int32_t h = new_page(32); N("12");P("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy");N("1234"); LOC(9, 1); N(std::string(90, 'n')); return state(h); }(), "e0 x11 y11 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 EA763005");
    CHECK_TEXT("mode 32: cursor moves at every edge", [&] { int32_t h = new_page(32); LOC(1, 1);P("\035\036");LOC(last_row(), last_col());P("\034\037");LOC(2, 1);P("\035");LOC(3, last_col());P("\034z"); return state(h); }(), "e0 x2 y4 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 0026237D");
    CHECK_TEXT("mode 32: cursor right at the bottom", [&] { int32_t h = new_page(32); qbg_sub_view_print(3, 5, 1); LOC(5, last_col());P("\034r"); return state(h); }(), "e0 x40 y5 hold1 rows3-5 view0,0,319,199 cs0 win0,0,319,199 BD15586D");
    CHECK_TEXT("mode 32: tab characters to the line's end", [&] { int32_t h = new_page(32); LOC(1, last_col() - 3);P("\011t\011u"); return state(h); }(), "e0 x10 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 99895264");
    CHECK_TEXT("mode 32: form feed with VIEW PRINT", [&] { int32_t h = new_page(32); PL("x");qbg_sub_view_print(2, 4, 1);PL("y");P("\014z"); return state(h); }(), "e0 x2 y2 hold0 rows2-4 view0,0,319,199 cs0 win0,0,319,199 2395047D");
    CHECK_TEXT("mode 32: home with VIEW PRINT", [&] { int32_t h = new_page(32); qbg_sub_view_print(3, 6, 1); LOC(5, 5);P("\013h"); return state(h); }(), "e0 x2 y3 hold0 rows3-6 view0,0,319,199 cs0 win0,0,319,199 2F7E008C");
}

void check_fonts() {
    // Loaded fonts (Courier New, Arial) on text, 32-bit and 256-color pages; skipped if Windows has no such files.
    if (have_font_files()) {
    CHECK_TEXT("cour.ttf 16 plain on mode 32: print", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); P("Hello, font"); return state(h); }(), "e0 x111 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 81AB78F9");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: tabs and lines", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x11 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 49D925AB");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: a long line", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x281 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 B6960955");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: backspace", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); P("ab\010c"); return state(h); }(), "e0 x41 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 94543655");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: print modes", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x31 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 1705E005");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: tab characters", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); P("a\011b\011\011c"); return state(h); }(), "e0 x138 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 EF4018A3");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: tab characters to the line's end", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x138 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 073E7EC5");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: cursor moves", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x49 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 D3BB5FB0");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: home, form feed, return", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); P("abc\013d\015e\014f"); return state(h); }(), "e0 x11 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FC8DD075");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: makefit", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x320 y2 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 1086FD85");
    CHECK_TEXT("cour.ttf 16 plain on mode 32: a background", [&] { int32_t h = new_page(32); use_font("cour.ttf", 16, ""); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x61 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 3EFB765E");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: print", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); P("Hello, font"); return state(h); }(), "e0 x12 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 B6AE1CDB");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: tabs and lines", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x2 y2 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 53BF5374");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: a long line", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x16 y2 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 1E9633ED");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: backspace", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); P("ab\010c"); return state(h); }(), "e0 x5 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 8D7A763E");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: print modes", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x4 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 FD39A2C5");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: tab characters", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); P("a\011b\011\011c"); return state(h); }(), "e0 x26 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 5B9F8594");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: tab characters to the line's end", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x18 y3 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 71EFBAC5");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: cursor moves", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x4 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 11E1CC45");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: home, form feed, return", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x2 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 98A82F8E");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: makefit", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x25 y2 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 2AB9A4CD");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 32: a background", [&] { int32_t h = new_page(32); use_font("cour.ttf", 12, "MONOSPACE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x7 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 21B8B80C");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: print", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("Hello, font"); return state(h); }(), "e0 x75 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 128F83C8");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: tabs and lines", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x9 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 A0543296");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: a long line", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x157 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 4BBB8CF5");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: backspace", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("ab\010c"); return state(h); }(), "e0 x37 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 292ED138");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: print modes", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x28 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 0142A7BD");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: tab characters", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("a\011b\011\011c"); return state(h); }(), "e0 x136 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 6109C7EE");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: tab characters to the line's end", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x133 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 BAB92D95");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: cursor moves", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x43 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 55B424BB");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: home, form feed, return", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("abc\013d\015e\014f"); return state(h); }(), "e0 x6 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 675D1171");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: makefit", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x289 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 966B2565");
    CHECK_TEXT("arial.ttf 16 plain on mode 32: a background", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x54 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 8400DD04");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: print", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); P("Hello, font"); return state(h); }(), "e0 x66 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 ADFB3472");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: tabs and lines", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x8 y2 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 D675217F");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: a long line", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x97 y3 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 81CAEF25");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: backspace", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); P("ab\010c"); return state(h); }(), "e0 x35 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 99461571");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: print modes", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x25 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 AFAA887D");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: tab characters", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); P("a\011b\011\011c"); return state(h); }(), "e0 x135 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 85291D1F");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: tab characters to the line's end", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x132 y3 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 4C489D75");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: cursor moves", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x38 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 E9913153");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: home, form feed, return", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x6 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 63EB3A7F");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: makefit", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x193 y2 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 CCDA619D");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 32: a background", [&] { int32_t h = new_page(32); use_font("arial.ttf", 14, "UNICODE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x48 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 127DA311");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: print", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("Hello, font"); return state(h); }(), "e0 x12 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 999E9BE5");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: tabs and lines", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x2 y2 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 05EA1894");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: a long line", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x3 y3 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 230D8F05");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: backspace", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("ab\010c"); return state(h); }(), "e0 x5 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 C0C21954");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: print modes", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x4 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 6CBBFA35");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: tab characters", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("a\011b\011\011c"); return state(h); }(), "e0 x26 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 0DE921CC");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: tab characters to the line's end", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x26 y4 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 80A42C85");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: cursor moves", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x4 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 E3E2A9A8");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: home, form feed, return", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x2 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 E4D23C2D");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: makefit", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x17 y3 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 9166957D");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 32: a background", [&] { int32_t h = new_page(32); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x7 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 19D4CDCD");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: print", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); P("Hello, font"); return state(h); }(), "e0 x111 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 2BD2D022");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: tabs and lines", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x11 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 A87AC042");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: a long line", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x281 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 90664A65");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: backspace", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); P("ab\010c"); return state(h); }(), "e0 x41 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 3F7A79A4");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: print modes", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x31 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 7E0D7449");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: tab characters", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); P("a\011b\011\011c"); return state(h); }(), "e0 x138 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 10459432");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: tab characters to the line's end", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x138 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 70263061");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: cursor moves", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x49 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 D5359399");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: home, form feed, return", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); P("abc\013d\015e\014f"); return state(h); }(), "e0 x11 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 5E291CD7");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: makefit", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x320 y2 hold1 rows1-11 view0,0,319,199 cs0 win0,0,319,199 992B10C5");
    CHECK_TEXT("cour.ttf 16 plain on mode 256: a background", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, ""); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x61 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 60421541");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: print", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); P("Hello, font"); return state(h); }(), "e0 x12 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 AD7B31DB");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: tabs and lines", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x2 y2 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 78E3DB03");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: a long line", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x16 y2 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 01FEE4AB");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: backspace", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); P("ab\010c"); return state(h); }(), "e0 x5 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 CA2F6B25");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: print modes", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x4 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 EA0DBD57");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: tab characters", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); P("a\011b\011\011c"); return state(h); }(), "e0 x26 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 025AEF43");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: tab characters to the line's end", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x18 y3 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 B12E6891");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: cursor moves", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x4 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 3DC83B54");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: home, form feed, return", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x2 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 E1086889");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: makefit", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x25 y2 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 94E13E2D");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 256: a background", [&] { int32_t h = new_page(256); use_font("cour.ttf", 12, "MONOSPACE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x7 y1 hold0 rows1-15 view0,0,319,199 cs0 win0,0,319,199 938C3966");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: print", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); P("Hello, font"); return state(h); }(), "e0 x69 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 4645924A");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: tabs and lines", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x9 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 11ABDDC8");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: a long line", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x157 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 B6EABC71");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: backspace", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); P("ab\010c"); return state(h); }(), "e0 x37 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 9E1220B2");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: print modes", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x28 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 AAD7C271");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: tab characters", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); P("a\011b\011\011c"); return state(h); }(), "e0 x136 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 DD42E902");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: tab characters to the line's end", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x132 y3 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 C64AD171");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: cursor moves", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x43 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 34D43880");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: home, form feed, return", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); P("abc\013d\015e\014f"); return state(h); }(), "e0 x5 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 FBDBF4D7");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: makefit", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x289 y2 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 4457C235");
    CHECK_TEXT("arial.ttf 16 plain on mode 256: a background", [&] { int32_t h = new_page(256); use_font("arial.ttf", 16, ""); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x54 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 2BD4B0DC");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: print", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); P("Hello, font"); return state(h); }(), "e0 x64 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 CAC0DEB9");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: tabs and lines", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x8 y2 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 31AEEF83");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: a long line", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x23 y3 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 A5A613CB");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: backspace", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); P("ab\010c"); return state(h); }(), "e0 x35 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 6A49DD67");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: print modes", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x25 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 5A53838D");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: tab characters", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); P("a\011b\011\011c"); return state(h); }(), "e0 x135 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 E7CF1AF7");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: tab characters to the line's end", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x132 y3 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 241DC9BD");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: cursor moves", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x38 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 47B09A67");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: home, form feed, return", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x5 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 CCD5287F");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: makefit", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x193 y2 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 35BABECD");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 256: a background", [&] { int32_t h = new_page(256); use_font("arial.ttf", 14, "UNICODE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x48 y1 hold0 rows1-13 view0,0,319,199 cs0 win0,0,319,199 16EBCBDC");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: print", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("Hello, font"); return state(h); }(), "e0 x12 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 9CBDA8C2");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: tabs and lines", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x2 y2 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 33C8A50A");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: a long line", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x3 y3 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 A557674B");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: backspace", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("ab\010c"); return state(h); }(), "e0 x5 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 BCAC5CFC");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: print modes", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e0 x4 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 B6D84279");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: tab characters", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("a\011b\011\011c"); return state(h); }(), "e0 x26 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 4F7CAF22");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: tab characters to the line's end", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x26 y4 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 99C01185");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: cursor moves", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x4 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 8A2F3CF8");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: home, form feed, return", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x2 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 92360367");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: makefit", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x17 y3 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 BDD234FD");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 256: a background", [&] { int32_t h = new_page(256); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e0 x7 y1 hold0 rows1-10 view0,0,319,199 cs0 win0,0,319,199 3A3D1229");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: print", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); P("Hello, font"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: tabs and lines", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); P("a");tab();PL("b");P("c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: a long line", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: backspace", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); P("ab\010c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: print modes", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: tab characters", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); P("a\011b\011\011c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: tab characters to the line's end", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: cursor moves", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: home, form feed, return", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); P("abc\013d\015e\014f"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: makefit", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 16 plain on mode 0: a background", [&] { int32_t h = new_page(0); use_font("cour.ttf", 16, ""); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: print", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); P("Hello, font"); return state(h); }(), "e0 x12 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 7AAC1C60 [Hello, font||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: tabs and lines", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 07CCC185 [a             b|c|]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: a long line", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x61 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 CD300C95 [mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: backspace", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); P("ab\010c"); return state(h); }(), "e0 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 21A50EE5 [ab\010c||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: print modes", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e5 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 90E86CD5 [p||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: tab characters", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); P("a\011b\011\011c"); return state(h); }(), "e0 x26 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 272ECA85 [a       b               c||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: tab characters to the line's end", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x18 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 0A344C05 [        t       t       t       t       t       t       t       t       t|t       t       t|]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: cursor moves", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7018579 [cbe| d|]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: home, form feed, return", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 E13DA8C3 [f||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: makefit", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x65 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 39B99D05 [1234567812345678123456781234567812345678123456781234567812345678||]");
    CHECK_TEXT("cour.ttf 12 MONOSPACE on mode 0: a background", [&] { int32_t h = new_page(0); use_font("cour.ttf", 12, "MONOSPACE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e5 x3 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 BEC95094 [bg||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: print", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); P("Hello, font"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: tabs and lines", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); P("a");tab();PL("b");P("c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: a long line", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: backspace", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); P("ab\010c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: print modes", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: tab characters", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); P("a\011b\011\011c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: tab characters to the line's end", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: cursor moves", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: home, form feed, return", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); P("abc\013d\015e\014f"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: makefit", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 16 plain on mode 0: a background", [&] { int32_t h = new_page(0); use_font("arial.ttf", 16, ""); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: print", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); P("Hello, font"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: tabs and lines", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: a long line", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: backspace", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); P("ab\010c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: print modes", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: tab characters", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); P("a\011b\011\011c"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: tab characters to the line's end", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: cursor moves", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: home, form feed, return", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); P("abc\013d\015e\014f"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: makefit", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("arial.ttf 14 UNICODE on mode 0: a background", [&] { int32_t h = new_page(0); use_font("arial.ttf", 14, "UNICODE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e5 x1 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 4A57E505 [||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: print", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("Hello, font"); return state(h); }(), "e0 x12 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 7AAC1C60 [Hello, font||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: tabs and lines", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("a");tab();PL("b");P("c"); return state(h); }(), "e0 x2 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 07CCC185 [a             b|c|]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: a long line", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"); return state(h); }(), "e0 x61 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 CD300C95 [mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: backspace", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("ab\010c"); return state(h); }(), "e0 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 21A50EE5 [ab\010c||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: print modes", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int m = 1; m <= 3; m++) { sub__printmode(m, 0, 0);P("p");} return state(h); }(), "e5 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 90E86CD5 [p||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: tab characters", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("a\011b\011\011c"); return state(h); }(), "e0 x26 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 272ECA85 [a       b               c||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: tab characters to the line's end", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int i = 0; i < 12; i++) P("\011t"); return state(h); }(), "e0 x18 y2 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 0A344C05 [        t       t       t       t       t       t       t       t       t|t       t       t|]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: cursor moves", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("ab\034\035\035\035c\037d\036e"); return state(h); }(), "e0 x4 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 B7018579 [cbe| d|]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: home, form feed, return", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); P("abc\013d\015e\014f"); return state(h); }(), "e0 x2 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 E13DA8C3 [f||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: makefit", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); for (int i = 0; i < 8; i++) N("12345678"); return state(h); }(), "e0 x65 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 39B99D05 [1234567812345678123456781234567812345678123456781234567812345678||]");
    CHECK_TEXT("cour.ttf 18 MONOSPACE, UNICODE on mode 0: a background", [&] { int32_t h = new_page(0); use_font("cour.ttf", 18, "MONOSPACE, UNICODE"); write_page->background_color = write_page->bytes_per_pixel == 4 ? 0x80FF0000 : 4;P("bg");sub__printmode(2, 0, 0);P("keep"); return state(h); }(), "e5 x3 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 BEC95094 [bg||]");
    }
}

void check_console() {
    // Printing to the console: what reaches standard output.
    CHECK_TEXT("console: print", [&] { capture(); P("abc"); return captured(); }(), "e0 abc");
    CHECK_TEXT("console: print with a line end", [&] { capture(); PL("abc"); return captured(); }(), "e0 abc\012");
    CHECK_TEXT("console: an empty line", [&] { capture(); PL(""); return captured(); }(), "e0 \012");
    CHECK_TEXT("console: control characters", [&] { capture(); P("a\007\011b\015\012c"); return captured(); }(), "e0 a\007\011b\015\012c");
    CHECK_TEXT("console: high characters", [&] { capture(); P("\310\311"); return captured(); }(), "e0 \310\311");
    CHECK_TEXT("console: a pending error", [&] { capture(); error(5);P("not printed"); return captured(); }(), "e5 ");
    // QB64Rust's own: the console's TAB counts the columns written (D-011), as QB64pe's asks the console.
    // The console's zones are 10 columns on Windows and one space elsewhere, as in QB64pe (D-011).
    CHECK_TEXT("console: tabs", [&] { capture(); PL(""); P("a"); tab(); P("bc"); tab(); PL("d"); tab(); P("e"); return captured(); }(), WINDOWS_OR("e0 \012a        bc        d\012         e", "e0 \012a bc d\012 e"));
    CHECK_TEXT("console: a tab near the line's end", [&] { capture(); PL(""); P(std::string(75, 'x')); tab(); P("f"); return captured(); }(), WINDOWS_OR("e0 \012xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\012f", "e0 \012xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx f"));
}

void check_utf8() {
    // QB64Rust's own (utf8-strings): a UTF-8 program's text on a text page and with a loaded font. The
    // values are QB64Rust's (2026-12-12): e-acute is CP437 130 and a box line 196 on a text page.
    qb64rust_strings_utf8 = 1;
    CHECK_TEXT("utf-8 on a text page", [&] { int32_t h = new_page(0); P("a\303\251b\342\224\200"); return state(h); }(), "e0 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 F9C13A94 [a\202b\304||]");
    CHECK_TEXT("utf-8 makefit counts characters", [&] { int32_t h = new_page(0); LOC(1, 78); N("\303\251\303\251\303\251"); return state(h); }(), "e0 x80 y1 hold1 rows1-24 view0,0,0,0 cs0 win0,0,0,0 2590992F [                                                                             \202\202\202||]");
    CHECK_TEXT("utf-8 backspace", [&] { int32_t h = new_page(0); P("a\303\251\010z"); return state(h); }(), "e0 x5 y1 hold0 rows1-24 view0,0,0,0 cs0 win0,0,0,0 5D83B934 [a\202\010z||]");
    CHECK_TEXT("utf-8 on a 32-bit page", [&] { int32_t h = new_page(32); P("a\303\251b"); return state(h); }(), "e0 x4 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 A2254444");
    if (have_font_files()) {
    CHECK_TEXT("utf-8 with a loaded font", [&] { int32_t h = new_page(32); use_font("arial.ttf", 16, ""); P("a\303\251\342\224\200"); return state(h); }(), "e0 x33 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 2F4DB8F4");
    CHECK_TEXT("utf-8 with a fixed-width font", [&] { int32_t h = new_page(256); use_font("cour.ttf", 16, "MONOSPACE"); P("\303\251\011x"); return state(h); }(), "e0 x10 y1 hold0 rows1-11 view0,0,319,199 cs0 win0,0,319,199 981B365B");
    }
    qb64rust_strings_utf8 = 0;
    remove(capture_file());
}

// Prints onto an image of 4 by 4 pixels, smaller than one character, whose pixels are put in a buffer with 4096
// guard bytes before and after it, and returns the error, the cursor and whether a guard byte changed. font is 0
// for the image's own font, 8 or 16 for a built-in one, or 1 for Arial at 16 points.
inline std::string print_on_tiny_image(int32_t mode, int32_t font) {
    int32_t h = func__newimage(4, 4, mode, 1);
    sub__dest(h);
    if (font == 1)
        use_font("arial.ttf", 16, "");
    else if (font)
        sub__font(font, 0, 0);
    size_t size = (size_t)write_page->width * write_page->height * write_page->bytes_per_pixel;
    const size_t guard = 4096;
    std::string buffer(guard + size + guard, '\253');
    memcpy(&buffer[guard], write_page->offset, size);
    uint8_t *own = write_page->offset;
    write_page->offset = (uint8_t *)&buffer[guard];
    PL("Hello, world");
    PL("12345");
    P("abc");
    write_page->offset = own;
    bool guard_kept = buffer.find_first_not_of('\253') == guard &&
                      buffer.find_first_not_of('\253', guard + size) == std::string::npos;
    std::string s = "e" + std::to_string(take_error()) + " x" + std::to_string(write_page->cursor_x) + " y" +
                    std::to_string(write_page->cursor_y) + (guard_kept ? " guard kept" : " guard overwritten");
    sub__dest(console_page);
    sub__freeimage(h, 1);
    return s;
}

void check_tiny_images() {
    // QB64Rust's own: PRINT onto an image smaller than one character writes nothing past the image's pixels. QB64pe
    // drew the whole character and erased a whole text row when it scrolled, past the end of the buffer, and
    // crashed now and then (DIVERGENCES-QB64PE.md D-103).
    if (!console_page)
        console_page = func__dest();
    // An image narrower than a character has no columns, so the cursor stays at column 0. With a loaded font of
    // varying width the cursor counts pixels.
    CHECK_TEXT("tiny image: mode 32", print_on_tiny_image(32, 0), "e0 x0 y1 guard kept");
    CHECK_TEXT("tiny image: mode 256", print_on_tiny_image(256, 0), "e0 x0 y1 guard kept");
    CHECK_TEXT("tiny image: mode 13", print_on_tiny_image(13, 0), "e0 x0 y1 guard kept");
    CHECK_TEXT("tiny image: mode 32, font 8", print_on_tiny_image(32, 8), "e0 x0 y1 guard kept");
    CHECK_TEXT("tiny image: mode 256, font 16", print_on_tiny_image(256, 16), "e0 x0 y1 guard kept");
    if (have_font_files())
        CHECK_TEXT("tiny image: mode 32, a loaded font", print_on_tiny_image(32, 1), "e0 x4 y1 guard kept");
}

} // namespace text_output_test

int32_t text_output_tests() {
    using namespace text_output_test;
    check_mode_0();
    check_mode_40();
    check_mode_13();
    check_mode_12();
    check_mode_256();
    check_mode_32();
    check_fonts();
    check_console();
    check_utf8();
    check_tiny_images();
    return finish("text_output");
}
