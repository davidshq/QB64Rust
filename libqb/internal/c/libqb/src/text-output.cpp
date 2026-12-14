// Text output: PRINT (qbs_print, tab, printchr, newline, makefit), LPRINT's text (qbs_lprint), _CONTROLCHR, LOCATE,
// CLS, VIEW PRINT, VIEW and WINDOW. Generated code calls them (their declarations are in qbx.cpp), and so do
// libqb.cpp, input.cpp, files.cpp, fonts.cpp, console.cpp and filesystem.cpp.

#include "libqb-common.h"

#include "audio.h"
#include "cmem.h"
#include "datetime.h"
#include "error_handle.h"
#include "font.h"
#include "graphics.h"
#include "printer.h"
#include "qb64rust-screen0.h"
#include "qb64rust-utf8.h"
#include "qbs.h"
#include "rounding.h"

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>

#ifdef QB64_WINDOWS
#    include <io.h>      // _get_osfhandle
#    include <windows.h> // the console's cursor, Sleep
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using int64 = int64_t;
using uint8 = uint8_t;
using uint16 = uint16_t;
using uint32 = uint32_t;
using uint64 = uint64_t;

// LPRINT's state (libqb.cpp).
extern int32 lprint;
extern int32 lpos;
extern int32 width_lprint;
extern int32 lprint_image;
extern double lprint_last;
extern int32 lprint_buffered;
extern int32 lprint_locked;

extern qbs *singlespace;
extern float qbg_x, qbg_y;
extern int32 pages;
extern int32 key_display_redraw; // the KEY line
void key_update();
extern int32 width8050switch; // LOCATE past row 25 may switch to WIDTH 80, 50
void qbsub_width(int32 option, int32 value1, int32 value2, int32 value3, int32 value4, int32 passed); // screen.cpp
void fast_boxfill(int32 x1, int32 y1, int32 x2, int32 y2, uint32 col); // drawing.cpp
void qb32_boxfill(float x1f, float y1f, float x2f, float y2f, uint32 col); // drawing.cpp
void pset(int32 x, int32 y, uint32 col);                               // images.cpp
void sub__font(int32 f, int32 i, int32 passed);                        // fonts.cpp
void qbg_sub_color(uint32 col1, uint32 col2, uint32 bordercolor, int32 i, int32 passed); // screen.cpp

// pset for a character's pixel: a pixel outside the image's buffer is dropped. pset does not clip, and on an
// image smaller than one character, such as _NEWIMAGE(4, 4, 32), the glyph starts at x -8 and runs past the
// buffer at both ends, which corrupted the heap (QB64pe does the same). A pixel inside the buffer is written
// as before, even one that wraps onto another row. x and y are pset's int32 coordinates.
static void print_pset(int32 x, int32 y, uint32 col) {
    int64 at = (int64)y * write_page->width + x;
    if (at < 0 || at >= (int64)write_page->width * write_page->height)
        return;
    pset(x, y, col);
}

