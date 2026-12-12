// The font statements: _PRINTSTRING, _PRINTWIDTH, _LOADFONT, _FONT, _FONTWIDTH, _FONTHEIGHT, _FREEFONT and
// _PRINTMODE. Generated code calls them (their declarations are in qbx.cpp), and libqb.cpp calls sub__font and
// func__printwidth.

#include "libqb-common.h"

#include "datetime.h"
#include "error_handle.h"
#include "filepath.h"
#include "font.h"
#include "graphics.h"
#include "image.h"
#include "qb64rust-utf8.h"
#include "qbs.h"
#include "rounding.h"

#include <algorithm>
#include <atomic>
#include <cctype>
#include <cstdint>
#include <cstdlib>
#include <string>

#ifdef QB64_WINDOWS
#    include <windows.h> // Sleep
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using uint8 = uint8_t;
using uint32 = uint32_t;

// libqb.cpp's state and functions that this code shares.
extern int32 pages;
extern std::atomic<int32> autodisplay;
extern std::atomic<int32> lock_display;
extern std::atomic<int32> lock_display_required;
extern std::atomic<int32> screen_last_valid;
extern uint32 write_page_index;
int32 func_csrlin();
void qbg_sub_locate(int32 row, int32 column, int32 cursor, int32 start, int32 stop, int32 passed);
void pset_and_clip(int32 x, int32 y, uint32 col);

