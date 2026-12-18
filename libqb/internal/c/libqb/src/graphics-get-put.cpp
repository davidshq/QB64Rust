// Graphics GET and PUT: sub_graphics_get copies part of an image into an array, and sub_graphics_put draws it back.
// Generated code calls them (their declarations are in qbx.cpp).

#include "libqb-common.h"

#include "error_handle.h"
#include "graphics.h"
#include "rounding.h"

#include <cstdint>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using uint8 = uint8_t;
using uint16 = uint16_t;
using uint32 = uint32_t;
using uint64 = uint64_t;

// libqb.cpp's view of an array element (common.h), which generated code passes as `element`.
struct byte_element_struct {
    uint64 offset;
    int32 length;
};

void sub_graphics_get(float x1f, float y1f, float x2f, float y2f, void *element, uint32 mask, int32 passed) {
    //"[{STEP}](?,?)-[{STEP}](?,?),?[,?]"
    //   &1            &2            &4
    if (is_error_pending())
        return;

    int32 x1, y1, x2, y2, z, w, h, bits, x, y, bytes, sx, sy, x3, y3, z2;
    uint32 col, off, col1, col3, col4, byte;
    // The 2-bit GET writes col2 at the end of a row whose width is no multiple of 4, but only the 1-bit and 4-bit
    // GETs set it: it keeps the value an earlier call left, as in QB64pe (DECISIONS.md 2026-12-17).
    static uint32 col2;

    if (read_page->text) {
        error(5);
        return;
    }

    // change coordinates according to step
    if (passed & 1) {
        x1f = read_page->x + x1f;
        y1f = read_page->y + y1f;
    }
    read_page->x = x1f;
    read_page->y = y1f;
    if (passed & 2) {
        x2f = read_page->x + x2f;
        y2f = read_page->y + y2f;
    }
    read_page->x = x2f;
    read_page->y = y2f;

    // resolve coordinates
    if (read_page->clipping_or_scaling) {
        if (read_page->clipping_or_scaling == 2) {
            x1 = qbr_float_to_long(x1f * read_page->scaling_x + read_page->scaling_offset_x) + read_page->view_offset_x;
            y1 = qbr_float_to_long(y1f * read_page->scaling_y + read_page->scaling_offset_y) + read_page->view_offset_y;
            x2 = qbr_float_to_long(x2f * read_page->scaling_x + read_page->scaling_offset_x) + read_page->view_offset_x;
            y2 = qbr_float_to_long(y2f * read_page->scaling_y + read_page->scaling_offset_y) + read_page->view_offset_y;
        } else {
            x1 = qbr_float_to_long(x1f) + read_page->view_offset_x;
            y1 = qbr_float_to_long(y1f) + read_page->view_offset_y;
            x2 = qbr_float_to_long(x2f) + read_page->view_offset_x;
            y2 = qbr_float_to_long(y2f) + read_page->view_offset_y;
        }
    } else {
        x1 = qbr_float_to_long(x1f);
        y1 = qbr_float_to_long(y1f);
        x2 = qbr_float_to_long(x2f);
        y2 = qbr_float_to_long(y2f);
    }

    // swap coordinates if reversed
    if (x2 < x1) {
        z = x1;
        x1 = x2;
        x2 = z;
    }
    if (y2 < y1) {
        z = y1;
        y1 = y2;
        y2 = z;
    }

    sx = read_page->width;
    sy = read_page->height;

    // boundary checking (if no mask colour was passed)
    if (!(passed & 4)) {
        if ((x1 < 0) || (y1 < 0) || (x2 >= sx) || (y2 >= sy)) {
            error(5);
            return;
        }
    }

    byte_element_struct *ele;
    ele = (byte_element_struct *)element;
    uint16 *dimensions;
    dimensions = (uint16 *)(ele->offset);
    uint8 *cp, *cp1, *cp2, *cp3, *cp4;
    cp = (uint8 *)(ele->offset + 4);
    uint32 *lp;
    lp = (uint32 *)(ele->offset + 4);

    w = x2 - x1 + 1;
    h = y2 - y1 + 1;
    bits = read_page->bits_per_pixel;

    if (bits == 1) {
        mask &= 1;
        z = (w + 7) >> 3;
        bytes = z * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w;
        dimensions[1] = h;
        for (y = y1; y <= y2; y++) {
            z2 = 128;
            col2 = 0;
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                if (col)
                    col2 |= z2;
                z2 >>= 1;
                if (!z2) {
                    z2 = 128;
                    *cp++ = col2;
                    col2 = 0;
                }
                off++;
            }
            if (z2 != 128)
                *cp++ = col2;
        }
        return;
    } // 1

    if (bits == 2) {
        mask &= 3;
        z = (w + 7) >> 3;
        bytes = z * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w * 2;
        dimensions[1] = h;
        for (y = y1; y <= y2; y++) {
            byte = 0;
            x3 = 0;
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                byte <<= 2;
                byte |= col;
                if ((x3 & 3) == 3) {
                    *cp++ = byte;
                    byte = 0;
                }
                x3++;
                off++;
            }
            if (x3 & 3)
                *cp++ = col2;
        }
        return;
    } // 2

    if (bits == 4) {
        mask &= 15;
        z = (w + 7) >> 3;
        bytes = z * 4 * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w;
        dimensions[1] = h;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            z2 = 128;
            off = y * sx + x1;
            cp1 = cp + y3 * z * 4;
            cp2 = cp + y3 * z * 4 + z;
            cp3 = cp + y3 * z * 4 + z * 2;
            cp4 = cp + y3 * z * 4 + z * 3;
            col1 = 0;
            col2 = 0;
            col3 = 0;
            col4 = 0;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                if (col & 1)
                    col1 |= z2;
                if (col & 2)
                    col2 |= z2;
                if (col & 4)
                    col3 |= z2;
                if (col & 8)
                    col4 |= z2;
                z2 >>= 1;
                if (!z2) {
                    z2 = 128;
                    *cp1++ = col1;
                    *cp2++ = col2;
                    *cp3++ = col3;
                    *cp4++ = col4;
                    col1 = 0;
                    col2 = 0;
                    col3 = 0;
                    col4 = 0;
                }
                off++;
            }
            if (z2 != 128) {
                *cp1 = col1;
                *cp2 = col2;
                *cp3 = col3;
                *cp4 = col4;
            }
            y3++;
        }
        return;
    } // 4

    if (bits == 8) {
        mask &= 255;
        bytes = w * h + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w * 8;
        dimensions[1] = h;
        for (y = y1; y <= y2; y++) {
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset[off];
                else
                    col = mask;
                *cp++ = col;
                off++;
            }
        }
        return;
    } // 8

    if (bits == 32) {
        bytes = w * h * 4 + 4;
        if (bytes > ele->length) {
            error(5);
            return;
        }
        dimensions[0] = w;
        dimensions[1] = h; // note: width is left unmultiplied
        for (y = y1; y <= y2; y++) {
            off = y * sx + x1;
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy))
                    col = read_page->offset32[off];
                else
                    col = mask;
                *lp++ = col;
                off++;
            }
        }
        return;
    } // 32

} // sub_graphics_get