void printchr(int32 character) {
    static uint32 x, x2, y, y2, w, h, z, z2, z3, a, a2, a3, color, background_color, f;
    static uint32 *lp;
    static uint8 *cp;
    static img_struct *im;

    im = write_page;
    color = im->color;
    background_color = im->background_color;

    if (im->text) {
        im->offset[(((im->cursor_y - 1) * im->width + im->cursor_x - 1)) << 1] = qb64rust_strings_utf8 ? qb64rust_cp437_of(character) : character;
        im->offset[((((im->cursor_y - 1) * im->width + im->cursor_x - 1)) << 1) + 1] = screen0_color_attribute(color, background_color);
        return;
    }

    // precalculations

    f = im->font;
    x = fontwidth[f];
    if (x)
        x *= (im->cursor_x - 1);
    else
        x = im->cursor_x - 1;
    y = (im->cursor_y - 1) * fontheight[f];
    h = fontheight[f];
    if ((fontflags[f] & FONT_LOAD_UNICODE) == 0 && !qb64rust_strings_utf8)
        character &= 255; // unicodefontsupport

    // if (mode==1) img[i].print_mode=3;//fill
    // if (mode==2) img[i].print_mode=1;//keep
    // if (mode==3) img[i].print_mode=2;//only

    if (f >= 32) { // custom font

        // 8-bit / alpha-disabled 32-bit / dont-blend(alpha may still be applied)
        if ((im->bytes_per_pixel == 1) || ((im->bytes_per_pixel == 4) && (im->alpha_disabled)) || (fontflags[f] & FONT_LOAD_DONTBLEND)) {

            // render character
            static int32 ok;
            static uint8 *rt_data;
            static int32 rt_w, rt_h;
            if (qb64rust_strings_utf8) {
                char32_t cp32 = qb64rust_font_code(character);
                ok = FontRenderTextUTF32(font[f], &cp32, 1, 1, &rt_data, &rt_w, &rt_h);
            } else
                ok = FontRenderTextASCII(font[f], (uint8 *)&character, 1, 1, &rt_data, &rt_w, &rt_h);
            if (!ok)
                return;

            w = rt_w;

            switch (im->print_mode) {
            case 3:
                for (y2 = 0; y2 < h; y2++) {
                    cp = rt_data + y2 * w;
                    for (x2 = 0; x2 < w; x2++) {
                        if (*cp++)
                            print_pset(x + x2, y + y2, color);
                        else
                            print_pset(x + x2, y + y2, background_color);
                    }
                }
                break;
            case 1:
                for (y2 = 0; y2 < h; y2++) {
                    cp = rt_data + y2 * w;
                    for (x2 = 0; x2 < w; x2++) {
                        if (*cp++)
                            print_pset(x + x2, y + y2, color);
                    }
                }
                break;
            case 2:
                for (y2 = 0; y2 < h; y2++) {
                    cp = rt_data + y2 * w;
                    for (x2 = 0; x2 < w; x2++) {
                        if (!(*cp++))
                            print_pset(x + x2, y + y2, background_color);
                    }
                }
                break;
            default:
                break;
            }

            free(rt_data);
            return;
        } // 1-8 bit
        // assume 32-bit blended

        a = (color >> 24) + 1;
        a2 = (background_color >> 24) + 1;
        z = color & 0xFFFFFF;
        z2 = background_color & 0xFFFFFF;

        // render character
        static int32 ok;
        static uint8 *rt_data;
        static int32 rt_w, rt_h;
        if (qb64rust_strings_utf8) {
            char32_t cp32 = qb64rust_font_code(character);
            ok = FontRenderTextUTF32(font[f], &cp32, 1, 0, &rt_data, &rt_w, &rt_h);
        } else
            ok = FontRenderTextASCII(font[f], (uint8 *)&character, 1, 0, &rt_data, &rt_w, &rt_h);
        if (!ok)
            return;

        w = rt_w;

        switch (im->print_mode) {
        case 3:

            static float r1, g1, b1, alpha1, r2, g2, b2, alpha2;
            alpha1 = (color >> 24) & 255;
            r1 = (color >> 16) & 255;
            g1 = (color >> 8) & 255;
            b1 = color & 255;
            alpha2 = (background_color >> 24) & 255;
            r2 = (background_color >> 16) & 255;
            g2 = (background_color >> 8) & 255;
            b2 = background_color & 255;
            static float dr, dg, db, da;
            dr = r2 - r1;
            dg = g2 - g1;
            db = b2 - b1;
            da = alpha2 - alpha1;
            static float cw; // color weight multiplier, avoids seeing black when transitioning from RGBA(?,?,?,255) to RGBA(0,0,0,0)
            if (alpha1)
                cw = alpha2 / alpha1;
            else
                cw = 100000;
            static float d;

            for (y2 = 0; y2 < h; y2++) {
                cp = rt_data + y2 * w;
                for (x2 = 0; x2 < w; x2++) {

                    d = *cp++;
                    d = 255 - d;
                    d /= 255.0;
                    static float r3, g3, b3, alpha3;
                    alpha3 = alpha1 + da * d;
                    d *= cw;
                    if (d > 1.0)
                        d = 1.0;
                    r3 = r1 + dr * d;
                    g3 = g1 + dg * d;
                    b3 = b1 + db * d;
                    static int32 r4, g4, b4, alpha4;
                    r4 = qbr_float_to_long(r3);
                    g4 = qbr_float_to_long(g3);
                    b4 = qbr_float_to_long(b3);
                    alpha4 = qbr_float_to_long(alpha3);
                    print_pset(x + x2, y + y2, b4 + (g4 << 8) + (r4 << 16) + (alpha4 << 24));
                }
            }
            break;
        case 1:
            for (y2 = 0; y2 < h; y2++) {
                cp = rt_data + y2 * w;
                for (x2 = 0; x2 < w; x2++) {
                    z3 = *cp++;
                    if (z3)
                        print_pset(x + x2, y + y2, ((z3 * a) >> 8 << 24) + z);
                }
            }
            break;
        case 2:
            for (y2 = 0; y2 < h; y2++) {
                cp = rt_data + y2 * w;
                for (x2 = 0; x2 < w; x2++) {
                    z3 = *cp++;
                    if (z3 != 255)
                        print_pset(x + x2, y + y2, (((255 - z3) * a2) >> 8 << 24) + z2);
                }
            }
            break;
        default:
            break;
        }
        free(rt_data);
        return;
    } // custom font

    // default fonts
    if (qb64rust_strings_utf8)
        character = qb64rust_cp437_of(character);
    if (im->font == 8)
        cp = &charset8x8[character][0][0];
    if (im->font == 14)
        cp = &charset8x16[character][1][0];
    if (im->font == 16)
        cp = &charset8x16[character][0][0];
    switch (im->print_mode) {
    case 3:
        for (y2 = 0; y2 < h; y2++) {
            for (x2 = 0; x2 < 8; x2++) {
                if (*cp++)
                    print_pset(x + x2, y + y2, color);
                else
                    print_pset(x + x2, y + y2, background_color);
            }
        }
        break;
    case 1:
        for (y2 = 0; y2 < h; y2++) {
            for (x2 = 0; x2 < 8; x2++) {
                if (*cp++)
                    print_pset(x + x2, y + y2, color);
            }
        }
        break;
    case 2:
        for (y2 = 0; y2 < h; y2++) {
            for (x2 = 0; x2 < 8; x2++) {
                if (!(*cp++))
                    print_pset(x + x2, y + y2, background_color);
            }
        }
        break;
    default:
        break;
    } // z
    return;

} // printchr

/// @brief Returns the width of a character in pixels.
/// Note: Only called by qbs_print().
/// Supports "UNICODE" _LOADFONT option
/// @param character The character to return the width for (this can be UTF32)
/// @return The width in pixels
int32_t chrwidth(uint32_t character) {
    auto im = write_page;
    auto f = im->font;
    auto w = fontwidth[f];
    if (w)
        return w;

    // Custom font
    // a740g: No need to render just to find the pixel length
    if (qb64rust_strings_utf8) { // a UTF-8 program's character
        char32_t cp32 = qb64rust_font_code(character);
        w = FontPrintWidthUTF32(font[f], &cp32, 1);
    } else if ((fontflags[f] & FONT_LOAD_UNICODE)) { // UNICODE character
        w = FontPrintWidthUTF32(font[f], (char32_t *)&character, 1);
    } else { // ASCII character
        character &= 255;
        w = FontPrintWidthASCII(font[f], (uint8_t *)&character, 1);
    }

    return w;
}

void newline() {
    static uint32 *lp;
    static uint16 *sp;
    static int32 z, z2;

    // move cursor to new line
    write_page->cursor_y++;
    write_page->cursor_x = 1;

    // scroll up screen if necessary
    if (write_page->cursor_y > write_page->bottom_row) {

        if (lprint) {
            sub__printimage(lprint_image);
            sub_cls(NULL, 15, 2);
            lprint_buffered = 0;
            return;
        }

        if (write_page->text) {
            // text
            // move lines up
            memmove(write_page->offset + (write_page->top_row - 1) * 2 * write_page->width, write_page->offset + write_page->top_row * 2 * write_page->width,
                    (write_page->bottom_row - write_page->top_row) * 2 * write_page->width);
            // erase bottom line
            z2 = screen0_color_attribute(write_page->color, write_page->background_color);
            z2 <<= 8;
            z2 += 32;
            sp = ((uint16 *)(write_page->offset + (write_page->bottom_row - 1) * 2 * write_page->width));
            z = write_page->width;
            while (z--)
                *sp++ = z2;
        } else {
            // graphics
            // move lines up
            memmove(write_page->offset + (write_page->top_row - 1) * write_page->bytes_per_pixel * write_page->width * fontheight[write_page->font],
                    write_page->offset + write_page->top_row * write_page->bytes_per_pixel * write_page->width * fontheight[write_page->font],
                    (write_page->bottom_row - write_page->top_row) * write_page->bytes_per_pixel * write_page->width * fontheight[write_page->font]);
            // erase bottom line, as far as the end of the image: on an image smaller than one character the
            // line is taller than the image
            int32 line_start = (write_page->bottom_row - 1) * write_page->width * fontheight[write_page->font];
            int32 line_pixels = write_page->width * fontheight[write_page->font];
            int32 image_pixels = write_page->width * write_page->height;
            if (line_start >= image_pixels)
                line_pixels = 0;
            else if (line_pixels > image_pixels - line_start)
                line_pixels = image_pixels - line_start;
            if (write_page->bytes_per_pixel == 1) {
                memset(write_page->offset + line_start, write_page->background_color, line_pixels);
            } else {
                // assume 32-bit
                z2 = write_page->background_color;
                lp = write_page->offset32 + line_start;
                z = line_pixels;
                while (z--)
                    *lp++ = z2;
            }
        } // graphics
        write_page->cursor_y = write_page->bottom_row;
    } // scroll up

} // newline