void sub__printstring(float x, float y, qbs *text, int32 i, int32 passed) {
    if (is_error_pending())
        return;

    int32 old_dest = func__dest();

    if (passed & 2) {
        sub__dest(i);
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            i = -i;
            if (i >= nextimg) {
                error(258);
                goto printstring_exit;
            }
            if (!img[i].valid) {
                error(258);
                goto printstring_exit;
            }
        }
    } else {
        i = write_page_index;
    }
    static img_struct *im;
    im = &img[i];
    if (!text->len)
        goto printstring_exit;
    if (im->text) {
        int oldx = func_pos(0), oldy = func_csrlin();
        qbg_sub_locate(y, x, 0, 0, 0, 3);
        qbs_print(text, 0);
        qbg_sub_locate(oldy, oldx, 0, 0, 0, 3);
        goto printstring_exit;
    }
    // graphics modes only
    if (!text->len)
        goto printstring_exit;
    // Step?
    if (passed & 1) {
        im->x += x;
        im->y += y;
        // QB64Rust: the drawing below starts at x and y, so they become the stepped point, not the offset
        // (DIVERGENCES-QB64PE.md D-096, verification/v90_a1_printstring_step).
        x = im->x;
        y = im->y;
    } else {
        im->x = x;
        im->y = y;
    }
    // Adjust co-ordinates for viewport?
    static int32 x2, y2;
    if (im->clipping_or_scaling) {
        if (im->clipping_or_scaling == 2) {
            x2 = qbr_float_to_long(im->x * im->scaling_x + im->scaling_offset_x) + im->view_offset_x;
            y2 = qbr_float_to_long(im->y * im->scaling_y + im->scaling_offset_y) + im->view_offset_y;
        } else {
            x2 = qbr_float_to_long(im->x) + im->view_offset_x;
            y2 = qbr_float_to_long(im->y) + im->view_offset_y;
        }
    } else {
        x2 = qbr_float_to_long(im->x);
        y2 = qbr_float_to_long(im->y);
    }

    if (!text->len)
        goto printstring_exit;

    static uint32 w, h, z, z2, z3, a, a2, a3, color, background_color, f;
    static uint32 *lp;
    static uint8 *cp;

    color = im->color;
    background_color = im->background_color;

    f = im->font;
    h = fontheight[f];

    // A UTF-8 program's text, as its code points (OpenSpec change utf8-screen, design D5).
    // A loaded font draws the bytes 1 to 31 and 127 as their code page 437 symbols (design D4).
    static std::u32string chars;
    if (qb64rust_strings_utf8) {
        qb64rust_utf8_to_utf32(text->chr, text->len, chars);
        for (auto &c : chars)
            c = qb64rust_font_code(c);
    }

    if (f >= 32) { // custom font

        // 8-bit / alpha-disabled 32-bit / dont-blend(alpha may still be applied)
        if ((im->bytes_per_pixel == 1) || ((im->bytes_per_pixel == 4) && (im->alpha_disabled)) || (fontflags[f] & FONT_LOAD_DONTBLEND)) {

            // render character
            static int32 ok;
            static uint8 *rt_data;
            static int32 rt_w, rt_h;
            if (qb64rust_strings_utf8)
                ok = FontRenderTextUTF32(font[f], chars.data(), (int32_t)chars.size(), 1, &rt_data, &rt_w, &rt_h);
            else
                ok = FontRenderTextASCII(font[f], (uint8 *)text->chr, text->len, 1, &rt_data, &rt_w, &rt_h);
            if (!ok)
                goto printstring_exit;

            w = rt_w;

            switch (im->print_mode) {
            case 3:
                for (y2 = 0; y2 < h; y2++) {
                    cp = rt_data + y2 * w;
                    for (x2 = 0; x2 < w; x2++) {
                        if (*cp++)
                            pset_and_clip(x + x2, y + y2, color);
                        else
                            pset_and_clip(x + x2, y + y2, background_color);
                    }
                }
                break;
            case 1:
                for (y2 = 0; y2 < h; y2++) {
                    cp = rt_data + y2 * w;
                    for (x2 = 0; x2 < w; x2++) {
                        if (*cp++)
                            pset_and_clip(x + x2, y + y2, color);
                    }
                }
                break;
            case 2:
                for (y2 = 0; y2 < h; y2++) {
                    cp = rt_data + y2 * w;
                    for (x2 = 0; x2 < w; x2++) {
                        if (!(*cp++))
                            pset_and_clip(x + x2, y + y2, background_color);
                    }
                }
                break;
            default:
                break;
            }

            free(rt_data);
            goto printstring_exit;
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
        if (qb64rust_strings_utf8)
            ok = FontRenderTextUTF32(font[f], chars.data(), (int32_t)chars.size(), 0, &rt_data, &rt_w, &rt_h);
        else
            ok = FontRenderTextASCII(font[f], (uint8 *)text->chr, text->len, 0, &rt_data, &rt_w, &rt_h);

        if (!ok)
            goto printstring_exit;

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
                    pset_and_clip(x + x2, y + y2, b4 + (g4 << 8) + (r4 << 16) + (alpha4 << 24));
                }
            }
            break;
        case 1:
            for (y2 = 0; y2 < h; y2++) {
                cp = rt_data + y2 * w;
                for (x2 = 0; x2 < w; x2++) {
                    z3 = *cp++;
                    if (z3)
                        pset_and_clip(x + x2, y + y2, ((z3 * a) >> 8 << 24) + z);
                }
            }
            break;
        case 2:
            for (y2 = 0; y2 < h; y2++) {
                cp = rt_data + y2 * w;
                for (x2 = 0; x2 < w; x2++) {
                    z3 = *cp++;
                    if (z3 != 255)
                        pset_and_clip(x + x2, y + y2, (((255 - z3) * a2) >> 8 << 24) + z2);
                }
            }
            break;
        default:
            break;
        }
        free(rt_data);
        goto printstring_exit;
    } // custom font

    // default fonts
    static int32 character, character_c;
    for (character_c = 0; character_c < (qb64rust_strings_utf8 ? (int32)chars.size() : text->len); character_c++) {
        character = qb64rust_strings_utf8 ? qb64rust_cp437_of(chars[character_c]) : text->chr[character_c];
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
                        pset_and_clip(x + x2, y + y2, color);
                    else
                        pset_and_clip(x + x2, y + y2, background_color);
                }
            }
            break;
        case 1:
            for (y2 = 0; y2 < h; y2++) {
                for (x2 = 0; x2 < 8; x2++) {
                    if (*cp++)
                        pset_and_clip(x + x2, y + y2, color);
                }
            }
            break;
        case 2:
            for (y2 = 0; y2 < h; y2++) {
                for (x2 = 0; x2 < 8; x2++) {
                    if (!(*cp++))
                        pset_and_clip(x + x2, y + y2, background_color);
                }
            }
            break;
        default:
            break;
        }
        x += 8;
    } // z

