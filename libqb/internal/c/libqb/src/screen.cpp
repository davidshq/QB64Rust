// The screen statements: SCREEN (qbg_screen), COLOR (qbg_sub_color), PALETTE (qbg_palette), PCOPY and WIDTH
// (qbsub_width), with defaultcolors and validatepage. Generated code calls them (their declarations are in qbx.cpp),
// and so do libqb.cpp, text-output.cpp and input.cpp; validatepage is called across libqb.

#include "libqb-common.h"

#include "cmem.h"
#include "datetime.h" // Sleep, outside Windows
#include "error_handle.h"
#include "graphics.h"
#include "qb64rust-screen0.h" // screen0_color_attribute
#include "rounding.h"

#include <atomic>
#include <cstdint>
#include <cstdlib>
#include <cstring>

#ifdef QB64_WINDOWS
#    include <windows.h> // the console's size, Sleep
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using uint8 = uint8_t;
using uint32 = uint32_t;

// libqb.cpp's display state and image table.
extern std::atomic<int32> autodisplay;
extern std::atomic<int32> lock_display;
extern std::atomic<int32> lock_display_required;
extern std::atomic<int32> screen_last_valid;
extern uint32 display_page_index;
extern uint32 write_page_index;
extern uint32 read_page_index;
extern uint32 frame;
extern int32 pages;
extern uint32 pal[256];
extern uint32 palette_64[64];
extern int32 sub_screen_width_in_characters;
extern int32 sub_screen_height_in_characters;
extern int32 sub_screen_font;
extern int32 sub_screen_keep_page0;
extern int32 width8050switch;
extern int32 width_lprint;
extern int32 key_display_redraw;
void key_update();
int32 selectfont(int32 f, img_struct *im);

// images.cpp.
void restorepalette(img_struct *im);
int32 freeimg(uint32 i);
void imgrevert(int32 i);
int32 imgframe(uint8 *o, int32 x, int32 y, int32 bpp);
int32 imgnew(int32 x, int32 y, int32 bpp);

void qbg_palette(uint32 attribute, uint32 col, int32 passed) {
    static int32 r, g, b;
    if (is_error_pending())
        return;
    if (!passed) {
        restorepalette(write_page);
        return;
    }

    // 32-bit
    if (write_page->bytes_per_pixel == 4)
        goto error;

    attribute &= 255; // patch to support QBASIC overflow "bug"

    if ((write_page->compatible_mode == 13) || (write_page->compatible_mode == 256)) {
        if (col & 0xFFC0C0C0)
            goto error; // 11111111110000001100000011000000b
        r = col & 63;
        g = (col >> 8) & 63;
        b = (col >> 16) & 63;
        r = qbr((double)r * 4.063492f - 0.4999999f);
        g = qbr((double)g * 4.063492f - 0.4999999f);
        b = qbr((double)b * 4.063492f - 0.4999999f);
        write_page->pal[attribute] = b + g * 256 + r * 65536;
        // Upgraded from (((col<<2)&0xFF)<<16)+(((col>>6)&0xFF)<<8)+((col>>14)&0xFF)
        return;
    }

    if (write_page->compatible_mode == 12) {
        if (attribute > 15)
            goto error;
        if (col & 0xFFC0C0C0)
            goto error; // 11111111110000001100000011000000b
        r = col & 63;
        g = (col >> 8) & 63;
        b = (col >> 16) & 63;
        r = qbr((double)r * 4.063492f - 0.4999999f);
        g = qbr((double)g * 4.063492f - 0.4999999f);
        b = qbr((double)b * 4.063492f - 0.4999999f);
        write_page->pal[attribute] = b + g * 256 + r * 65536;
        return;
    }

    if (write_page->compatible_mode == 11) {
        if (attribute > 1)
            goto error;
        if (col & 0xFFC0C0C0)
            goto error; // 11111111110000001100000011000000b
        r = col & 63;
        g = (col >> 8) & 63;
        b = (col >> 16) & 63;
        r = qbr((double)r * 4.063492f - 0.4999999f);
        g = qbr((double)g * 4.063492f - 0.4999999f);
        b = qbr((double)b * 4.063492f - 0.4999999f);
        write_page->pal[attribute] = b + g * 256 + r * 65536;
        return;
    }

    if (write_page->compatible_mode == 10) {
        if (attribute > 3)
            goto error;
        if ((col < 0) || (col > 8))
            goto error;
        write_page->pal[attribute + 4] = col;
        return;
    }

    if (write_page->compatible_mode == 9) {
        if (attribute > 15)
            goto error;
        if ((col < 0) || (col > 63))
            goto error;
        write_page->pal[attribute] = palette_64[col];
        return;
    }

    if (write_page->compatible_mode == 8) {
        if (attribute > 15)
            goto error;
        if ((col < 0) || (col > 15))
            goto error;
        write_page->pal[attribute] = palette_256[col];
        return;
    }

    if (write_page->compatible_mode == 7) {
        if (attribute > 15)
            goto error;
        if ((col < 0) || (col > 15))
            goto error;
        write_page->pal[attribute] = palette_256[col];
        return;
    }

    if (write_page->compatible_mode == 2) {
        if (attribute > 1)
            goto error;
        if ((col < 0) || (col > 15))
            goto error;
        write_page->pal[attribute] = palette_256[col];
        return;
    }

    if (write_page->compatible_mode == 1) {
        if (attribute > 15)
            goto error;
        if ((col < 0) || (col > 15))
            goto error;
        write_page->pal[attribute] = palette_256[col];
        return;
    }

    if (write_page->compatible_mode == 0) {
        if (attribute > 15)
            goto error;
        if ((col < 0) || (col > 63))
            goto error;
        write_page->pal[attribute] = palette_64[col];
        return;
    }

error:
    error(5);
    return;
}