void makefit(qbs *text) {
    static int32 w, x, x2, x3;
    if (write_page->holding_cursor)
        return;
    if (write_page->cursor_x != 1) { // if already at left-most, nothing more can be done
        if (write_page->text) {
            int32_t chars = text->len;
            if (qb64rust_strings_utf8) {
                int32_t step;
                chars = 0;
                for (int32_t k = 0; k < text->len; k += step, chars++)
                    qb64rust_utf8_next(text->chr, text->len, k, &step);
            }
            if ((write_page->cursor_x + chars - 1) > write_page->width)
                newline();
        } else {
            w = func__printwidth(text, NULL, NULL);
            x = fontwidth[write_page->font];
            if (!x)
                x = 1;
            x = x * (write_page->cursor_x - 1);
            if ((x + w) > write_page->width)
                newline();
        }
    }
}

void lprint_makefit(qbs *text) {
    // stub
    // makefit(text);
}

#ifdef QB64_WINDOWS
// D-011: the columns the program has written to the console's output since its last line end.
int32 qb64rust_console_column = 0;

// D-011: the console's column, from 1: the cursor's when the program's output is a console, else the count.
static int32 qb64rust_console_pos() {
    CONSOLE_SCREEN_BUFFER_INFO info;
    if (GetConsoleScreenBufferInfo((HANDLE)_get_osfhandle(_fileno(stdout)), &info))
        return info.dwCursorPosition.X + 1;
    return qb64rust_console_column + 1;
}
#endif

void tab() {
    static int32 x, x2, w;

    // tab() on a held-cursor only sets the cursor to the left hand position of the next line
    if (write_page->holding_cursor) {
        newline();
        write_page->holding_cursor = 0;
        return;
    }

#ifdef QB64_WINDOWS // if Windows console
    if (write_page->console) {
        if (qb64rust_console_pos() > write_page->width - 10) {
            printf("\n");
            qb64rust_console_column = 0;
            return;
        } else {
            do {
                printf(" ");
                qb64rust_console_column++;
            } while (qb64rust_console_pos() % 10 != 0);
        }
        return;
    }
#endif

    // text
    if (write_page->text) {
        qbs_print(singlespace, 0);
    text:
        if (write_page->cursor_x != 1) {
            if (((write_page->cursor_x - 1) % 14) || (write_page->cursor_x > (write_page->width - 13))) {
                if (write_page->cursor_x < write_page->width) {
                    qbs_print(singlespace, 0);
                    goto text;
                }
            }
        } //!=1
        return;
    }

    x = fontwidth[write_page->font];
    if (!x) {

        // variable width
        x = write_page->cursor_x - 1;
        x2 = (x / 112 + 1) * 112;      // next position
        if (x2 >= write_page->width) { // it doesn't fit on line
            // box fill x to end of line with background color

            if (write_page->print_mode != 1) // only draw the box if _PRINTMODE != _KEEPBACKGROUND
                fast_boxfill(x, (write_page->cursor_y - 1) * fontheight[write_page->font], write_page->width - 1,
                             write_page->cursor_y * fontheight[write_page->font] - 1, write_page->background_color);

            newline();
        } else { // fits on line
            // box fill x to x2-1 with background color

            if (write_page->print_mode != 1) // only draw the box if _PRINTMODE != _KEEPBACKGROUND
                fast_boxfill(x, (write_page->cursor_y - 1) * fontheight[write_page->font], x2 - 1, write_page->cursor_y * fontheight[write_page->font] - 1,
                             write_page->background_color);

            write_page->cursor_x = x2;
        }

    } else {

        // fixed width
        w = write_page->width / x;

        qbs_print(singlespace, 0);
    fixwid:
        if (write_page->cursor_x != 1) {
            if (((write_page->cursor_x - 1) % 14) || (write_page->cursor_x > (w - 13))) {
                if (write_page->cursor_x < w) {
                    qbs_print(singlespace, 0);
                    goto fixwid;
                }
            }
        } //!=1
    }
    return;
}

int32 func_lpos(int32 lpt) {
    // lpt values: 0 = LPT1, 1 = LPT1, 2 = LPT2, 3 = LPT3
    if ((lpt < 0) || (lpt > 3)) {
        error(5);
        return 0;
    }
    return lpos;
}

void qbs_lprint(qbs *str, int32 finish_on_new_line) {
    static int32 old_dest;
    while (lprint_locked)
        Sleep(64);
    lprint = 1;
    old_dest = func__dest();
    if (!lprint_image) {
        lprint_image = func__newimage(640, 960, 13, 1);
        sub__dest(lprint_image);
        sub_cls(NULL, 15, 2);
        sub__font(16, NULL, 0);
        qbg_sub_color(0, 15, NULL, NULL, 3);
        qbg_sub_view_print(1, 60, 1);
    } else {
        sub__dest(lprint_image);
    }
    lprint_buffered = 1;
    lprint_last = func_timer(0.001, 1);
    qbs_print(str, finish_on_new_line);
    sub__dest(old_dest);
    lprint = 0;
}

int32 no_control_characters = 0;
int32 no_control_characters2 = 0;

void sub__controlchr(int32 onoff) {
    if (onoff == 2)
        no_control_characters2 = 1;
    else
        no_control_characters2 = 0;
}