printstring_exit:
    if (passed & 2)
        sub__dest(old_dest);
    return;
}

int32 func__fontwidth(int32 f, int32 passed);
int32 func__fontheight(int32 f, int32 passed);
int32 func__font(int32 f, int32 passed);

int32_t func__printwidth(qbs *text, int32_t screenhandle, int32_t passed) {
    // Validate screenhandle (taken from func__font)
    if (passed) {
        if (screenhandle >= 0) {
            validatepage(screenhandle);
            screenhandle = page[screenhandle];
        } else {
            screenhandle = -screenhandle;
            if (screenhandle >= nextimg) {
                error(258);
                return 0;
            }
            if (!img[screenhandle].valid) {
                error(258);
                return 0;
            }
        }
    } else {
        screenhandle = write_page_index;
    }

    if (text->len == 0)
        return 0; // No point calculating an empty string

    if (qb64rust_strings_utf8) {
        static std::u32string chars;
        qb64rust_utf8_to_utf32(text->chr, text->len, chars);
        for (auto &c : chars)
            c = qb64rust_font_code(c); // as sub__printstring draws them (design D4)
        if (img[screenhandle].text)
            return (int32_t)chars.size();
        auto fonthandle = img[screenhandle].font;
        auto fwidth = func__fontwidth(fonthandle, 1);
        if (fwidth)
            return fwidth * (int32_t)chars.size();
        return FontPrintWidthUTF32(font[fonthandle], chars.data(), (int32_t)chars.size());
    }

    if (img[screenhandle].text) { // Return LEN(text) in non-graphic modes
        // error(5);
        return text->len;
    }

    auto fonthandle = img[screenhandle].font;     // Get the font used in screenhandle
    auto fwidth = func__fontwidth(fonthandle, 1); // Try to get the font width
    if (fwidth)
        return fwidth * text->len; // if it's not a variable width font, return the width * the letter count

    // a740g: For variable width fonts
    return FontPrintWidthASCII(font[fonthandle], text->chr, text->len);
}

