// The image statements: _NEWIMAGE, _COPYIMAGE, _FREEIMAGE, _SOURCE, _DEST, _DISPLAY, _BLEND, _DONTBLEND,
// _CLEARCOLOR, _SETALPHA, _WIDTH, _HEIGHT, _PIXELSIZE, _DEFAULTCOLOR, _BACKGROUNDCOLOR, _PALETTECOLOR and
// _COPYPALETTE. Generated code calls them (their declarations are in qbx.cpp), and so does the rest of libqb.

#include "libqb-common.h"

#include "error_handle.h"
#include "graphics.h"
#include "qblist.h"

#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <utility>

#ifdef QB64_WINDOWS
#    include <windows.h> // the console's size
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using uint8 = uint8_t;
using uint32 = uint32_t;

// libqb.cpp's state and functions that this code shares.
extern int32 HARDWARE_IMG_HANDLE_OFFSET;
extern int32 console_image;
extern uint32 display_page_index;
extern uint32 write_page_index;
extern uint32 read_page_index;
extern list *hardware_graphics_command_handles;
extern int64_t display_frame_order_next;
extern int32 first_hardware_command;
extern int32 last_hardware_command_added;
int32 new_hardware_img(int32 x, int32 y, uint32 *pixels, int32 flags);
hardware_img_struct *get_hardware_img(int32 handle);
int32 get_hardware_img_index(int32 handle);
uint32 newimg();
int32 freeimg(uint32 i);
int32 imgnew(int32 x, int32 y, int32 bpp);
void sub__font(int32 f, int32 i, int32 passed);

int32_t func__newimage(int32_t x, int32_t y, int32_t bpp, int32_t passed) {
    static int32 i;
    if (is_error_pending())
        return 0;
    if (x <= 0 || y <= 0) {
        error(5);
        return 0;
    }
    if (!passed) {
        bpp = write_page->compatible_mode;
    } else {
        i = 0;
        if (bpp >= 0 && bpp <= 2)
            i = 1;
        if (bpp >= 7 && bpp <= 13)
            i = 1;
        if (bpp == 256)
            i = 1;
        if (bpp == 32)
            i = 1;
        if (!i) {
            error(5);
            return 0;
        }
    }
    i = imgnew(x, y, bpp);
    if (!i)
        return -1;
    if (!passed) {
        // adopt palette
        if (write_page->pal) {
            memcpy(img[i].pal, write_page->pal, 1024);
        }
        // adopt font
        sub__font(write_page->font, -i, 1);
        // adopt colors
        img[i].color = write_page->color;
        img[i].background_color = write_page->background_color;
        // adopt transparent color
        img[i].transparent_color = write_page->transparent_color;
        // adopt blend state
        img[i].alpha_disabled = write_page->alpha_disabled;
        // adopt print mode
        img[i].print_mode = write_page->print_mode;
    }
    return -i;
}

int32_t func__copyimage(int32_t i, int32_t mode, int32_t passed) {
    static int32 i2, bytes;
    static img_struct *s, *d;
    if (is_error_pending())
        return 0;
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

    s = &img[i];

    if (passed & 1) {
        if (mode != s->compatible_mode) {
            if (mode != 33 || s->compatible_mode != 32) {
                error(5);
                return -1;
            }
            // create new buffered hardware image
            i2 = new_hardware_img(s->width, s->height, (uint32 *)s->offset32, NEW_HARDWARE_IMG__BUFFER_CONTENT | NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER);
            return i2 + HARDWARE_IMG_HANDLE_OFFSET;
        }
    }

    // duplicate structure
    i2 = newimg();
    d = &img[i2];
    memcpy(d, s, sizeof(img_struct));
    // don't duplicate the memory lock (if any),
    //_MEMIMAGE needs to obtain a new lock for the copy
    img[i2].lock_id = NULL;
    img[i2].lock_offset = NULL;
    // duplicate pixel data
    bytes = d->width * d->height * d->bytes_per_pixel;
    d->offset = (uint8 *)malloc(bytes);
    if (!d->offset) {
        freeimg(i2);
        return -1;
    }
    memcpy(d->offset, s->offset, bytes);
    d->flags |= IMG_FREEMEM;
    // duplicate palette
    if (d->pal) {
        d->pal = (uint32 *)malloc(1024);
        if (!d->pal) {
            free(d->offset);
            freeimg(i2);
            return -1;
        }
        memcpy(d->pal, s->pal, 1024);
        d->flags |= IMG_FREEPAL;
    }
    // adjust flags
    if (d->flags & IMG_SCREEN)
        d->flags ^= IMG_SCREEN;
    // return new handle
    return -i2;
}