int32 func__controlchr() {
    return -no_control_characters2;
}

void qbs_print(qbs *str, int32_t finish_on_new_line) {
    if (is_error_pending())
        return;
    int32 i, i2, entered_new_line, x, x2, y, y2, z, z2, w;
    entered_new_line = 0;
    static uint32 character;

    if (write_page->console) {
#ifdef QB64_WINDOWS
        for (i = 0; i < str->len; i++) {
            if (str->chr[i] == 10 || str->chr[i] == 13)
                qb64rust_console_column = 0;
            else
                qb64rust_console_column++;
        }
        if (finish_on_new_line)
            qb64rust_console_column = 0;
#endif
        if (str->len)
            std::cout.write((char *)str->chr, str->len);

        if (finish_on_new_line)
            std::cout << std::endl;

#ifndef QB64_WINDOWS
        std::cout.flush();
#endif

        return;
    }

    // holding cursor?
    if (write_page->holding_cursor) {
        if (str->len) {
            write_page->holding_cursor = 0;
            newline();
        } else {
            // null length print string
            if (finish_on_new_line)
                write_page->holding_cursor = 0; // new line will be entered automatically
        }
    }

    for (i = 0; i < str->len; i++) {

        character = str->chr[i];
        if (qb64rust_strings_utf8) {
            int32_t step;
            character = qb64rust_utf8_next(str->chr, str->len, i, &step);
            i += step - 1;
        }

        // The active font's UNICODE flag describes the font renderer, not the
        // representation of a normal QB string passed to PRINT. qbs_print()
        // receives the usual byte stream here; do not reinterpret it as UTF-32.

        if (lprint)
            lprint_buffered = 1;
        entered_new_line = 0; // beginning a new line was the last action (so don't add a new one)

        // ###special characters

        if (no_control_characters || no_control_characters2)
            goto skip_control_characters;

        if (character == 28) {
            // advance one cursor position
            if (lprint) {
                if (lpos < width_lprint)
                    lpos++;
            }
            // can cursor advance?
            if (write_page->cursor_y >= write_page->bottom_row) {
                if (write_page->text) {
                    if (write_page->cursor_x >= write_page->width)
                        goto skip;
                } else {
                    if (fontwidth[write_page->font]) {
                        if (write_page->cursor_x >= (write_page->width / fontwidth[write_page->font]))
                            goto skip;
                    } else {
                        if (write_page->cursor_x >= write_page->width)
                            goto skip;
                    }
                }
            }
            write_page->cursor_x++;
            if (write_page->text) {
                if (write_page->cursor_x > write_page->width) {
                    write_page->cursor_y++;
                    write_page->cursor_x = 1;
                }
            } else {
                if (fontwidth[write_page->font]) {
                    if (write_page->cursor_x > (write_page->width / fontwidth[write_page->font])) {
                        write_page->cursor_y++;
                        write_page->cursor_x = 1;
                    }
                } else {
                    if (write_page->cursor_x > write_page->width) {
                        write_page->cursor_y++;
                        write_page->cursor_x = 1;
                    }
                }
            }
            goto skip;
        }

        if (character == 29) {
            // go back one cursor position
            if (lprint) {
                if (lpos > 1)
                    lpos--;
            }
            // can cursor go back?
            if ((write_page->cursor_y == write_page->top_row) || (write_page->cursor_y > write_page->bottom_row)) {
                if (write_page->cursor_x == 1)
                    goto skip;
            }
            write_page->cursor_x--;
            if (write_page->cursor_x < 1) {
                write_page->cursor_y--;
                if (write_page->text) {
                    write_page->cursor_x = write_page->width;
                } else {
                    if (fontwidth[write_page->font]) {
                        write_page->cursor_x = write_page->width / fontwidth[write_page->font];
                    } else {
                        write_page->cursor_x = write_page->width;
                    }
                }
            }
            goto skip;
        }

        if (character == 30) {
            // previous row, same column
            // no change if cursor not within view print boundaries
            if ((write_page->cursor_y > write_page->top_row) && (write_page->cursor_y <= write_page->bottom_row)) {
                write_page->cursor_y--;
            }
            goto skip;
        }

        if (character == 31) {
            // next row, same column
            // no change if cursor not within view print boundaries
            if ((write_page->cursor_y >= write_page->top_row) && (write_page->cursor_y < write_page->bottom_row)) {
                write_page->cursor_y++;
            }
            goto skip;
        }

        if (character == 12) { // aka form feed
            if (lprint) {
                sub__printimage(lprint_image);
                lprint_buffered = 0;
            }
            // clears text viewport
            // clears bottom row
            // moves cursor to top-left of text viewport
            sub_cls(NULL, NULL, 0);
            if (lprint)
                lpos = 1;
            goto skip;
        }

        if (character == 11) {
            write_page->cursor_x = 1;
            write_page->cursor_y = write_page->top_row;
            if (lprint)
                lpos = 1;
            goto skip;
        }

        if (character == 9) {
            // moves to next multiple of 8 (always advances at least one space)
            if (!fontwidth[write_page->font]) {
                // variable width!
                x = write_page->cursor_x - 1;
                x2 = (x / 64 + 1) * 64;        // next position
                if (x2 >= write_page->width) { // it doesn't fit on line
                    // box fill x to end of line with background color

                    if (write_page->print_mode != 1) // only draw the box if _PRINTMODE != _KEEPBACKGROUND
                        fast_boxfill(x, (write_page->cursor_y - 1) * fontheight[write_page->font], write_page->width - 1,
                                     write_page->cursor_y * fontheight[write_page->font] - 1, write_page->background_color);

                    newline();
                    entered_new_line = 1;
                } else { // fits on line
                    // box fill x to x2-1 with background color

                    if (write_page->print_mode != 1) // only draw the box if _PRINTMODE != _KEEPBACKGROUND
                        fast_boxfill(x, (write_page->cursor_y - 1) * fontheight[write_page->font], x2 - 1,
                                     write_page->cursor_y * fontheight[write_page->font] - 1, write_page->background_color);

                    write_page->cursor_x = x2;
                }
                goto skip;
            } else {
                if (write_page->cursor_x % 8) { // next cursor position not a multiple of 8
                    i--;                        // more spaces will be required
                }
                character = 32; // override character 9
            }
        } // 9

        if (character == 7) {
            sub_beep();
            goto skip;
        }

        if ((character == 10) || (character == 13)) {
            newline();
            if (lprint)
                lpos = 1;
            // note: entered_new_line not set because these carriage returns compound on each other
            goto skip;
        }

    skip_control_characters:

        // ###check if character fits on line, if not move to next line
        //(only applies to non-fixed width fonts)
        if (!fontwidth[write_page->font]) { // unpredictable width
            w = chrwidth(character);
            if ((write_page->cursor_x - 1 + w) > write_page->width) {
                newline();
                // entered_new_line not set, a character will follow
            }
        }

        // ###print the character
        printchr(character);

        // ###advance lpos, begin new line if necessary
        if (lprint) {
            lpos++;
            if (lpos > width_lprint) {
                newline();
                entered_new_line = 1;
                lpos = 1;
                goto skip; // skip cursor advancement and checking because new line entered
            }
        }

        // ###advance cursor
        if (fontwidth[write_page->font]) {
            write_page->cursor_x++;
        } else {
            write_page->cursor_x += w;
        }

        // ###check if another character could fit at cursor_x's location
        if (write_page->compatible_mode) { // graphics
            x = fontwidth[write_page->font];
            if (!x)
                x = 1;
            x2 = x * (write_page->cursor_x - 1);
            if (x2 > (write_page->width - x)) {
                if (!finish_on_new_line) {
                    if (i == (str->len - 1)) { // last character
                        // move horizontal cursor back to right-most valid position
                        write_page->cursor_x = write_page->width / x;
                        write_page->holding_cursor = 1;
                        goto held_cursor;
                    }
                }
                newline();
                entered_new_line = 1;
            }
        } else { // text
            if (write_page->cursor_x > write_page->width) {
                if (!finish_on_new_line) {
                    if (i == (str->len - 1)) {  // last character
                        write_page->cursor_x--; // move horizontal cursor back to right-most valid position
                        write_page->holding_cursor = 1;
                        goto held_cursor;
                    }
                }
                newline();
                entered_new_line = 1;
            }
        }
    held_cursor:

    skip:;

    } // i

null_length:
    if (finish_on_new_line && (!entered_new_line))
        newline();
    if (lprint) {
        if (finish_on_new_line)
            lpos = 1;
    }

    return;
}