/// @brief f = _LOADFONT(ttf_filename$, height[, "monospace,dontblend,unicode,memory"][, index])
/// @param qbsFileName The font file path name or a font memory buffer when loading from memory
/// @param size The font height in pixels
/// @param qbsRequirements This can be monospace, dontblend, unicode, memory
/// @param font_index The index of the font to load from a font collection
/// @param passed Which optional arguments were passed
/// @return Returns a valid handle on success or zero on failure
int32_t func__loadfont(const qbs *qbsFileName, int32_t size, const qbs *qbsRequirements, int32_t font_index, int32_t passed) {
    if (is_error_pending() || !qbsFileName->len)
        return INVALID_FONT_HANDLE; // return invalid handle for any garbage input

    // validate size
    if (size < 1) {
        error(5);
        return INVALID_FONT_HANDLE;
    }

    auto isLoadFromMemory = false; // should the font be loaded from memory?
    int32_t options = 0;           // font flags that we'll prepare and save to fontflags[]

    // Check requirements
    // 8 dontblend (blending is the default in 32-bit alpha-enabled modes)
    // 16 monospace
    // 32 unicode
    if ((passed & 1) && qbsRequirements->len) {
        std::string requirements(reinterpret_cast<char *>(qbsRequirements->chr), qbsRequirements->len);
        std::transform(requirements.begin(), requirements.end(), requirements.begin(), [](unsigned char c) { return std::toupper(c); });

        image_log_trace("Parsing requirements string: %s", requirements.c_str());

        if (requirements.find("DONTBLEND") != std::string::npos) {
            options |= FONT_LOAD_DONTBLEND;
            image_log_trace("No alpha blending requested");
        }

        if (requirements.find("MONOSPACE") != std::string::npos) {
            options |= FONT_LOAD_MONOSPACE;
            image_log_trace("Monospaced font requested");
        }

        if (requirements.find("UNICODE") != std::string::npos) {
            options |= FONT_LOAD_UNICODE;
            image_log_trace("Unicode requested");
        }

        if (requirements.find("MEMORY") != std::string::npos) {
            isLoadFromMemory = true;
            image_log_trace("Loading from memory requested");
        }

        if (requirements.find("AUTOMONO") != std::string::npos) {
            options |= FONT_LOAD_AUTOMONO;
            image_log_trace("Automatic monospacing requested");
        }
    }

    // Check if a font index was requested
    if (passed & 2) {
        image_log_trace("Loading font index %i", font_index);
    } else {
        image_log_trace("Loading default font index (0)");
        font_index = 0;
    }

    uint8_t *content;
    int32_t bytes;

    if (isLoadFromMemory) {
        content = qbsFileName->chr; // we should not free this!!!
        bytes = qbsFileName->len;
        image_log_trace("Loading font from memory. Size = %i", bytes);
    } else {
        std::string fileName(reinterpret_cast<char *>(qbsFileName->chr), qbsFileName->len);
        content = FontLoadFileToMemory(filepath_fix_directory(fileName), &bytes); // this we must free!!!
        image_log_trace("Loading font from file %s", fileName.c_str());
    }

    if (!content)
        return INVALID_FONT_HANDLE; // Return invalid handle if loading the image failed

    // open the font
    // get free font handle
    int32_t i;
    for (i = 32; i <= lastfont; i++) {
        if (!font[i])
            goto got_font_index;
    }
    // increase handle range
    // a740g: none of this stuff is safe and ought to be rewritten
    // We will need to look at how to do this better
    lastfont++;
    font = (int32 *)realloc(font, 4 * (lastfont + 1));
    font[lastfont] = NULL;
    fontheight = (int32 *)realloc(fontheight, 4 * (lastfont + 1));
    fontwidth = (int32 *)realloc(fontwidth, 4 * (lastfont + 1));
    fontflags = (int32 *)realloc(fontflags, 4 * (lastfont + 1));
    i = lastfont;

got_font_index:
    auto h = FontLoad(content, bytes, size, font_index, options);

    if (!isLoadFromMemory)
        free(content); // free font memory if it was loaded from a file

    if (!h)
        return INVALID_FONT_HANDLE;

    font[i] = h;
    fontflags[i] = options;
    fontheight[i] = size;
    fontwidth[i] = FontWidth(h);

    return i;
}

void sub__font(int32 f, int32 i, int32 passed) {
    //_FONT "?[,?]"
    int32 i2 = 0; // no need for a static variable here, when we just init it to zero before ever using it.
    static img_struct *im;
    if (is_error_pending())
        return;
    if (passed & 1) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            i = -i;
            if (i >= nextimg) {
                error(258);
                return;
            }
            if (!img[i].valid) {
                error(258);
                return;
            }
        }
    } else {
        i = write_page_index;
    }
    im = &img[i];
    // validate f
    if ((f == 8) || (f == 9) || ((f > 13) && (f < 18))) // built-in fonts 8, 9, 14, 15, 16, 17 should be valid
        i2 = 1;
    if (((f == 9) || (f == 15) || (f == 17)) && (!im->text)) { // but 9, 15, and 17 are *ONLY* valid for text screes
        error(5);
        return;
    }
    if (f >= 32 && f <= lastfont) {
        if (font[f])
            i2 = 1;
    }
    if (!i2) {
        error(258);
        return;
    }

    if (im->text && ((fontflags[f] & FONT_LOAD_MONOSPACE) ==
                     0)) { // fontflags[f] & 16 is the bit which we set for MONOSPACE fonts.  If it's a SCREEN 0 screen, and the font
        error(5);          // isn't monospaced, toss an error and return.
        return;
    }
    // note: font changes to text screen mode images requires:
    //      i) font change across all screen pages
    //      ii) locking of the display
    //      iii) update of the data being displayed
    if (im->text) {
        if (im->flags & IMG_SCREEN) {
            // lock display
            if (autodisplay) {
                if (lock_display == 0)
                    lock_display = 1; // request lock
                while (lock_display != 2)
                    Sleep(0);
            }
            // force update of data
            screen_last_valid = 0; // ignore cache used to update the screen on next update
            // apply change across all video pages
            for (i = 0; i < pages; i++) {
                if (page[i]) {
                    im = &img[page[i]];
                    im->font = f;
                    // note: moving the cursor is unnecessary
                }
            }
            // unlock
            if (autodisplay) {
                if (lock_display_required)
                    lock_display = 0; // release lock
            }
            return;
        }
    } // text

    im->font = f;
    im->cursor_x = 1;
    im->cursor_y = 1;
    im->top_row = 1;
    if (im->compatible_mode)
        im->bottom_row = im->height / fontheight[f];
    else
        im->bottom_row = im->height;
    im->bottom_row--;
    if (im->bottom_row <= 0)
        im->bottom_row = 1;
    return;
}

