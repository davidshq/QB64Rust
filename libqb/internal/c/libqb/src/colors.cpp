// _RGB, _RGBA, _ALPHA, _RED, _GREEN and _BLUE, and matchcol, the nearest palette color they search for. Generated
// code calls them (their declarations are in qbx.cpp).

#include "libqb-common.h"

#include "error_handle.h"
#include "graphics.h"

#include <cstdint>
#include <cstdlib>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using uint32 = uint32_t;

// The highest color index of an image's palette. A text image's mask is 65535, since a cell holds a
// character and an attribute, but its palette has 256 entries, so _RED, _GREEN and _BLUE stop at 255
// there (QB64pe read past the palette).
static uint32 last_palette_color(const img_struct *im) { return im->text ? 255 : im->mask; }

uint32 matchcol(int32 r, int32 g, int32 b) {
    static int32 v, v2, n, n2, best, c;
    static int32 *p;
    p = (int32 *)write_page->pal;
    if (write_page->text)
        n2 = 16;
    else
        n2 = write_page->mask + 1;
    v = 1000;
    best = 0;
    for (n = 0; n < n2; n++) {
        c = *p++;
        v2 = abs(b - (c & 0xFF)) + abs(g - (c >> 8 & 0xFF)) + abs(r - (c >> 16 & 0xFF));
        if (v2 < v) {
            if (!v2)
                return n; // perfect match
            v = v2;
            best = n;
        }
    } // n
    return best;
}

uint32 matchcol(int32 r, int32 g, int32 b, int32 i) {
    static int32 v, v2, n, n2, best, c;
    static int32 *p;
    p = (int32 *)img[i].pal;
    if (img[i].text)
        n2 = 16;
    else
        n2 = img[i].mask + 1;
    v = 1000;
    best = 0;
    for (n = 0; n < n2; n++) {
        c = *p++;
        v2 = abs(b - (c & 0xFF)) + abs(g - (c >> 8 & 0xFF)) + abs(r - (c >> 16 & 0xFF));
        if (v2 < v) {
            if (!v2)
                return n; // perfect match
            v = v2;
            best = n;
        }
    } // n
    return best;
}

uint32 func__rgb(int32 r, int32 g, int32 b, int32 i, int32 passed) {
    if (is_error_pending())
        return 0;
    if (r < 0)
        r = 0;
    if (r > 255)
        r = 255;
    if (g < 0)
        g = 0;
    if (g > 255)
        g = 255;
    if (b < 0)
        b = 0;
    if (b > 255)
        b = 255;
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
        if (img[i].bytes_per_pixel == 4) {
            return (r << 16) + (g << 8) + b | 0xFF000000;
        } else { //==4
            return matchcol(r, g, b, i);
        } //==4
    } else {
        if (write_page->bytes_per_pixel == 4) {
            return (r << 16) + (g << 8) + b | 0xFF000000;
        } else { //==4
            return matchcol(r, g, b);
        } //==4
    } // passed
} // rgb

uint32 func__rgba(int32 r, int32 g, int32 b, int32 a, int32 i, int32 passed) {
    if (is_error_pending())
        return 0;
    if (r < 0)
        r = 0;
    if (r > 255)
        r = 255;
    if (g < 0)
        g = 0;
    if (g > 255)
        g = 255;
    if (b < 0)
        b = 0;
    if (b > 255)
        b = 255;
    if (a < 0)
        a = 0;
    if (a > 255)
        a = 255;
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
        if (img[i].bytes_per_pixel == 4) {
            return (a << 24) + (r << 16) + (g << 8) + b;
        } else { //==4
            // error(5); return 0;
            if ((!a) && (img[i].transparent_color != -1))
                return img[i].transparent_color;
            return matchcol(r, g, b, i);
        } //==4
    } else {
        if (write_page->bytes_per_pixel == 4) {
            return (a << 24) + (r << 16) + (g << 8) + b;
        } else { //==4
            // error(5); return 0;
            if ((!a) && (write_page->transparent_color != -1))
                return write_page->transparent_color;
            return matchcol(r, g, b);
        } //==4
    } // passed
} // rgba

int32 func__alpha(uint32 col, int32 i, int32 passed) {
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
        if (img[i].bytes_per_pixel == 4) {
            return col >> 24;
        } else { //==4
            // error(5); return 0;
            if ((col < 0) || (col > (img[i].mask))) {
                error(5);
                return 0;
            }
            if (img[i].transparent_color == col)
                return 0;
            return 255;
        } //==4
    } else {
        if (write_page->bytes_per_pixel == 4) {
            return col >> 24;
        } else { //==4
            // error(5); return 0;
            if ((col < 0) || (col > (write_page->mask))) {
                error(5);
                return 0;
            }
            if (write_page->transparent_color == col)
                return 0;
            return 255;
        } //==4
    } // passed
}

int32 func__red(uint32 col, int32 i, int32 passed) {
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
        if (img[i].bytes_per_pixel == 4) {
            return col >> 16 & 0xFF;
        } else { //==4
            if ((col < 0) || (col > last_palette_color(&img[i]))) {
                error(5);
                return 0;
            }
            return img[i].pal[col] >> 16 & 0xFF;
        } //==4
    } else {
        if (write_page->bytes_per_pixel == 4) {
            return col >> 16 & 0xFF;
        } else { //==4
            if ((col < 0) || (col > last_palette_color(write_page))) {
                error(5);
                return 0;
            }
            return write_page->pal[col] >> 16 & 0xFF;
        } //==4
    } // passed
}

int32 func__green(uint32 col, int32 i, int32 passed) {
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
        if (img[i].bytes_per_pixel == 4) {
            return col >> 8 & 0xFF;
        } else { //==4
            if ((col < 0) || (col > last_palette_color(&img[i]))) {
                error(5);
                return 0;
            }
            return img[i].pal[col] >> 8 & 0xFF;
        } //==4
    } else {
        if (write_page->bytes_per_pixel == 4) {
            return col >> 8 & 0xFF;
        } else { //==4
            if ((col < 0) || (col > last_palette_color(write_page))) {
                error(5);
                return 0;
            }
            return write_page->pal[col] >> 8 & 0xFF;
        } //==4
    } // passed
}

int32 func__blue(uint32 col, int32 i, int32 passed) {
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
        if (img[i].bytes_per_pixel == 4) {
            return col & 0xFF;
        } else { //==4
            if ((col < 0) || (col > last_palette_color(&img[i]))) {
                error(5);
                return 0;
            }
            return img[i].pal[col] & 0xFF;
        } //==4
    } else {
        if (write_page->bytes_per_pixel == 4) {
            return col & 0xFF;
        } else { //==4
            if ((col < 0) || (col > last_palette_color(write_page))) {
                error(5);
                return 0;
            }
            return write_page->pal[col] & 0xFF;
        } //==4
    } // passed
}