void qbg_sub_window(float x1, float y1, float x2, float y2, int32_t passed) {
    //                  &1
    //(passed&2)->SCREEN
    if (is_error_pending())
        return;
    static float i;
    static float old_x, old_y;

    if (write_page->text)
        goto qbg_sub_window_error;
    if ((!(passed & 1)) && (passed & 2))
        goto qbg_sub_window_error; // SCREEN passed without any other arguments!

    // backup current qbg_x & qbg_y coordinates relative to viewport, not window
    if (write_page->clipping_or_scaling == 2) {
        old_x = write_page->x * write_page->scaling_x + write_page->scaling_offset_x;
        old_y = write_page->y * write_page->scaling_y + write_page->scaling_offset_y;
    } else {
        old_x = write_page->x;
        old_y = write_page->y;
    }

    if (passed & 1) {
        if (x1 == x2)
            goto qbg_sub_window_error;
        if (y1 == y2)
            goto qbg_sub_window_error;
        // sort so x1 & y1 contain the lower values
        if (x1 > x2) {
            i = x1;
            x1 = x2;
            x2 = i;
        }
        if (y1 > y2) {
            i = y1;
            y1 = y2;
            y2 = i;
        }
        if (!(passed & 2)) {
            i = y1;
            y1 = y2;
            y2 = i;
        }
        // Note: Window's coordinates are not based on prev. WINDOW values
        write_page->clipping_or_scaling = 2;
        if (passed & 2) {
            // WINDOW SCREEN uses the active viewport dimensions and offset behavior.
            write_page->scaling_x = ((float)(write_page->view_x2 - write_page->view_x1)) / (x2 - x1);
            write_page->scaling_y = ((float)(write_page->view_y2 - write_page->view_y1)) / (y2 - y1);
            write_page->scaling_offset_x = write_page->view_x1 - write_page->view_offset_x - x1 * write_page->scaling_x;
            write_page->scaling_offset_y = write_page->view_y1 - write_page->view_offset_y - y1 * write_page->scaling_y;
        } else {
            if ((write_page->view_offset_x == write_page->view_x1) && (write_page->view_offset_y == write_page->view_y1)) {
                // Regular VIEW uses viewport-relative coordinates, so WINDOW should scale against that viewport.
                write_page->scaling_x = ((float)(write_page->view_x2 - write_page->view_x1)) / (x2 - x1);
                write_page->scaling_y = ((float)(write_page->view_y2 - write_page->view_y1)) / (y2 - y1);
                write_page->scaling_offset_x = write_page->view_x1 - write_page->view_offset_x - x1 * write_page->scaling_x;
                write_page->scaling_offset_y = write_page->view_y1 - write_page->view_offset_y - y1 * write_page->scaling_y;
            } else {
                // VIEW SCREEN keeps window coordinates screen-based.
                write_page->scaling_x = ((float)(write_page->width - 1)) / (x2 - x1);
                write_page->scaling_y = ((float)(write_page->height - 1)) / (y2 - y1);
                write_page->scaling_offset_x = -x1 * write_page->scaling_x;
                write_page->scaling_offset_y = -y1 * write_page->scaling_y;
            }
        }
        write_page->window_x1 = x1;
        write_page->window_x2 = x2;
        write_page->window_y1 = y1;
        write_page->window_y2 = y2;

        if (x1 == 0) {
            if (y1 == 0) {
                if (x2 == (write_page->width - 1)) {
                    if (y2 == (write_page->height - 1)) {
                        if ((write_page->scaling_x == 1) && (write_page->scaling_y == 1)) {
                            if ((write_page->scaling_offset_x == 0) && (write_page->scaling_offset_y == 0)) {
                                goto qbg_sub_window_restore_default;
                            }
                        }
                    }
                }
            }
        }

        // adjust qbg_x & qbg_y according to new window
        write_page->x = (old_x - write_page->scaling_offset_x) / write_page->scaling_x;
        write_page->y = (old_y - write_page->scaling_offset_y) / write_page->scaling_y;

        return;
    } else {
    // restore default WINDOW coordinates
    qbg_sub_window_restore_default:
        write_page->clipping_or_scaling = 1;
        write_page->scaling_x = 1;
        write_page->scaling_y = 1;
        write_page->scaling_offset_x = 0;
        write_page->scaling_offset_y = 0;
        write_page->window_x1 = 0;
        write_page->window_x2 = write_page->width - 1;
        write_page->window_y1 = 0;
        write_page->window_y2 = write_page->height - 1;
        if (write_page->view_x1 == 0) {
            if (write_page->view_y1 == 0) {
                if (write_page->view_x2 == (write_page->width - 1)) {
                    if (write_page->view_y2 == (write_page->height - 1)) {
                        if (write_page->view_offset_x == 0) {
                            if (write_page->view_offset_y == 0) {
                                write_page->clipping_or_scaling = 0;
                            }
                        }
                    }
                }
            }
        }

        // adjust qbg_x & qbg_y according to new window
        write_page->x = old_x;
        write_page->y = old_y;

        return;
    }
qbg_sub_window_error:
    error(5);
    return;
}