void sub_graphics_put(float x1f, float y1f, void *element, int32 option, uint32 mask, int32 passed) {
    //"[{STEP}](?,?),?[,[{_CLIP}][{PSET|PRESET|AND|OR|XOR}][,?]]"
    // step->passed&1
    // clip->passed&2
    // mask->passed&4

    if (is_error_pending())
        return;

    int32 step, clip;
    step = 0;
    clip = 0;
    if (passed & 1) {
        step = 1;
        passed -= 1;
    }
    if (passed & 2) {
        clip = 1;
        passed -= 2;
    }

    int32 x1, y1, x2, y2, z, w, h, bits, x, y, bytes, sx, sy, x3, y3;
    uint32 col, col1 = 0, col2 = 0, col3 = 0, col4 = 0, pixelmask; // each row's first pixel sets col1 to col4

    if (write_page->text) {
        error(5);
        return;
    }

    // change coordinates according to step
    if (step) {
        x1f += write_page->x;
        y1f += write_page->y;
        write_page->x = x1f;
        write_page->y = y1f;
    }

    // resolve coordinates
    if (write_page->clipping_or_scaling) {
        if (write_page->clipping_or_scaling == 2) {
            x1 = qbr_float_to_long(x1f * write_page->scaling_x + write_page->scaling_offset_x) + write_page->view_offset_x;
            y1 = qbr_float_to_long(y1f * write_page->scaling_y + write_page->scaling_offset_y) + write_page->view_offset_y;
        } else {
            x1 = qbr_float_to_long(x1f) + write_page->view_offset_x;
            y1 = qbr_float_to_long(y1f) + write_page->view_offset_y;
        }
    } else {
        x1 = qbr_float_to_long(x1f);
        y1 = qbr_float_to_long(y1f);
    }

    sx = write_page->width;
    sy = write_page->height;
    bits = write_page->bits_per_pixel;

    byte_element_struct *ele;
    ele = (byte_element_struct *)element;
    uint16 *dimensions;
    dimensions = (uint16 *)(ele->offset);
    uint8 *cp, *cp1, *cp2, *cp3, *cp4;
    cp = (uint8 *)(ele->offset + 4);
    uint32 *lp;
    lp = (uint32 *)(ele->offset + 4);

    uint8 *offp;
    uint32 *off32p;

    if (4 > ele->length) {
        error(5);
        return;
    }

    // get dimensions
    w = dimensions[0];
    h = dimensions[1];
    z = w; //(used below)
    if (bits == 2) {
        if (w & 1) {
            error(5);
            return;
        } else
            w >>= 1;
    }
    if (bits == 8) {
        if (w & 7) {
            error(5);
            return;
        } else
            w >>= 3;
    }
    x2 = x1 + w - 1;
    y2 = y1 + h - 1;

    // boundary checking (if CLIP option was not used)
    if (!clip) {
        if ((x1 < 0) || (y1 < 0) || (x2 >= sx) || (y2 >= sy)) {
            error(5);
            return;
        }
    }

    // array size check (avoid reading unallocated memory)
    if (bits == 32)
        z *= 32;
    z = (z + 7) >> 3; // bits per row->bytes per row
    bytes = h * z;
    if (bits == 4)
        bytes *= 4;
    if ((bytes + 4) > ele->length) {
        error(5);
        return;
    }

    pixelmask = write_page->mask;

    if (bits == 1) {
        mask &= 1;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            x3 = 0;
            for (x = x1; x <= x2; x++) {
                if (!(x3--)) {
                    x3 = 7;
                    col2 = *cp++;
                }
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = (col2 >> x3) & 1;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
            }
            y3++;
        }
        return;
    } // 1

    if (bits == 2) {
        mask &= 3;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            x3 = 0;
            for (x = x1; x <= x2; x++) {
                if (!(x3--)) {
                    x3 = 3;
                    col2 = *cp++;
                }
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = (col2 >> (x3 << 1)) & 3;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
            }
            y3++;
        }
        return;
    } // 2

    if (bits == 4) {
        mask &= 15;
        y3 = 0;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            cp1 = cp + y3 * z * 4;
            cp2 = cp + y3 * z * 4 + z;
            cp3 = cp + y3 * z * 4 + z * 2;

            cp4 = cp + y3 * z * 4 + z * 3;
            x3 = 0;
            for (x = x1; x <= x2; x++) {
                if (!(x3--)) {
                    x3 = 7;
                    col1 = *cp1++;
                    col2 = (*cp2++) << 1;
                    col3 = (*cp3++) << 2;
                    col4 = (*cp4++) << 3;
                }
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = ((col1 >> x3) & 1) | ((col2 >> x3) & 2) | ((col3 >> x3) & 4) | ((col4 >> x3) & 8);
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
            }
            y3++;
        }
        return;
    } // 4

    if (bits == 8) {
        mask &= 255;
        for (y = y1; y <= y2; y++) {
            offp = (uint8 *)write_page->offset + (y * sx + x1);
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = *cp;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *offp ^= col;
                            break;
                        case 1:
                            *offp = col;
                            break;
                        case 2:
                            *offp = (~col) & pixelmask;
                            break;
                        case 3:
                            *offp &= col;
                            break;
                        case 4:
                            *offp |= col;
                            break;
                        case 5:
                            *offp ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                offp++;
                cp++;
            }
        }
        return;
    } // 8

    if (bits == 32) {
        for (y = y1; y <= y2; y++) {
            off32p = (uint32 *)write_page->offset32 + (y * sx + x1);
            for (x = x1; x <= x2; x++) {
                if ((x >= 0) && (y >= 0) && (x < sx) && (y < sy)) {
                    col = *lp;
                    if ((!passed) || (col != mask)) {
                        switch (option) {
                        case 0:
                            *off32p ^= col;
                            break;
                        case 1:
                            *off32p = col;
                            break;
                        case 2:
                            *off32p = (~col) & pixelmask;
                            break;
                        case 3:
                            *off32p &= col;
                            break;
                        case 4:
                            *off32p |= col;
                            break;
                        case 5:
                            *off32p ^= col;
                            break;
                        }
                    } // mask
                } // bounds
                off32p++;
                lp++;
            }
        }
        return;
    } // 32

}