int32 func__fontwidth(int32 f, int32 passed) {
    static int32 i2;
    if (is_error_pending())
        return 0;
    if (passed) {
        // validate f
        i2 = 0;
        if (f == 8)
            i2 = 1;
        if (f == 14)
            i2 = 1;
        if (f == 16)
            i2 = 1;
        if (f >= 32 && f <= lastfont) {
            if (font[f])
                i2 = 1;
        }
        if (!i2) {
            error(258);
            return 0;
        }
    } else {
        f = write_page->font;
    }
    return fontwidth[f];
}

int32 func__fontheight(int32 f, int32 passed) {
    static int32 i2;
    if (is_error_pending())
        return 0;
    if (passed) {
        // validate f
        i2 = 0;
        if (f == 8)
            i2 = 1;
        if (f == 14)
            i2 = 1;
        if (f == 16)
            i2 = 1;
        if (f >= 32 && f <= lastfont) {
            if (font[f])
                i2 = 1;
        }
        if (!i2) {
            error(258);
            return 0;
        }
    } else {
        f = write_page->font;
    }
    return fontheight[f];
}

int32 func__font(int32 i, int32 passed) {
    if (is_error_pending())
        return 0;
    if (passed) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            i = -i;
            if (i >= nextimg) {
                error(258);
                return 0;
            }
            if (!img[i].valid) {
                error(258);
                return 0;
            }
        }
    } else {
        i = write_page_index;
    }
    return img[i].font;
}

void sub__freefont(int32 f) {
    if (is_error_pending())
        return;
    static int32 i, i2;
    // validate f (cannot remove QBASIC built in fonts!)
    i2 = 0;
    if (f >= 32 && f <= lastfont) {
        if (font[f])
            i2 = 1;
    }
    if (!i2) {
        error(258);
        return;
    }
    // check all surfaces, no surface can be using the font
    for (i = 1; i < nextimg; i++) {
        if (img[i].valid) {
            if (img[i].font == f) {
                error(5);
                return;
            }
        }
    }
    // remove font
    FontFree(font[f]);
    font[f] = NULL;
}

void sub__printmode(int32 mode, int32 i, int32 passed) {
    if (is_error_pending())
        return;
    if (passed) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            i = -i;
            if (i >= nextimg) {
                error(258);
                return;
            }
            if (!img[i].valid) {
                error(258);
                return;
            }
        }
    } else {
        i = write_page_index;
    }
    if (img[i].text) {
        if (mode != 1) {
            error(5);
            return;
        }
    }
    if (mode == 1)
        img[i].print_mode = 3; // fill
    if (mode == 2)
        img[i].print_mode = 1; // keep
    if (mode == 3)
        img[i].print_mode = 2; // only
}

int32 func__printmode(int32 i, int32 passed) {
    if (is_error_pending())
        return 0;
    if (passed) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            i = -i;
            if (i >= nextimg) {
                error(258);
                return 0;
            }
            if (!img[i].valid) {
                error(258);
                return 0;
            }
        }
    } else {
        i = write_page_index;
    }
    return img[i].print_mode;
}