void qbg_sub_view_print(int32_t topline, int32_t bottomline, int32_t passed) {
    if (is_error_pending())
        return;

    static int32 maxrows;
    maxrows = write_page->height;
    if (!write_page->text)
        maxrows /= fontheight[write_page->font];

    if (!passed) { // topline and bottomline not passed
        write_page->top_row = 1;
        write_page->bottom_row = maxrows;
        write_page->cursor_y = 1;
        write_page->cursor_x = 1;
        write_page->holding_cursor = 0;
        return;
    }

    if (topline <= 0)
        goto error;
    if (topline > maxrows)
        goto error;
    if (bottomline < topline)
        goto error;
    if (bottomline > maxrows)
        goto error;

    write_page->top_row = topline;
    write_page->bottom_row = bottomline;
    write_page->cursor_y = write_page->top_row;
    write_page->cursor_x = 1;
    write_page->holding_cursor = 0;
    return;

error:
    error(5);
    return;
}

void qbg_sub_view(int32 x1, int32 y1, int32 x2, int32 y2, int32 fillcolor, int32 bordercolor, int32 passed) {
    //   &1                                   &4              &8
    //    (passed&2)->coords_relative_to_screen
    if (is_error_pending())
        return;
    // format: [{SCREEN}][(?,?)-(?,?)],[?],[?]
    // bordercolor draws a line AROUND THE OUTSIDE of the specified viewport
    // the current WINDOW settings do not affect inputted x,y values
    // the current VIEW settings do not affect inputted x,y values
    // REMEMBER! Recalculate WINDOW values based on new viewport dimensions
    int32 i;

    // PRE-ERROR CHECKING
    if (passed & 1) {
        if (x1 < 0)
            goto error;
        if (x1 >= write_page->width)
            goto error;
        if (y1 < 0)
            goto error;
        if (y1 >= write_page->height)
            goto error;
        if (x2 < 0)
            goto error;
        if (x2 >= write_page->width)
            goto error;
        if (y2 < 0)
            goto error;
        if (y2 >= write_page->height)
            goto error;
    } else {
        if (passed & 2)
            goto error;
        if (passed & 4)
            goto error;
        if (passed & 8)
            goto error;
    }

    // reset DRAW attributes
    write_page->draw_ta = 0.0;
    write_page->draw_scale = 1.0;

    if (passed & 1) {
        // force x1,y1 to be the top left corner
        if (x2 < x1) {
            i = x1;
            x1 = x2;
            x2 = i;
        }
        if (y2 < y1) {
            i = y1;
            y1 = y2;
            y2 = i;
        }

        write_page->view_x1 = x1;
        write_page->view_y1 = y1;
        write_page->view_x2 = x2;
        write_page->view_y2 = y2;
        if ((passed & 2) == 0) {
            write_page->view_offset_x = x1;
            write_page->view_offset_y = y1;
        } else {
            write_page->view_offset_x = 0;
            write_page->view_offset_y = 0;
        }
        if (!write_page->clipping_or_scaling)
            write_page->clipping_or_scaling = 1;
    } else {
        // no arguments passed
        write_page->view_x1 = 0;
        write_page->view_y1 = 0;
        write_page->view_x2 = write_page->width - 1;
        write_page->view_y2 = write_page->height - 1;
        write_page->view_offset_x = 0;
        write_page->view_offset_y = 0;
        if (write_page->clipping_or_scaling == 1)
            write_page->clipping_or_scaling = 0;
    }

    if (passed & 4) { // fillcolor
        qb32_boxfill(write_page->window_x1, write_page->window_y1, write_page->window_x2, write_page->window_y2, fillcolor);
    }

    if (passed & 8) { // bordercolor
        static int32 bx, by;
        by = write_page->view_y1 - 1;
        if ((by >= 0) && (by < write_page->height)) {
            for (bx = write_page->view_x1 - 1; bx <= write_page->view_x2; bx++) {
                if ((bx >= 0) && (bx < write_page->width)) {
                    pset(bx, by, bordercolor);
                }
            }
        }
        by = write_page->view_y2 + 1;
        if ((by >= 0) && (by < write_page->height)) {
            for (bx = write_page->view_x1 - 1; bx <= write_page->view_x2; bx++) {
                if ((bx >= 0) && (bx < write_page->width)) {
                    pset(bx, by, bordercolor);
                }
            }
        }
        bx = write_page->view_x1 - 1;
        if ((bx >= 0) && (bx < write_page->width)) {
            for (by = write_page->view_y1 - 1; by <= write_page->view_y2; by++) {
                if ((by >= 0) && (by < write_page->height)) {
                    pset(bx, by, bordercolor);
                }
            }
        }
        bx = write_page->view_x2 + 1;
        if ((bx >= 0) && (bx < write_page->width)) {
            for (by = write_page->view_y1 - 1; by <= (write_page->view_y2 + 1); by++) {
                if ((by >= 0) && (by < write_page->height)) {
                    pset(bx, by, bordercolor);
                }
            }
        }
    }

    return;
error:
    error(5);
    return;
}

void qbg_sub_locate(int32 row, int32 column, int32 cursor, int32 start, int32 stop, int32 passed);

void sub_clsDest(int32_t method, uint32_t use_color, int32_t dest, int32_t passed) {
    int32 tempDest;
    if (passed & 4) {
        tempDest = func__dest(); // get the old dest
        sub__dest(dest);         // set the new dest
    }

    sub_cls(method, use_color, passed & 3); // call this regardless if we change the dest or not, just strip out that value first.

    if (passed & 4) {
        sub__dest(tempDest);
    } // restore the old dest
}