void qbg_sub_color(uint32 col1, uint32 col2, uint32 bordercolor, int32 i, int32 passed) {
    if (is_error_pending())
        return;
    if (!passed) {
        // performs no action if nothing passed (as in QBASIC for some modes)
        return;
    }

    int32 opi = -1; // originally passed image
    int32 sod = -1; // saved old destination
    if (passed & 8) {
        opi = i;
        if (i >= 0) { // validate i
            validatepage(i);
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
    }
    if (opi != -1) { // set given image as destination
        sod = func__dest();
        sub__dest(opi);
    }

    if (write_page->console) {
#ifdef QB64_WINDOWS
        HANDLE output = GetStdHandle(STD_OUTPUT_HANDLE);
        int color = col2 * 16 + col1;
        SetConsoleTextAttribute(output, color);
#else
        // Exactly how the colour is rendered depends on your terminal emulator and
        // colour palette. Themes and user-customisation aside, the first 16 colours
        // line up with the old VGA colour scheme.
        // Most terminal emulators can handle 8 bit colour, see
        // https://en.wikipedia.org/wiki/ANSI_escape_code#8-bit for the 8 bit colour palette.
        if ((passed & 1 && (col1 > 255 || col1 < 0)) || (passed & 2 && (col2 > 255 || col2 < 0)))
            goto error;

        if (passed & 1)
            printf("\033[38;5;%dm", col1);

        if (passed & 2)
            printf("\033[48;5;%dm", col2);
#endif
        goto done;
    }
    if (write_page->compatible_mode == 32) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->background_color = col2;
        goto done;
    }
    if (write_page->compatible_mode == 256) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 255)
                goto error;
        if (passed & 2)
            if (col2 > 255)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->background_color = col2;
        goto done;
    }
    if (write_page->compatible_mode == 13) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 255)
                goto error;
        if (passed & 2)
            if (col2 > 255)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->background_color = col2;
        goto done;
    }
    if (write_page->compatible_mode == 12) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 15)
                goto error;
        if (passed & 2)
            if (col2 > 15)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->background_color = col2;
        goto done;
    }
    if (write_page->compatible_mode == 11) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 1)
                goto error;
        if (passed & 2)
            if (col2 > 1)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->background_color = col2;
        goto done;
    }
    if (write_page->compatible_mode == 10) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 3)
                goto error;
        if (passed & 2)
            if (col2 > 8)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->pal[4] = col2;
        goto done;
    }
    if (write_page->compatible_mode == 9) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 15)
                goto error;
        if (passed & 2)
            if (col2 > 63)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->pal[0] = palette_64[col2];
        goto done;
    }
    if (write_page->compatible_mode == 8) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 15)
                goto error;
        if (passed & 2)
            if (col2 > 15)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->pal[0] = palette_256[col2];
        goto done;
    }
    if (write_page->compatible_mode == 7) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 15)
                goto error;
        if (passed & 2)
            if (col2 > 15)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->pal[0] = palette_256[col2];
        goto done;
    }
    if (write_page->compatible_mode == 2) {
        if (passed & 4)
            goto error;
        if (passed & 1)
            if (col1 > 1)
                goto error;
        if (passed & 2)
            if (col2 > 15)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->pal[0] = palette_256[col2];
        goto done;
    }
    if (write_page->compatible_mode == 1) {
        if (passed & 4)
            goto error;
        if (passed & 1) {
            if (col1 > 15)
                goto error;
            write_page->pal[0] = palette_256[col1];
        }
        if (passed & 2) {
            if (col2 & 1) {
                write_page->pal[1] = palette_256[3];
                write_page->pal[2] = palette_256[5];
                write_page->pal[3] = palette_256[7];
            } else {
                write_page->pal[1] = palette_256[2];
                write_page->pal[2] = palette_256[4];
                write_page->pal[3] = palette_256[6];
            }
        }
        goto done;
    }
    if (write_page->compatible_mode == 0) {
        if (passed & 1)
            if (col1 > 31)
                goto error;
        if (passed & 2)
            if (col2 > 15)
                goto error;
        if (passed & 1)
            write_page->color = col1;
        if (passed & 2)
            write_page->background_color = H3C0_blink_enable ? (col2 & 7) : col2;
        goto done;
    }
error:
    error(5);
done:
    if (opi != -1)
        sub__dest(sod); // reset old destination, if required
    return;
}

void defaultcolors() {
    write_page->color = 15;
    write_page->background_color = 0;
    if (write_page->compatible_mode == 0) {
        write_page->color = 7;
        write_page->background_color = 0;
    }
    if (write_page->compatible_mode == 1) {
        write_page->color = 3;
        write_page->background_color = 0;
    }
    if (write_page->compatible_mode == 2) {
        write_page->color = 1;
        write_page->background_color = 0;
    }
    if (write_page->compatible_mode == 10) {
        write_page->color = 3;
        write_page->background_color = 0;
    }
    if (write_page->compatible_mode == 11) {
        write_page->color = 1;
        write_page->background_color = 0;
    }
    if (write_page->compatible_mode == 32) {
        write_page->color = 0xFFFFFFFF;
        write_page->background_color = 0xFF000000;
    }
    write_page->draw_color = write_page->color;
    return;
}

// Note: Cannot be used to setup page 0, just to validate it
void validatepage(int32_t n) {
    static int32 i, i2;
    // add new page indexes if necessary
    if (n >= pages) {
        i = n + 1;
        page = (int32 *)realloc(page, i * 4);
        memset(page + pages, 0, (i - pages) * 4);
        pages = i;
    }
    // create page at index n if none exists
    if (!page[n]) {
        // graphical (assumed)
        i = page[0];
        i2 = imgnew(img[i].width, img[i].height, img[i].compatible_mode);
        // modify based on page 0's attributes
        // i. link palette to page 0's palette (if necessary)
        if (img[i2].bytes_per_pixel != 4) {
            free(img[i2].pal);
            img[i2].flags ^= IMG_FREEPAL;
            img[i2].pal = img[i].pal;
        }
        // ii. set flags
        img[i2].flags |= IMG_SCREEN;
        // iii. inherit font
        selectfont(img[i].font, &img[i2]);
        // text
        //...
        page[n] = i2;
    }
    return;
} // validate_page