void sub__freeimage(int32_t i, int32_t passed) {
    if (is_error_pending())
        return;
    if (passed) {
        if (i >= 0) { // validate i
            error(5);
            return; // The SCREEN's pages cannot be freed!
        } else {

            auto himg = get_hardware_img(i);
            if (himg) {
                flush_old_hardware_commands();
                // add command to free image
                // create new command handle & structure
                int32 hgch = list_add(hardware_graphics_command_handles);
                hardware_graphics_command_struct *hgc = (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, hgch);
                hgc->remove = 0;
                // set command values
                hgc->command = HARDWARE_GRAPHICS_COMMAND__FREEIMAGE_REQUEST;
                hgc->src_img = get_hardware_img_index(i);
                himg->valid = 0;

                // queue the command
                hgc->next_command = 0;
                hgc->order = display_frame_order_next;
                if (last_hardware_command_added) {
                    hardware_graphics_command_struct *hgc2 =
                        (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, last_hardware_command_added);
                    hgc2->next_command = hgch;
                }
                last_hardware_command_added = hgch;
                if (first_hardware_command == 0)
                    first_hardware_command = hgch;

                return;
            }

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
    if (img[i].flags & IMG_SCREEN) {
        error(5);
        return;
    } // The SCREEN's pages cannot be freed!
    if (write_page_index == i)
        sub__dest(-display_page_index);
    if (read_page_index == i)
        sub__source(-display_page_index);
    if (img[i].flags & IMG_FREEMEM)
        free(img[i].offset); // free pixel data (potential crash here)
    if (img[i].flags & IMG_FREEPAL)
        free(img[i].pal); // free palette
    freeimg(i);
}

void freeallimages() {
    static int32 i;
    // note: handles 0 & -1(1) are reserved
    for (i = 2; i < nextimg; i++) {
        if (img[i].valid && i != abs(console_image)) {
            if ((img[i].flags & IMG_SCREEN) == 0) { // The SCREEN's pages cannot be freed!
                sub__freeimage(-i, 1);
            }
        } // valid
    } // i
}

// Selecting images:

void sub__source(int32_t i) {
    if (is_error_pending())
        return;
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
    read_page_index = i;
    read_page = &img[i];
}

void sub__dest(int32_t i) {
    if (is_error_pending())
        return;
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
    write_page_index = i;
    write_page = &img[i];
}

int32_t func__source() {
    return -read_page_index;
}

int32_t func__dest() {
    return -write_page_index;
}

int32_t func__display() {
    return -display_page_index;
}

// Changing the settings of an image surface:

void sub__blend(int32 i, int32 passed) {
    if (is_error_pending())
        return;
    if (passed) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            auto himg = get_hardware_img(i);
            if (himg) {
                himg->alpha_disabled = 0;
                return;
            }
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
    if (img[i].bytes_per_pixel != 4) {
        error(5);
        return;
    }
    img[i].alpha_disabled = 0;
}

void sub__dontblend(int32 i, int32 passed) {
    if (is_error_pending())
        return;
    if (passed) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            auto himg = get_hardware_img(i);
            if (himg) {
                himg->alpha_disabled = 1;
                return;
            }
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
    if (img[i].bytes_per_pixel != 4)
        return;
    img[i].alpha_disabled = 1;
}

void sub__clearcolor(uint32 c, int32 i, int32 passed) {
    //--         _NONE->1       2       4
    // id.specialformat = "[{_NONE}][?][,?]"
    if (is_error_pending())
        return;
    static img_struct *im;
    static int32 z;
    static uint32 *lp, *last;
    static uint8 b_max, b_min, g_max, g_min, r_max, r_min;
    static uint8 *cp, *clast, v;
    if (passed & 4) {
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
    // text?
    if (im->text) {
        if (passed & 1) {
            if (passed & 2) {
                error(5);
                return;
            } // invalid options
            im->transparent_color = -1; // _CLEARCOLOR _NONE: disable transparency
            return;
        }
        if (!(passed & 2)) {
            error(5);
            return;
        } // invalid options
        if (c > 65535) {
            error(5);
            return;
        } // invalid cell value for a text surface
        im->transparent_color = (int32)c;
        return;
    }
    // palette?
    if (im->pal) {
        if (passed & 1) {
            if (passed & 2) {
                error(5);
                return;
            } // invalid options
            im->transparent_color = -1;
            return;
        }
        if (!(passed & 2)) {
            error(5);
            return;
        } // invalid options
        if (c > 255) {
            error(5);
            return;
        } // invalid color
        im->transparent_color = c;
        return;
    }
    // 32-bit? (alpha is ignored in this case)
    if (passed & 1) {
        if (passed & 2) {
            error(5);
            return;
        } // invalid options
        return; // no action
    }
    if (!(passed & 2)) {
        error(5);
        return;
    } // invalid options
    c &= 0xFFFFFF;
    last = im->offset32 + im->width * im->height;
    for (lp = im->offset32; lp < last; lp++) {
        if ((*lp & 0xFFFFFF) == c)
            *lp = c;
    }
    return;
}

// Changing/Using an image surface:

//_PUT "[(?,?)[-(?,?)]][,[?][,[?][,[(?,?)[-(?,?)]]]]]"
//(defined elsewhere)

//_IMGALPHA "?[,[?[{TO}?]][,?]]"
void sub__setalpha(int32 a, uint32 c, uint32 c2, int32 i, int32 passed) {
    //-->                             1        4        2
    static img_struct *im;
    static int32 z;
    static uint32 *lp, *last;
    static uint8 b_max, b_min, g_max, g_min, r_max, r_min, a_max, a_min;
    static uint8 *cp, *clast, v;
    if (is_error_pending())
        return;
    if (passed & 2) {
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
    if (im->pal) {
        error(5);
        return;
    } // does not work on paletted images!
    if (a < 0 || a > 255) {
        error(5);
        return;
    } // invalid range
    if (passed & 4) {
        // ranged
        if (c == c2)
            goto uniquerange;
        b_min = c & 0xFF;
        g_min = c >> 8 & 0xFF;
        r_min = c >> 16 & 0xFF;
        a_min = c >> 24 & 0xFF;
        b_max = c2 & 0xFF;
        g_max = c2 >> 8 & 0xFF;
        r_max = c2 >> 16 & 0xFF;
        a_max = c2 >> 24 & 0xFF;
        if (b_min > b_max)
            std::swap(b_min, b_max);

        if (g_min > g_max)
            std::swap(g_min, g_max);
        if (r_min > r_max)
            std::swap(r_min, r_max);
        if (a_min > a_max)
            std::swap(a_min, a_max);
        cp = im->offset;
        z = im->width * im->height;
    setalpha:
        if (z--) {
            v = *cp;
            if (v <= b_max && v >= b_min) {
                v = *(cp + 1);
                if (v <= g_max && v >= g_min) {
                    v = *(cp + 2);
                    if (v <= r_max && v >= r_min) {
                        v = *(cp + 3);
                        if (v <= a_max && v >= a_min) {
                            *(cp + 3) = a;
                        }
                    }
                }
            }
            cp += 4;
            goto setalpha;
        }
        return;
    }
    if (passed & 1) {
    uniquerange:
        // alpha of c=a
        c2 = a << 24;
        lp = im->offset32 - 1;
        last = im->offset32 + im->width * im->height - 1;
        while (lp < last) {
            if (*++lp == c) {
                *lp = (*lp & 0xFFFFFF) | c2;
            }
        }
        return;
    }
    // all alpha=a
    cp = im->offset - 1;
    clast = im->offset + im->width * im->height * 4 - 4;
    while (cp < clast) {
        *(cp += 4) = a;
    }
    return;
}

// Finding information about an image surface:

int32 func__width(int32 i, int32 passed) {
    if (is_error_pending())
        return 0;

#ifdef QB64_WINDOWS
    if ((read_page->console && !passed) || i == console_image) {
        SECURITY_ATTRIBUTES SecAttribs = {sizeof(SECURITY_ATTRIBUTES), 0, 1};
        HANDLE cl_conout = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, &SecAttribs, OPEN_EXISTING, 0, 0);
        CONSOLE_SCREEN_BUFFER_INFO cl_bufinfo;
        GetConsoleScreenBufferInfo(cl_conout, &cl_bufinfo);
        return cl_bufinfo.srWindow.Right - cl_bufinfo.srWindow.Left + 1;
    }
#endif

    if (passed) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            auto himg = get_hardware_img(i);
            if (himg) {
                return himg->w;
            }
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
    return img[i].width;
}

int32 func__height(int32 i, int32 passed) {
    if (is_error_pending())
        return 0;

#ifdef QB64_WINDOWS
    if ((read_page->console && !passed) || i == console_image) {
        SECURITY_ATTRIBUTES SecAttribs = {sizeof(SECURITY_ATTRIBUTES), 0, 1};
        HANDLE cl_conout = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, &SecAttribs, OPEN_EXISTING, 0, 0);
        CONSOLE_SCREEN_BUFFER_INFO cl_bufinfo;
        GetConsoleScreenBufferInfo(cl_conout, &cl_bufinfo);
        return cl_bufinfo.srWindow.Bottom - cl_bufinfo.srWindow.Top + 1;
        return cl_bufinfo.dwMaximumWindowSize.Y;
    }
#endif

    if (passed) {
        if (i >= 0) { // validate i
            validatepage(i);
            i = page[i];
        } else {
            auto himg = get_hardware_img(i);
            if (himg) {
                return himg->h;
            }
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
    return img[i].height;
}

int32 func__pixelsize(int32 i, int32 passed) {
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
    i = img[i].compatible_mode;
    if (i == 32)
        return 4;
    if (!i)
        return 0;
    return 1;
}

int32 func__clearcolor(int32 i, int32 passed) {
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
    if (img[i].text)
        return img[i].transparent_color; // -1 = none, 0-65535 = cell value
    if (img[i].compatible_mode == 32)
        return 0;
    return img[i].transparent_color;
}

int32 func__blend(int32 i, int32 passed) {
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
    if (img[i].compatible_mode == 32) {
        if (!img[i].alpha_disabled)
            return -1;
    }
    return 0;
}

uint32 func__defaultcolor(int32 i, int32 passed) {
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
    return img[i].color;
}

uint32 func__backgroundcolor(int32 i, int32 passed) {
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
    return img[i].background_color;
}

// Working with 256 color palettes:

uint32 func__palettecolor(int32 n, int32 i, int32 passed) {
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
    if (!img[i].pal) {
        error(5);
        return 0;
    }
    if (n < 0 || n > 255) {
        error(5);
        return 0;
    } // out of range
    return img[i].pal[n] | 0xFF000000;
}

void sub__palettecolor(int32 n, uint32 c, int32 i, int32 passed) {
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
    if (!img[i].pal) {
        error(5);
        return;
    }
    if (n < 0 || n > 255) {
        error(5);
        return;
    } // out of range
    img[i].pal[n] = c;
}

void sub__copypalette(int32 i, int32 i2, int32 passed) {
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
        i = read_page_index;
    }
    if (!img[i].pal) {
        error(5);
        return;
    }
    std::swap(i, i2);
    if (passed & 2) {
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
    if (!img[i].pal) {
        error(5);
        return;
    }
    std::swap(i, i2);
    memcpy(img[i2].pal, img[i].pal, 1024);
}