void sub_cls(int32_t method, uint32_t use_color, int32_t passed) {
    if (is_error_pending())
        return;
    static int32 characters, i;
    static uint16 *sp;
    static uint16 clearvalue;

    if (write_page->console) {
#ifdef QB64_WINDOWS
        system("cls");                    // lazy but works
        qbg_sub_locate(1, 1, 0, 0, 0, 3); // is this really necessary?
#else
        if (passed & 2)
            qbg_sub_color(0, use_color, 0, 0, 2);
        std::cout << "\033[2J";
        qbg_sub_locate(1, 1, 0, 0, 0, 3);
#endif
        return;
    }

    // validate
    if (passed & 2) {
        if (write_page->bytes_per_pixel != 4) {
            if (use_color > write_page->mask)
                goto error;
        }
    } else {
        use_color = write_page->background_color;
    }

    if (passed & 1) {
        if ((method > 2) || (method < 0))
            goto error;
    }

    // all CLS methods reset the cursor position
    write_page->cursor_y = write_page->top_row;
    write_page->cursor_x = 1;

    // all CLS methods reset DRAW attributes
    write_page->draw_ta = 0.0;
    write_page->draw_scale = 1.0;

    if (write_page->text) {
        // precalculate a (int16) value which can be used to clear the screen
        clearvalue = screen0_color_attribute(write_page->color, use_color);
        clearvalue <<= 8;
        clearvalue += 32;
    }

    if ((passed & 1) == 0) { // no method specified
        // video mode: clear only graphics viewport
        // text mode: clear text view port AND the bottom line
        if (write_page->text) {
            // text view port
            characters = write_page->width * (write_page->bottom_row - write_page->top_row + 1);
            sp = (uint16 *)&write_page->offset[(write_page->top_row - 1) * write_page->width * 2];
            for (i = 0; i < characters; i++) {
                sp[i] = clearvalue;
            }
            // bottom line
            characters = write_page->width;
            sp = (uint16 *)&write_page->offset[(write_page->height - 1) * write_page->width * 2];
            for (i = 0; i < characters; i++) {
                sp[i] = clearvalue;
            }
            key_display_redraw = 1;
            key_update();
            return;
        } else { // graphics
            // graphics view port
            if (write_page->bytes_per_pixel == 1) { // 8-bit
                if (write_page->clipping_or_scaling) {
                    qb32_boxfill(write_page->window_x1, write_page->window_y1, write_page->window_x2, write_page->window_y2, use_color);
                } else { // fast method (no clipping/scaling)
                    memset(write_page->offset, use_color, write_page->width * write_page->height);
                }
            } else { // 32-bit
                i = write_page->alpha_disabled;
                write_page->alpha_disabled = 1;
                if (write_page->clipping_or_scaling) {
                    qb32_boxfill(write_page->window_x1, write_page->window_y1, write_page->window_x2, write_page->window_y2, use_color);
                } else { // fast method (no clipping/scaling)
                    fast_boxfill(0, 0, write_page->width - 1, write_page->height - 1, use_color);
                }
                write_page->alpha_disabled = i;
            }
        }

        if (write_page->clipping_or_scaling == 2) {
            write_page->x = ((float)(write_page->view_x2 - write_page->view_x1 + 1)) / write_page->scaling_x / 2.0f + write_page->scaling_offset_x;
            write_page->y = ((float)(write_page->view_y2 - write_page->view_y1 + 1)) / write_page->scaling_y / 2.0f + write_page->scaling_offset_y;
        } else {
            write_page->x = ((float)(write_page->view_x2 - write_page->view_x1 + 1)) / 2.0f;
            write_page->y = ((float)(write_page->view_y2 - write_page->view_y1 + 1)) / 2.0f;
        }

        key_display_redraw = 1;
        key_update();
        return;
    }

    if (method == 0) { // clear everything
        if (write_page->text) {
            characters = write_page->height * write_page->width;
            sp = (uint16 *)write_page->offset;
            for (i = 0; i < characters; i++) {
                sp[i] = clearvalue;
            }
            key_display_redraw = 1;
            key_update();
            return;
        } else {
            if (write_page->bytes_per_pixel == 1) {
                memset(write_page->offset, use_color, write_page->width * write_page->height);
            } else {
                i = write_page->alpha_disabled;
                write_page->alpha_disabled = 1;
                fast_boxfill(0, 0, write_page->width - 1, write_page->height - 1, use_color);
                write_page->alpha_disabled = i;
            }
        }

        if (write_page->clipping_or_scaling == 2) {
            write_page->x = ((float)(write_page->view_x2 - write_page->view_x1 + 1)) / write_page->scaling_x / 2.0f + write_page->scaling_offset_x;
            write_page->y = ((float)(write_page->view_y2 - write_page->view_y1 + 1)) / write_page->scaling_y / 2.0f + write_page->scaling_offset_y;
        } else {
            write_page->x = ((float)(write_page->view_x2 - write_page->view_x1 + 1)) / 2.0f;
            write_page->y = ((float)(write_page->view_y2 - write_page->view_y1 + 1)) / 2.0f;
        }

        key_display_redraw = 1;
        key_update();
        return;
    }

    if (method == 1) { // ONLY clear the graphics viewport
        if (write_page->text)
            return;
        // graphics view port
        if (write_page->bytes_per_pixel == 1) { // 8-bit
            if (write_page->clipping_or_scaling) {
                qb32_boxfill(write_page->window_x1, write_page->window_y1, write_page->window_x2, write_page->window_y2, use_color);
            } else { // fast method (no clipping/scaling)
                memset(write_page->offset, use_color, write_page->width * write_page->height);
            }
        } else { // 32-bit
            i = write_page->alpha_disabled;
            write_page->alpha_disabled = 1;
            if (write_page->clipping_or_scaling) {
                qb32_boxfill(write_page->window_x1, write_page->window_y1, write_page->window_x2, write_page->window_y2, use_color);
            } else { // fast method (no clipping/scaling)
                fast_boxfill(0, 0, write_page->width - 1, write_page->height - 1, use_color);
            }
            write_page->alpha_disabled = i;
        }

        if (write_page->clipping_or_scaling == 2) {
            write_page->x = ((float)(write_page->view_x2 - write_page->view_x1 + 1)) / write_page->scaling_x / 2.0f + write_page->scaling_offset_x;
            write_page->y = ((float)(write_page->view_y2 - write_page->view_y1 + 1)) / write_page->scaling_y / 2.0f + write_page->scaling_offset_y;
        } else {
            write_page->x = ((float)(write_page->view_x2 - write_page->view_x1 + 1)) / 2.0f;
            write_page->y = ((float)(write_page->view_y2 - write_page->view_y1 + 1)) / 2.0f;
        }

        key_display_redraw = 1;
        key_update();
        return;
    }

    if (method == 2) { // ONLY clear the VIEW PRINT range text viewport
        if (write_page->text) {
            // text viewport
            characters = write_page->width * (write_page->bottom_row - write_page->top_row + 1);
            sp = (uint16 *)&write_page->offset[(write_page->top_row - 1) * write_page->width * 2];
            for (i = 0; i < characters; i++) {
                sp[i] = clearvalue;
            }
            // should not and does not redraw KEY bar
            return;
        } else {
            // text viewport
            if (write_page->bytes_per_pixel == 1) { // 8-bit
                memset(&write_page->offset[write_page->width * fontheight[write_page->font] * (write_page->top_row - 1)], use_color,
                       write_page->width * fontheight[write_page->font] * (write_page->bottom_row - write_page->top_row + 1));
            } else { // 32-bit
                i = write_page->alpha_disabled;
                write_page->alpha_disabled = 1;
                fast_boxfill(0, fontheight[write_page->font] * (write_page->top_row - 1), write_page->width - 1,
                             fontheight[write_page->font] * write_page->bottom_row - 1, use_color);
                write_page->alpha_disabled = i;
            }
            // should not and does not redraw KEY bar
            return;
        }
    }

    return;
error:
    error(5);
    return;
}