void qbg_screen(int32 mode, int32 color_switch, int32 active_page, int32 visual_page, int32 refresh, int32 passed) {
    if (is_error_pending())
        return;

    if (width8050switch) {
        if ((passed != 1) || mode)
            width8050switch = 0;
    }

    static int32 i, i2, i3, x, y, f, p;
    static img_struct *im;
    static int32 prev_width_in_characters, prev_height_in_characters;

    static int32 last_active_page = 0; // used for active page settings migration

    i = 0; // update flags
    // 1=mode change required
    // 2=page change required (used only to see if an early exit without locking is possible)

    i2 = page[0];
    if (passed & 1) {   // mode
        if (mode < 0) { // custom screen
            i3 = -mode;
            if (i3 >= nextimg) {
                error(258);
                return;
            } // within valid range?
            if (!img[i3].valid) {
                error(258);
                return;
            } // valid?
            if (i3 != i2)
                i = 1; // is mode changing?
        } else {
            if (mode == 3)
                goto error;
            if (mode == 4)
                goto error;
            if (mode == 5)
                goto error;
            if (mode == 6)
                goto error;
            if (mode > 13)
                goto error;
            // is mode changing?
            if (i2) {
                if (img[i2].compatible_mode != mode)
                    i = 1;
            } else
                i = 1;
            // force update if special parameters passed
            //(at present, only SCREEN 0 is ever called with these overrides, so handling
            // of these is done only in the SCREEN 0 section of the SCREEN sub)
            if ((sub_screen_width_in_characters != -1) || (sub_screen_height_in_characters != -1) || (sub_screen_font != -1))
                i = 1;
        }
    }

    if (passed & 4) { // active page
        if (active_page < 0)
            goto error;
        if (!(passed & 8)) { // if visual page not specified, set it to the active page
            passed |= 8;
            visual_page = active_page;
        }
        if (!(i & 1)) { // mode not changing
            // validate the passed active page, then see if it is the currently selected page
            validatepage(active_page);
            i2 = page[active_page];
            if ((i2 != read_page_index) || (i2 != write_page_index))
                i |= 2;
        }
    } // passed&4

    if (passed & 8) { // visual page
        i3 = visual_page;
        if (i3 < 0)
            goto error;
        if (!(i & 1)) { // mode not changing
            validatepage(visual_page);
            i2 = page[visual_page];
            if (i2 != display_page_index)
                i |= 2;
        }
    } // passed&8

    // if no changes need to be made exit before locking
    if (!i)
        return;

    if (autodisplay) {
        if (lock_display_required) { // on init of main (), attempting a lock would create an infinite loop
            if (i & 1) {             // avoid locking when only changing the screen page
                if (lock_display == 0)
                    lock_display = 1; // request lock
                while (lock_display != 2) {
                    Sleep(0);
                }
            }
        }
    }

    screen_last_valid = 0; // ignore cache used to update the screen on next update

    if (passed & 1) { // mode
        if (i & 1) {  // mode change necessary

            // calculate previous width & height if possible
            prev_width_in_characters = 0;
            prev_height_in_characters = 0;
            if ((i = page[0])) { // currently in a screen mode?
                im = &img[i];
                if (!im->compatible_mode) {
                    prev_width_in_characters = im->width;
                    prev_height_in_characters = im->height;
                } else {
                    x = fontwidth[im->font];
                    if (!x)
                        x = 1;
                    prev_width_in_characters = im->width / x;
                    prev_height_in_characters = im->height / fontheight[im->font];
                }
            } // currently in a screen mode

            // free any previously allocated surfaces
            // free pages in reverse order
            if (page[0]) { // currently in a screen mode?
                for (i = 1; i < pages; i++) {
                    if ((i2 = page[i])) {
                        // manual delete, freeing video pages is usually illegal
                        if (img[i2].flags & IMG_FREEMEM)
                            free(img[i2].offset); // free pixel data
                        freeimg(i2);
                    } // i2
                } // i
                i = page[0];
                if (sub_screen_keep_page0) {
                    img[i].flags ^= IMG_SCREEN;
                } else {
                    if (img[i].flags & IMG_FREEMEM)
                        free(img[i].offset); // free pixel data
                    if (img[i].flags & IMG_FREEPAL)
                        free(img[i].pal); // free palette
                    freeimg(i);
                }
            } // currently in a screen mode
            sub_screen_keep_page0 = 0; // reset to default status

            pages = 1;
            page[0] = 0;

            if (mode < 0) { // custom screen
                i = -mode;
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
                sub_screen_keep_page0 = 1;
            }

            // 320 x 200 graphics
            // 40 x 25 text format, character box size of 8 x 8
            // Assignment of up to 256K colors to up to 256 attributes
            if (mode == 13) {
                i = imgframe(&cmem[655360], 320, 200, 13);
                memset(img[i].offset, 0, 320 * 200);
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 13

            // 640 x 480 graphics
            // 80 x 30 or 80 x 60 text format, character box size of 8 x 16 or 8 x 8
            // Assignment of up to 256K colors to 16 attributes
            if (mode == 12) {
                i = imgnew(640, 480, 12);
                if ((prev_width_in_characters == 80) && (prev_height_in_characters == 60))
                    selectfont(8, &img[i]); // override default font
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 12

            /*
                Screen 11
                \A6 640 x 480 graphics
                \A6 80 x 30 or 80 x 60 text format, character box size of 8 x 16 or 8 x 8
                \A6 Assignment of up to 256K colors to 2 attributes
            */
            if (mode == 11) {
                i = imgnew(640, 480, 11);
                if ((prev_width_in_characters == 80) && (prev_height_in_characters == 60))
                    selectfont(8, &img[i]); // override default font
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 11

            // SCREEN 10: 640 x 350 graphics, monochrome monitor only
            //  \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
            //  \A6 128K page size, page range is 0 (128K) or 0-1 (256K)
            //  \A6 Up to 9 pseudocolors assigned to 4 attributes
            /*
                'colors swap every half second!
                'using PALETTE does NOT swap color indexes
                '0 black-black
                '1 black-grey
                '2 black-white
                '3 grey-black
                '4 grey-grey
                '5 grey-white
                '6 white-black
                '7 white-grey
                '8 white-white
                '*IMPORTANT* QB sets initial values up different to default palette!
                '0 block-black(0)
                '1 grey-grey(4)
                '2 white-black(6)
                '3 white-white(8)
            */
            if (mode == 10) {
                i = imgnew(640, 350, 10);
                if ((prev_width_in_characters == 80) && (prev_height_in_characters == 43))
                    selectfont(8, &img[i]); // override default font
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];

            } // 10

            /*
                SCREEN 9: 640 x 350 graphics
                \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
                \A6 64K page size, page range is 0 (64K);
                128K page size, page range is 0 (128K) or 0-1 (256K)
                \A6 16 colors assigned to 4 attributes (64K adapter memory), or
                64 colors assigned to 16 attributes (more than 64K adapter memory)
            */
            if (mode == 9) {
                i = imgnew(640, 350, 9);
                if ((prev_width_in_characters == 80) && (prev_height_in_characters == 43))
                    selectfont(8, &img[i]); // override default font
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 9

            /*
                SCREEN 8: 640 x 200 graphics
                \A6 80 x 25 text format, 8 x 8 character box
                \A6 64K page size, page ranges are 0 (64K), 0-1 (128K), or 0-3 (246K)
                \A6 Assignment of 16 colors to any of 16 attributes
            */
            if (mode == 8) {
                i = imgnew(640, 200, 8);
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 8

            /*
                SCREEN 7: 320 x 200 graphics
                \A6 40 x 25 text format, character box size 8 x 8
                \A6 32K page size, page ranges are 0-1 (64K), 0-3 (128K), or 0-7 (256K)
                \A6 Assignment of 16 colors to any of 16 attributes
            */
            if (mode == 7) {
                i = imgnew(320, 200, 7);
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 7

            /*
                SCREEN 4:
                \A6 Supports Olivetti (R) Personal Computers models M24, M240, M28,
                M280, M380, M380/C, M380/T and AT&T (R) Personal Computers 6300
                series
                \A6 640 x 400 graphics
                \A6 80 x 25 text format, 8 x 16 character box
                \A6 1 of 16 colors assigned as the foreground color (selected by the
                COLOR statement); background is fixed at black.
            */
            // Note: QB64 will not support SCREEN 4

            /*
                SCREEN 3: Hercules adapter required, monochrome monitor only
                \A6 720 x 348 graphics
                \A6 80 x 25 text format, 9 x 14 character box
                \A6 2 screen pages (1 only if a second display adapter is installed)
                \A6 PALETTE statement not supported
            */
            // Note: QB64 will not support SCREEN 3

            /*
                SCREEN 2: 640 x 200 graphics
                \A6 80 x 25 text format with character box size of 8 x 8
                \A6 16 colors assigned to 2 attributes with EGA or VGA
            */
            if (mode == 2) {
                i = imgnew(640, 200, 2);
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 2

            /*
                SCREEN 1: 320 x 200 graphics
                \A6 40 x 25 text format, 8 x 8 character box
                \A6 16 background colors and one of two sets of 3 foreground colors assigned
                using COLOR statement with CGA
                \A6 16 colors assigned to 4 attributes with EGA or VGA
            */
            if (mode == 1) {
                i = imgnew(320, 200, 1);
                page[0] = i;
                img[i].flags |= IMG_SCREEN;
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 1

            /*
                MDPA, CGA, EGA, or VGA Adapter Boards
                SCREEN 0: Text mode only
                \A6 Either 40 x 25, 40 x 43, 40 x 50, 80 x 25, 80 x 43, or 80 x 50 text format
                with 8 x 8 character box size (8 x 14, 9 x 14, or 9 x 16 with EGA or VGA)
                \A6 16 colors assigned to 2 attributes
                \A6 16 colors assigned to any of 16 attributes (with CGA or EGA)
                \A6 64 colors assigned to any of 16 attributes (with EGA or VGA)
            */
            /*
                granularity from &HB800
                4096 in 80x25
                2048 in 40x25
                6880 in 80x43 (80x43x2=6880)
                3440 in 40x43 (40x43x2=3440)
                8000 in 80x50 (80x50x2=8000)
                4000 in 40x50 (40x50x2=4000)
            */
            if (mode == 0) {

                if ((sub_screen_width_in_characters != -1) && (sub_screen_height_in_characters != -1) && (sub_screen_font != -1)) {
                    x = sub_screen_width_in_characters;
                    y = sub_screen_height_in_characters;
                    f = sub_screen_font;
                    sub_screen_width_in_characters = -1;
                    sub_screen_height_in_characters = -1;
                    sub_screen_font = -1;
                    goto gotwidth;
                }
                if (sub_screen_width_in_characters != -1) {
                    x = sub_screen_width_in_characters;
                    sub_screen_width_in_characters = -1;
                    y = 25;
                    f = 16; // default
                    if (prev_height_in_characters == 43) {
                        y = 43;
                        f = 14;
                    }
                    if (prev_height_in_characters == 50) {
                        y = 50;
                        f = 8;
                    }
                    if (x == 40)
                        f++;
                    goto gotwidth;
                }
                if (sub_screen_height_in_characters != -1) {
                    y = sub_screen_height_in_characters;
                    sub_screen_height_in_characters = -1;
                    f = 16; // default
                    if (y == 43)
                        f = 14;
                    if (y == 50)
                        f = 8;
                    x = 80; // default
                    if (prev_width_in_characters == 40) {
                        f++;
                        x = 40;
                    }
                    goto gotwidth;
                }

                if ((prev_width_in_characters == 80) && (prev_height_in_characters == 50)) {
                    x = 80;
                    y = 50;
                    f = 8;
                    goto gotwidth;
                }
                if ((prev_width_in_characters == 40) && (prev_height_in_characters == 50)) {
                    x = 40;
                    y = 50;
                    f = 8 + 1;
                    goto gotwidth;
                }
                if ((prev_width_in_characters == 80) && (prev_height_in_characters == 43)) {
                    x = 80;
                    y = 43;
                    f = 8;
                    goto gotwidth;
                }
                if ((prev_width_in_characters == 40) && (prev_height_in_characters == 43)) {
                    x = 40;
                    y = 43;
                    f = 8 + 1;
                    goto gotwidth;
                }
                if ((prev_width_in_characters == 40) && (prev_height_in_characters == 25)) {
                    x = 40;
                    y = 25;
                    f = 16 + 1;
                    goto gotwidth;
                }
                x = 80;
                y = 25;
                f = 16;
            gotwidth:;
                i2 = x * y * 2; // default granularity
                // specific granularities which cannot be calculated
                if ((x == 40) && (y == 25) && (f = (16 + 1)))
                    i2 = 2048;
                if ((x == 80) && (y == 25) && (f = 16))
                    i2 = 4096;
                p = 65536 / i2; // number of pages to allocate in cmem
                if (p > 8)
                    p = 8; // limit cmem pages to 8
                // make sure 8 page indexes exist
                if (7 >= pages) {
                    i = 7 + 1;
                    page = (int32 *)realloc(page, i * 4);
                    memset(page + pages, 0, (i - pages) * 4);
                    pages = i;
                }
                for (i3 = 0; i3 < 8; i3++) {
                    if (i3 < p) {
                        i = imgframe(&cmem[753664 + i2 * i3], x, y, 0);
                    } else {
                        i = imgnew(x, y, 0);
                    }
                    selectfont(f, &img[i]);
                    img[i].flags |= IMG_SCREEN;
                    page[i3] = i;
                }
                // text-clear 64K after seg. &HB800
                for (i = 0; i < 65536; i += 2) {
                    cmem[753664 + i] = 32;
                    cmem[753664 + i + 1] = 7;
                } // init. 64K of memory after B800
                i = page[0];
                display_page_index = i;
                display_page = &img[i];
                write_page_index = i;
                write_page = &img[i];
                read_page_index = i;
                read_page = &img[i];
            } // 0

            write_page->draw_ta = 0.0;
            write_page->draw_scale = 1.0; // reset DRAW attributes (of write_page)

            last_active_page = 0;

            key_display_redraw = 1;
            key_update();

        } // setmode
    } // passed MODE

    // note: changing the active or visual page reselects the default colors!
    if (passed & 4) { // SCREEN ?,?,X,? (active_page)
        i = active_page;
        validatepage(i);
        i = page[i];
        if ((write_page_index != i) || (read_page_index != i)) {
            write_page_index = i;
            write_page = &img[i];
            read_page_index = i;
            read_page = &img[i];
            defaultcolors();
            // reset VIEW PRINT state
            write_page->top_row = 1;
            if (!write_page->text)
                write_page->bottom_row = (write_page->height / write_page->font);
            else
                write_page->bottom_row = write_page->height;
            if (write_page->cursor_y > write_page->bottom_row)
                write_page->cursor_y = 1;
            write_page->bottom_row--;
            if (write_page->bottom_row <= 0)
                write_page->bottom_row = 1;

            // active page migration
            // note: transfers any screen settings which are maintained during a QBASIC active page switch
            if (last_active_page != active_page) {
                static img_struct *old_page;
                old_page = &img[page[last_active_page]];
                // WINDOW settings
                /*
                    SCREEN 7
                    WINDOW (0, 0)-(1, 1)
                    SCREEN 7, , 1, 1
                    PSET (.5, .5), 14
                */
                // VIEW settings
                /*
                    SCREEN 7
                    VIEW SCREEN (50, 50)-(100, 100)
                    SCREEN 7, , 1, 1
                    LINE (0, 0)-(1000, 1000), 1, BF
                */
                // GRAPHICS CURSOR LOCATION
                //(proven)
                // NOT MAINTAINED:
                // X color settings (for both text and graphics)
                // X text cursor location
                // X draw color (reset, as in QBASIC, by defaultcolors())
                if (!write_page->text) {
                    memcpy(&write_page->apm_p1, &old_page->apm_p1, (uint32)(&write_page->apm_p2 - &write_page->apm_p1));
                }
                last_active_page = active_page;
            } // active page migration
        }

    } // passed&4

    if (passed & 8) { // SCREEN ?,?,?,X (visual_page)
        i = visual_page;
        validatepage(i);
        i = page[i];
        if (display_page_index != i) {
            display_page_index = i;
            display_page = &img[i];
            defaultcolors();
            // reset VIEW PRINT state
            write_page->top_row = 1;
            if (!write_page->text)
                write_page->bottom_row = (write_page->height / write_page->font);
            else
                write_page->bottom_row = write_page->height;
            if (write_page->cursor_y > write_page->bottom_row)
                write_page->cursor_y = 1;
            write_page->bottom_row--;
            if (write_page->bottom_row <= 0)
                write_page->bottom_row = 1;
        }
    } // passed&8

    if (autodisplay) {
        if (lock_display_required)
            lock_display = 0; // release lock
    }

    return;
error:
    error(5);
    return;
} // screen (end)

void sub_pcopy(int32 src, int32 dst) {
    if (is_error_pending())
        return;
    static img_struct *s, *d;
    // validate
    if (src >= 0) {
        validatepage(src);
        s = &img[page[src]];
    } else {
        src = -src;
        if (src >= nextimg)
            goto error;
        s = &img[src];
        if (!s->valid)
            goto error;
    }
    if (dst >= 0) {
        validatepage(dst);
        d = &img[page[dst]];
    } else {
        dst = -dst;
        if (dst >= nextimg)
            goto error;
        d = &img[dst];
        if (!d->valid)
            goto error;
    }
    if (s == d)
        return;
    if (s->bytes_per_pixel != d->bytes_per_pixel)
        goto error;
    if ((s->height != d->height) || (s->width != d->width))
        goto error;
    if (s->bytes_per_pixel == 1) {
        if (d->mask < s->mask)
            goto error; // cannot copy onto a palette image with less colors
    }
    memcpy(d->offset, s->offset, d->width * d->height * d->bytes_per_pixel);
    return;
error:

    error(5);
    return;
}

void qbsub_width(int32 option, int32 value1, int32 value2, int32 value3, int32 value4, int32 passed) {
    //[{#|LPRINT}][?],[?]
    static int32 i, i2;

    if (is_error_pending())
        return;

    if (option == 0) { // WIDTH [?][,?]

        width8050switch = 0;

        static uint32 col, col2;

        // used to restore scaling after simple font changes
        // QBASIC/4.5/7.1: PMAP uses old scaling values after WIDTH change
        static float window_x1, window_y1, window_x2, window_y2;

        // Specifics:
        // MODE 0: Changes the resolution based on the desired width
        //        Horizontal width of 1 to 40 uses a double width font
        //        Heights from 1 to 42 use font height 16 pixels
        //        Heights from 43 to 49 use font height 14 pixels
        //        Heights from 50 to ? use font height 8 pixels
        // MODES 1-13: The resolution IS NOT CHANGED
        //            The font is changed to a font usually available for that screen
        //            mode, if available, that fits the given dimensions EXACTLY
        //            If not possible, it may jump back to SCREEN 0 in some instances
        //            just as it did in QBASIC
        // 256/32 BIT MODES: The font is unchanged
        //                  The resolution is changed using the currently selected font
        // note:
        // COLOR selection is kept, all other values are lost (if staying in same "mode")
        static int32 f, f2, width, height;

        width = value1;
        height = value2;

#ifdef QB64_WINDOWS
        if (write_page->console) {
            SECURITY_ATTRIBUTES SecAttribs = {sizeof(SECURITY_ATTRIBUTES), 0, 1};
            HANDLE cl_conout = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, &SecAttribs, OPEN_EXISTING, 0, 0);
            HANDLE hConsole = GetStdHandle(STD_OUTPUT_HANDLE);
            CONSOLE_SCREEN_BUFFER_INFO cl_bufinfo;

            GetConsoleScreenBufferInfo(cl_conout, &cl_bufinfo); // get the screen buffer information, for blank entries

            if (width <= 0)
                width = cl_bufinfo.srWindow.Right - cl_bufinfo.srWindow.Left + 1;
            ; // if width is omitted, then use existing width
            if (height <= 0)
                height = cl_bufinfo.srWindow.Bottom - cl_bufinfo.srWindow.Top + 1;
            ; // if height is omitted, then use existing height
            if (value3 <= 0)
                value3 = cl_bufinfo.dwSize.X; // if bufferwidth is omitted, then use existing buffer width
            if (value4 <= 0)
                value4 = cl_bufinfo.dwSize.Y; // same as above, but for height
            if (value3 < value1)
                value3 = value1; // don't make the buffer width smaller than the console width itself
            if (value4 < value2)
                value4 = value2; // and don't make that buffer height smaller than the console height

            SMALL_RECT rect = {0, 0, (SHORT)(width - 1), (SHORT)(height - 1)};
            COORD bufferSize = {(SHORT)value3, (SHORT)value4};
            SetConsoleScreenBufferSize(hConsole, bufferSize); // set the buffer
            SetConsoleWindowInfo(hConsole, TRUE, &rect);      // set the console itself
            return;
        }
#endif

        if ((!(passed & 1)) && (!(passed & 2)))
            goto error; // cannot omit both arguments

        if ((write_page->compatible_mode == 32) || (write_page->compatible_mode == 256)) {

            if (!(passed & 1)) { // width omitted
                width = write_page->width;
            } else {
                if (width <= 0)
                    goto error;
                i = fontwidth[write_page->font];
                if (!i)
                    i = 1;
                width *= i;
            }

            if (!(passed & 2)) { // height omitted
                height = write_page->height;
            } else {
                if (height <= 0)
                    goto error;
                height *= fontheight[write_page->font];
            }

            // width & height are now the desired dimensions

            if ((width == write_page->width) && (height == write_page->height))
                return; // no change required

            if (write_page->flags & IMG_SCREEN) {
                // delete pages 1-?
                for (i = 1; i < pages; i++) {
                    if ((i2 = page[i])) {
                        if (display_page_index == i2) {
                            display_page_index = page[0];
                            display_page = &img[display_page_index];
                        }
                        if (read_page_index == i2) {
                            read_page_index = display_page_index;
                            read_page = display_page;
                        }
                        if (write_page_index == i2) {
                            write_page_index = display_page_index;
                            write_page = display_page;
                        }
                        // manual delete, freeing video pages is usually illegal
                        if (img[i2].flags & IMG_FREEMEM)
                            free(img[i2].offset); // free pixel data
                        freeimg(i2);
                    }
                } // i
            }

            if (autodisplay) {
                if (write_page->flags & IMG_SCREEN) {
                    if (lock_display_required) {
                        if (lock_display == 0)
                            lock_display = 1;
                        while (lock_display != 2) {
                            Sleep(0);
                        }
                    }
                }
            }

            col = write_page->color;
            col2 = write_page->background_color;
            f = write_page->font;
            // change resolution
            write_page->width = width;
            write_page->height = height;
            if (write_page->flags & IMG_FREEMEM) {
                free(write_page->offset); // free pixel data
                write_page->offset = (uint8 *)calloc(width * height * write_page->bytes_per_pixel, 1);
            } else { // frame?
                memset(write_page->offset, 0, width * height * write_page->bytes_per_pixel);
            }
            imgrevert(write_page_index);
            write_page->color = col;
            write_page->background_color = col2;
            selectfont(f, write_page);

            if (autodisplay) {
                if (write_page->flags & IMG_SCREEN) {
                    if (lock_display_required)
                        lock_display = 0; // release lock
                }
            }

            return;

        } // 32/256

        if (!(passed & 1)) { // width omitted
            if (height <= 0)
                goto error;

            if (!write_page->compatible_mode) { // 0
                f = 8;
                if (height <= 49)
                    f = 14;
                if (height <= 42)
                    f = 16;
                width = write_page->width;
                if (width <= 40)
                    f++;
                if ((write_page->font == f) && (write_page->height == height))
                    return; // no change
                sub_screen_height_in_characters = height;
                sub_screen_width_in_characters = width;
                sub_screen_font = f;
                qbg_screen(0, 0, 0, 0, 0, 1);
                return;
            } // 0

            if (((write_page->compatible_mode >= 1) && (write_page->compatible_mode <= 8)) || (write_page->compatible_mode == 13)) {
                if (write_page->height == height * 8) { // correct resolution
                    if (write_page->font == 8)
                        return; // correct font, no change required
                    if (write_page->flags & IMG_SCREEN) {
                        // delete pages 1-?
                        for (i = 1; i < pages; i++) {
                            if ((i2 = page[i])) {
                                if (display_page_index == i2) {
                                    display_page_index = page[0];
                                    display_page = &img[display_page_index];
                                }
                                if (read_page_index == i2) {
                                    read_page_index = display_page_index;
                                    read_page = display_page;
                                }
                                if (write_page_index == i2) {
                                    write_page_index = display_page_index;
                                    write_page = display_page;
                                }
                                // manual delete, freeing video pages is usually illegal
                                if (img[i2].flags & IMG_FREEMEM)
                                    free(img[i2].offset); // free pixel data
                                freeimg(i2);
                            }
                        } // i
                    }
                    col = write_page->color;
                    col2 = write_page->background_color;
                    imgrevert(write_page_index);
                    write_page->color = col;
                    write_page->background_color = col2;
                    selectfont(8, write_page);
                    return;
                } // correct resolution
                // fall through
            } // modes 1-8

            /*
                SCREEN 9: 640 x 350 graphics
                \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
                \A6 64K page size, page range is 0 (64K);
                128K page size, page range is 0 (128K) or 0-1 (256K)
                \A6 16 colors assigned to 4 attributes (64K adapter memory), or
                64 colors assigned to 16 attributes (more than 64K adapter memory)
                SCREEN 10: 640 x 350 graphics, monochrome monitor only
                \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
                \A6 128K page size, page range is 0 (128K) or 0-1 (256K)
                \A6 Up to 9 pseudocolors assigned to 4 attributes
            */
            if ((write_page->compatible_mode >= 9) && (write_page->compatible_mode <= 10)) {
                f = 0;
                if (write_page->height == height * 8)
                    f = 8;
                if (write_page->height == height * 14)
                    f = 14;
                if ((height == 43) && (write_page->height == 350))
                    f = 8; //?x350,8x8
                if (f) {   // correct resolution
                    if (write_page->font == f)
                        return; // correct font, no change required
                    if (write_page->flags & IMG_SCREEN) {
                        // delete pages 1-?
                        for (i = 1; i < pages; i++) {
                            if ((i2 = page[i])) {
                                if (display_page_index == i2) {
                                    display_page_index = page[0];
                                    display_page = &img[display_page_index];
                                }
                                if (read_page_index == i2) {
                                    read_page_index = display_page_index;
                                    read_page = display_page;
                                }
                                if (write_page_index == i2) {
                                    write_page_index = display_page_index;
                                    write_page = display_page;
                                }
                                // manual delete, freeing video pages is usually illegal
                                if (img[i2].flags & IMG_FREEMEM)
                                    free(img[i2].offset); // free pixel data
                                freeimg(i2);
                            }
                        } // i
                    }
                    col = write_page->color;
                    col2 = write_page->background_color;
                    window_x1 = write_page->window_x1;
                    window_x2 = write_page->window_x2;
                    window_y1 = write_page->window_y1;
                    window_y2 = write_page->window_y2;
                    imgrevert(write_page_index);
                    qbg_sub_window(window_x1, window_y1, window_x2, window_y2, 1 + 2);
                    write_page->clipping_or_scaling = 0;
                    write_page->color = col;
                    write_page->background_color = col2;
                    selectfont(f, write_page);
                    return;
                } // correct resolution
                // fall through
            } // modes 9,10

            if ((write_page->compatible_mode >= 11) && (write_page->compatible_mode <= 12)) {
                f = 0;
                if (write_page->height == height * 8)
                    f = 8;
                if (write_page->height == height * 16)
                    f = 16;
                if (f) { // correct resolution
                    if (write_page->font == f)
                        return; // correct font, no change required
                    if (write_page->flags & IMG_SCREEN) {
                        // delete pages 1-?
                        for (i = 1; i < pages; i++) {
                            if ((i2 = page[i])) {
                                if (display_page_index == i2) {
                                    display_page_index = page[0];
                                    display_page = &img[display_page_index];
                                }
                                if (read_page_index == i2) {
                                    read_page_index = display_page_index;
                                    read_page = display_page;
                                }
                                if (write_page_index == i2) {
                                    write_page_index = display_page_index;
                                    write_page = display_page;
                                }
                                // manual delete, freeing video pages is usually illegal
                                if (img[i2].flags & IMG_FREEMEM)
                                    free(img[i2].offset); // free pixel data
                                freeimg(i2);
                            }
                        } // i
                    }
                    col = write_page->color;
                    col2 = write_page->background_color;
                    window_x1 = write_page->window_x1;
                    window_x2 = write_page->window_x2;
                    window_y1 = write_page->window_y1;
                    window_y2 = write_page->window_y2;
                    imgrevert(write_page_index);
                    qbg_sub_window(window_x1, window_y1, window_x2, window_y2, 1 + 2);
                    write_page->clipping_or_scaling = 0;
                    write_page->color = col;
                    write_page->background_color = col2;
                    selectfont(f, write_page);
                    return;
                } // correct resolution
                // fall through
            } // modes 11,12

            // fall through:
            if ((height == 25) || (height == 50) || (height == 43)) {
                sub_screen_height_in_characters = height;
                qbg_screen(0, 0, 0, 0, 0, 1);
                return;
            }

            goto error;

        } // width omitted

        if (!(passed & 2)) { // height omitted

            if (width <= 0)
                goto error;

            if (!write_page->compatible_mode) { // 0
                height = write_page->height;
                f = 8;
                if (height <= 49)
                    f = 14;
                if (height <= 42)
                    f = 16;
                if (width <= 40)
                    f++;
                if ((write_page->font == f) && (write_page->width == width))
                    return; // no change
                sub_screen_height_in_characters = height;
                sub_screen_width_in_characters = width;
                sub_screen_font = f;
                qbg_screen(0, 0, 0, 0, 0, 1);
                return;
            } // 0

            if (((write_page->compatible_mode >= 1) && (write_page->compatible_mode <= 8)) || (write_page->compatible_mode == 13)) {
                if (write_page->width == width * 8) { // correct resolution
                    if (write_page->font == 8)
                        return; // correct font, no change required
                    if (write_page->flags & IMG_SCREEN) {
                        // delete pages 1-?
                        for (i = 1; i < pages; i++) {
                            if ((i2 = page[i])) {
                                if (display_page_index == i2) {
                                    display_page_index = page[0];
                                    display_page = &img[display_page_index];
                                }
                                if (read_page_index == i2) {
                                    read_page_index = display_page_index;
                                    read_page = display_page;
                                }
                                if (write_page_index == i2) {
                                    write_page_index = display_page_index;
                                    write_page = display_page;
                                }
                                // manual delete, freeing video pages is usually illegal
                                if (img[i2].flags & IMG_FREEMEM)
                                    free(img[i2].offset); // free pixel data
                                freeimg(i2);
                            }
                        } // i
                    }
                    col = write_page->color;
                    col2 = write_page->background_color;
                    imgrevert(write_page_index);
                    write_page->color = col;
                    write_page->background_color = col2;
                    selectfont(8, write_page);
                    return;
                } // correct resolution
                // fall through
            } // modes 1-8

            /*
                SCREEN 9: 640 x 350 graphics
                \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
                \A6 64K page size, page range is 0 (64K);
                128K page size, page range is 0 (128K) or 0-1 (256K)
                \A6 16 colors assigned to 4 attributes (64K adapter memory), or
                64 colors assigned to 16 attributes (more than 64K adapter memory)
                SCREEN 10: 640 x 350 graphics, monochrome monitor only
                \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
                \A6 128K page size, page range is 0 (128K) or 0-1 (256K)
                \A6 Up to 9 pseudocolors assigned to 4 attributes
            */
            if ((write_page->compatible_mode >= 9) && (write_page->compatible_mode <= 10)) {
                f = 0;
                if (write_page->width == width * 8)
                    f = 8;
                if (f) { // correct resolution
                    f2 = fontheight[write_page->font];
                    if (f2 > 8)
                        f = 14;
                    if (write_page->font == f)
                        return; // correct font, no change required
                    if (write_page->flags & IMG_SCREEN) {
                        // delete pages 1-?
                        for (i = 1; i < pages; i++) {
                            if ((i2 = page[i])) {
                                if (display_page_index == i2) {
                                    display_page_index = page[0];
                                    display_page = &img[display_page_index];
                                }
                                if (read_page_index == i2) {
                                    read_page_index = display_page_index;
                                    read_page = display_page;
                                }
                                if (write_page_index == i2) {
                                    write_page_index = display_page_index;
                                    write_page = display_page;
                                }
                                // manual delete, freeing video pages is usually illegal
                                if (img[i2].flags & IMG_FREEMEM)
                                    free(img[i2].offset); // free pixel data
                                freeimg(i2);
                            }
                        } // i
                    }
                    col = write_page->color;
                    col2 = write_page->background_color;
                    window_x1 = write_page->window_x1;
                    window_x2 = write_page->window_x2;
                    window_y1 = write_page->window_y1;
                    window_y2 = write_page->window_y2;
                    imgrevert(write_page_index);
                    qbg_sub_window(window_x1, window_y1, window_x2, window_y2, 1 + 2);
                    write_page->clipping_or_scaling = 0;
                    write_page->color = col;
                    write_page->background_color = col2;
                    selectfont(f, write_page);
                    return;
                } // correct resolution
                // fall through
            } // modes 9,10

            if ((write_page->compatible_mode >= 11) && (write_page->compatible_mode <= 12)) {
                f = 0;
                if (write_page->width == width * 8)
                    f = 8;
                if (f) { // correct resolution
                    f2 = fontheight[write_page->font];
                    if (f2 > 8)
                        f = 16;
                    if (write_page->font == f)
                        return; // correct font, no change required
                    if (write_page->flags & IMG_SCREEN) {
                        // delete pages 1-?
                        for (i = 1; i < pages; i++) {
                            if ((i2 = page[i])) {
                                if (display_page_index == i2) {
                                    display_page_index = page[0];
                                    display_page = &img[display_page_index];
                                }
                                if (read_page_index == i2) {
                                    read_page_index = display_page_index;
                                    read_page = display_page;
                                }
                                if (write_page_index == i2) {
                                    write_page_index = display_page_index;
                                    write_page = display_page;
                                }
                                // manual delete, freeing video pages is usually illegal
                                if (img[i2].flags & IMG_FREEMEM)
                                    free(img[i2].offset); // free pixel data
                                freeimg(i2);
                            }
                        } // i
                    }
                    col = write_page->color;
                    col2 = write_page->background_color;
                    window_x1 = write_page->window_x1;
                    window_x2 = write_page->window_x2;
                    window_y1 = write_page->window_y1;
                    window_y2 = write_page->window_y2;
                    imgrevert(write_page_index);
                    qbg_sub_window(window_x1, window_y1, window_x2, window_y2, 1 + 2);
                    write_page->clipping_or_scaling = 0;
                    write_page->color = col;
                    write_page->background_color = col2;
                    selectfont(f, write_page);
                    return;
                } // correct resolution
                // fall through
            } // modes 11,12

            // fall through:
            if ((width == 40) || (width == 80)) {
                sub_screen_width_in_characters = width;
                qbg_screen(0, 0, 0, 0, 0, 1);
                return;
            }

            goto error;

        } // height omitted

        // both height & width passed

        if ((width <= 0) || (height <= 0))
            goto error;

        if (!write_page->compatible_mode) { // 0
            f = 8;
            if (height <= 49)
                f = 14;
            if (height <= 42)
                f = 16;
            if (width <= 40)
                f++;
            if ((write_page->font == f) && (write_page->width == width) && (write_page->height == height))
                return; // no change
            sub_screen_height_in_characters = height;
            sub_screen_width_in_characters = width;
            sub_screen_font = f;
            qbg_screen(0, 0, 0, 0, 0, 1);
            return;
        } // 0

        if (((write_page->compatible_mode >= 1) && (write_page->compatible_mode <= 8)) || (write_page->compatible_mode == 13)) {
            if ((write_page->width == width * 8) && (write_page->height == height * 8)) { // correct resolution
                if (write_page->font == 8)
                    return; // correct font, no change required
                if (write_page->flags & IMG_SCREEN) {
                    // delete pages 1-?
                    for (i = 1; i < pages; i++) {
                        if ((i2 = page[i])) {
                            if (display_page_index == i2) {
                                display_page_index = page[0];
                                display_page = &img[display_page_index];
                            }
                            if (read_page_index == i2) {
                                read_page_index = display_page_index;
                                read_page = display_page;
                            }
                            if (write_page_index == i2) {
                                write_page_index = display_page_index;
                                write_page = display_page;
                            }
                            // manual delete, freeing video pages is usually illegal
                            if (img[i2].flags & IMG_FREEMEM)
                                free(img[i2].offset); // free pixel data
                            freeimg(i2);
                        }
                    } // i
                }
                col = write_page->color;
                col2 = write_page->background_color;
                imgrevert(write_page_index);
                write_page->color = col;
                write_page->background_color = col2;
                selectfont(8, write_page);
                return;
            } // correct resolution
            // fall through
        } // modes 1-8

        /*
            SCREEN 9: 640 x 350 graphics
            \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
            \A6 64K page size, page range is 0 (64K);
            128K page size, page range is 0 (128K) or 0-1 (256K)
            \A6 16 colors assigned to 4 attributes (64K adapter memory), or
            64 colors assigned to 16 attributes (more than 64K adapter memory)
            SCREEN 10: 640 x 350 graphics, monochrome monitor only
            \A6 80 x 25 or 80 x 43 text format, 8 x 14 or 8 x 8 character box size
            \A6 128K page size, page range is 0 (128K) or 0-1 (256K)
            \A6 Up to 9 pseudocolors assigned to 4 attributes
        */
        if ((write_page->compatible_mode >= 9) && (write_page->compatible_mode <= 10)) {
            f = 0;
            if (write_page->width == width * 8) {
                if (write_page->height == height * 8)
                    f = 8;
                if (write_page->height == height * 14)
                    f = 14;
                if ((height == 43) && (write_page->height == 350))
                    f = 8; //?x350,8x8
            }
            if (f) { // correct resolution
                if (write_page->font == f)
                    return; // correct font, no change required
                if (write_page->flags & IMG_SCREEN) {
                    // delete pages 1-?
                    for (i = 1; i < pages; i++) {
                        if ((i2 = page[i])) {
                            if (display_page_index == i2) {
                                display_page_index = page[0];
                                display_page = &img[display_page_index];
                            }
                            if (read_page_index == i2) {
                                read_page_index = display_page_index;
                                read_page = display_page;
                            }
                            if (write_page_index == i2) {
                                write_page_index = display_page_index;
                                write_page = display_page;
                            }
                            // manual delete, freeing video pages is usually illegal
                            if (img[i2].flags & IMG_FREEMEM)
                                free(img[i2].offset); // free pixel data
                            freeimg(i2);
                        }
                    } // i
                }
                col = write_page->color;
                col2 = write_page->background_color;
                window_x1 = write_page->window_x1;
                window_x2 = write_page->window_x2;
                window_y1 = write_page->window_y1;
                window_y2 = write_page->window_y2;
                imgrevert(write_page_index);
                qbg_sub_window(window_x1, window_y1, window_x2, window_y2, 1 + 2);
                write_page->clipping_or_scaling = 0;
                write_page->color = col;
                write_page->background_color = col2;
                selectfont(f, write_page);
                return;
            } // correct resolution
            // fall through
        } // modes 9,10

        if ((write_page->compatible_mode >= 11) && (write_page->compatible_mode <= 12)) {
            f = 0;
            if (write_page->width == width * 8) {

                if (write_page->height == height * 8)
                    f = 8;

                if (write_page->height == height * 16)
                    f = 16;
            }
            if (f) { // correct resolution
                if (write_page->font == f)
                    return; // correct font, no change required
                if (write_page->flags & IMG_SCREEN) {
                    // delete pages 1-?
                    for (i = 1; i < pages; i++) {
                        if ((i2 = page[i])) {
                            if (display_page_index == i2) {
                                display_page_index = page[0];
                                display_page = &img[display_page_index];
                            }
                            if (read_page_index == i2) {
                                read_page_index = display_page_index;
                                read_page = display_page;
                            }
                            if (write_page_index == i2) {
                                write_page_index = display_page_index;
                                write_page = display_page;
                            }
                            // manual delete, freeing video pages is usually illegal
                            if (img[i2].flags & IMG_FREEMEM)
                                free(img[i2].offset); // free pixel data
                            freeimg(i2);
                        }
                    } // i
                }
                col = write_page->color;
                col2 = write_page->background_color;
                window_x1 = write_page->window_x1;
                window_x2 = write_page->window_x2;
                window_y1 = write_page->window_y1;
                window_y2 = write_page->window_y2;
                imgrevert(write_page_index);
                qbg_sub_window(window_x1, window_y1, window_x2, window_y2, 1 + 2);
                write_page->clipping_or_scaling = 0;
                write_page->color = col;
                write_page->background_color = col2;
                selectfont(f, write_page);
                return;
            } // correct resolution
            // fall through
        } // modes 11,12

        // fall through:
        if ((width == 40) || (width == 80)) {
            if ((height == 25) || (height == 50) || (height == 43)) {
                sub_screen_width_in_characters = width;
                sub_screen_height_in_characters = height;
                f = 16;
                if (height == 43)
                    f = 14;
                if (height == 50)
                    f = 8;
                if (width == 40)
                    f++;
                sub_screen_font = f;
                qbg_screen(0, 0, 0, 0, 0, 1);
                return;
            }

            goto error;

        } // WIDTH [?][,?]

    } // option==0

    if (option == 2) { // LPRINT
        if (passed != 1)
            goto error;
        if ((value1 < 1) || (value1 > 255))
            goto error;
        width_lprint = value1;
        return;
    } // option==2

    // file/device?
    //...

error:
    error(5);
    return;
}