void qbg_sub_locate(int32 row, int32 column, int32 cursor, int32 start, int32 stop, int32 passed) {
    static int32 h, w, i;
    if (is_error_pending())
        return;

    if (write_page->console) {
#ifdef QB64_WINDOWS // If trying to locate with windows console
        CONSOLE_SCREEN_BUFFER_INFO cl_bufinfo;
        SECURITY_ATTRIBUTES SecAttribs = {sizeof(SECURITY_ATTRIBUTES), 0, 1};
        HANDLE cl_conout = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, &SecAttribs, OPEN_EXISTING, 0, 0);
        GetConsoleScreenBufferInfo(cl_conout, &cl_bufinfo);
        if (column == 0)
            column = cl_bufinfo.dwCursorPosition.X + 1;
        if (row == 0)
            row = cl_bufinfo.dwCursorPosition.Y + 1;
        COORD pos = {(SHORT)(column - 1), (SHORT)(row - 1)};
        HANDLE output = GetStdHandle(STD_OUTPUT_HANDLE);
        SetConsoleCursorPosition(output, pos);
#else
        // We don't have a good way of getting the current cursor position, so we ignore any LOCATEs
        // that don't give an absolute position.
        if (!(passed & 1 && passed & 2))
            return;
        printf("\033[%d;%dH", row, column);
#endif
        return;
    }

    // calculate height & width in characters
    if (write_page->compatible_mode) {
        h = write_page->height / fontheight[write_page->font];
        if (fontwidth[write_page->font]) {
            w = write_page->width / fontwidth[write_page->font];
        } else {
            w = write_page->width;
        }
    } else {
        h = write_page->height;
        w = write_page->width;
    }

    // PRE-ERROR CHECKING
    if (passed & 1) {
        if (row < write_page->top_row)
            goto error;
        if ((row != h) && (row > write_page->bottom_row)) {
            if (width8050switch) { // note: can assume WIDTH 80,25 as no SCREEN or WIDTH statements have been called
                width8050switch = 0;
                if (row <= 50) {
                    if (passed & 2) {
                        if (column < 1)
                            goto error;
                        if (column > w)
                            goto error;
                    }
                    char *buffer;
                    uint32 c, c2;
                    buffer = (char *)malloc(80 * 25 * 2);
                    c = write_page->color;
                    c2 = write_page->background_color;
                    memcpy(buffer, &cmem[0xB8000], 80 * 25 * 2);
                    qbsub_width(0, 80, 50, 0, 0, 3);
                    memcpy(&cmem[0xB8000], buffer, 80 * 25 * 2);
                    write_page->color = c;
                    write_page->background_color = c2;
                    free(buffer);
                    goto width8050switch_done;
                }
            }
            goto error;
        }
    }
width8050switch_done:
    if (passed & 2) {
        if (column < 1)
            goto error;
        if (column > w)
            goto error;
    }
    if (passed & 4) {
        if (cursor < 0)
            goto error;
        if (cursor > 1)
            goto error;
    }
    if (passed & 8) {
        if (start < 0)
            goto error;
        if (start > 31)
            goto error;
    }
    if (passed & 16) {
        if (stop < 0)
            goto error;
        if (stop > 31)
            goto error;
    }

    if (passed & 1) {
        write_page->cursor_y = row;
        write_page->holding_cursor = 0;
    }
    if (passed & 2) {
        write_page->cursor_x = column;
        write_page->holding_cursor = 0;
    }
    if ((passed & 3) == 0) {
        if (write_page->holding_cursor)
            write_page->holding_cursor = 2; // special case[forum/index.php?topic=5255.0]
    }

    if (passed & 4) {
        if (cursor)
            cursor = 1;
        write_page->cursor_show = cursor;
        if (write_page->flags & IMG_SCREEN) { // page-linked attribute
            for (i = 0; i < pages; i++) {
                if (page[i])
                    img[i].cursor_show = cursor;
            }
        } // IMG_SCREEN
    } // passed&4

    if (passed & 8) {
        write_page->cursor_firstvalue = start;
    } else {
        start = write_page->cursor_firstvalue;
    }
    if (passed & 16) {
        write_page->cursor_lastvalue = stop;
    } else {
        stop = write_page->cursor_lastvalue;
    }
    if (passed & (8 + 16)) {
        if (write_page->flags & IMG_SCREEN) { // page-linked attribute
            for (i = 0; i < pages; i++) {
                if (page[i]) {
                    img[i].cursor_firstvalue = start;
                    img[i].cursor_lastvalue = stop;
                }
            } // i
        } // IMG_SCREEN
    }

    return;

error:
    error(5);
    return;
}

// input helper functions:
uint64 hexoct2uint64_value;
