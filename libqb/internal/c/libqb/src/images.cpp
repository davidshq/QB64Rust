// The image table: making, reverting and freeing images (imgnew, imgframe, imgrevert, newimg, freeimg), their
// palettes, pset, the blend tables, the pages in use, the built-in fonts' pixels, and the removal of hardware
// commands already rendered.

#include "libqb-common.h"

#include "error_handle.h"
#include "graphics.h"
#include "memblock.h"
#include "qblist.h"
#include "rounding.h"

#include <cstdint>
#include <cstdlib>
#include <cstring>

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using int64 = int64_t;
using uint8 = uint8_t;
using uint16 = uint16_t;
using uint32 = uint32_t;

// libqb.cpp's state that this code shares.
extern int32 nimg;
extern uint32 *fimg;
extern int32 nfimg;
extern int32 lastfimg;
extern uint32 palette_64[64];
extern uint8 *cblend;
extern uint8 *ablend;
extern uint8 *ablend127;
extern uint8 *ablend128;
extern list *hardware_img_handles;
extern list *hardware_graphics_command_handles;
extern int64 display_frame_order_next;
extern int32 first_hardware_command;
extern int32 last_hardware_command_added;
extern int32 last_hardware_command_rendered;
extern int32 next_hardware_command_to_remove;

// to save 16MB of RAM, software blend tables are only allocated if a 32-bit image is created
void init_blend() {
    uint8 *cp;
    int32 i, x2, x3, i2, z;
    float f, f2, f3;
    cblend = (uint8 *)malloc(16777216);
    cp = cblend;
    for (i = 0; i < 256; i++) {            // source alpha
        for (x2 = 0; x2 < 256; x2++) {     // source
            for (x3 = 0; x3 < 256; x3++) { // dest
                f = i;
                f2 = x2;
                f3 = x3;
                f /= 255.0;                                             // 0.0-1.0
                *cp++ = qbr_float_to_long((f * f2) + ((1.0 - f) * f3)); // CINT(0.0-255.0)
            }
        }
    }
    /*
        "60%+60%=84%" formula
        imagine a 60% opaque lens, you can see 40% of what's behind
        now put another 60% opaque lens on top of it
        you can now see 40% of the previous lens of which 40% is of the original scene
        40% of 40% is 16%
        100%-16%=84%
        V1=60, V2=60
        v1=V1/100, v2=V2/100
        iv1=1-v1, iv2=1-v2
        iv3=iv1*iv2
        v3=1-iv3
        V3=v3*100
    */
    ablend = (uint8 *)malloc(65536);
    cp = ablend;
    for (i = 0; i < 256; i++) {        // first alpha value
        for (i2 = 0; i2 < 256; i2++) { // second alpha value
            f = i;
            f2 = i2;
            f /= 255.0;
            f2 /= 255.0;
            f = 1.0 - f;
            f2 = 1.0 - f2;
            f3 = f * f2;
            z = qbr_float_to_long((1.0 - f3) * 255.0);
            *cp++ = z;
        }
    }
    ablend127 = ablend + (127 << 8);
    ablend128 = ablend + (128 << 8);
}

uint32 display_page_index = 0;
uint32 write_page_index = 0;
uint32 read_page_index = 0;
// use of non-indexed forms assumes valid indexes (may not be suitable for all commands)
img_struct *write_page = NULL;
img_struct *read_page = NULL;
img_struct *display_page = NULL;
uint32 *display_surface_offset = 0;

void restorepalette(img_struct *im) {
    static uint32 *pal;
    if (im->bytes_per_pixel == 4)
        return;
    pal = im->pal;

    switch (im->compatible_mode) {

    case 1:
        /*
            SCREEN Mode 1 Syntax:  COLOR [background][,palette]
            \A6 background is the screen color (range = 0-15)
            \A6 palette is a three-color palette (range = 0-1)
            0 = green, red, and brown         1 = cyan, magenta, and bright white
            Note: option 1 is the default, palette can override these though
            OPTION 1:*DEFAULT*
            0=black(color 0)
            1=cyan(color 3)
            2=purple(color 5)
            3=light grey(color 7)
            OPTION 0:
            0=black(color 0)
            1=green(color 2)
            2=red(color 4)
            3=brown(color 6)
        */
        pal[0] = palette_256[0];
        pal[1] = palette_256[3];
        pal[2] = palette_256[5];
        pal[3] = palette_256[7];
        return;
        break;

    case 2: // black/white 2 color palette
        pal[0] = 0;
        pal[1] = 0xFFFFFF;
        return;
        break;

    case 9: // 16 colors selected from 64 possibilities
        pal[0] = palette_64[0];
        pal[1] = palette_64[1];
        pal[2] = palette_64[2];
        pal[3] = palette_64[3];
        pal[4] = palette_64[4];
        pal[5] = palette_64[5];
        pal[6] = palette_64[20];
        pal[7] = palette_64[7];
        pal[8] = palette_64[56];
        pal[9] = palette_64[57];
        pal[10] = palette_64[58];
        pal[11] = palette_64[59];
        pal[12] = palette_64[60];
        pal[13] = palette_64[61];
        pal[14] = palette_64[62];
        pal[15] = palette_64[63];
        return;
        break;

    case 10: // 4 colors selected from 9 possibilities (indexes held in array pal[4-7])
        pal[4] = 0;
        pal[5] = 4;
        pal[6] = 6;
        pal[7] = 8;
        return;
        break;

    case 11: // black/white 2 color palette
        pal[0] = 0;
        pal[1] = 0xFFFFFF;
        return;
        break;

    case 13:
        memcpy(pal, palette_256, 1024);
        return;
        break;

    case 256:
        memcpy(pal, palette_256, 1024);
        return;
        break;

    default:
        // default 16 color palette
        memcpy(pal, palette_256, 64);

    }; // switch

} // restorepalette

void pset(int32 x, int32 y, uint32 col) {
    static uint8 *cp;
    static uint32 *o32;
    static uint32 destcol;
    if (write_page->bytes_per_pixel == 1) {
        write_page->offset[y * write_page->width + x] = col & write_page->mask;
        return;
    } else {
        if (write_page->alpha_disabled) {
            write_page->offset32[y * write_page->width + x] = col;
            return;
        }
        switch (col & 0xFF000000) {
        case 0xFF000000: // 100% alpha, so regular pset (fast)
            write_page->offset32[y * write_page->width + x] = col;
            return;
            break;
        case 0x0: // 0%(0) alpha, so no pset (very fast)
            return;
            break;
        case 0x80000000: //~50% alpha (optimized)

            o32 = write_page->offset32 + (y * write_page->width + x);
            *o32 = (((*o32 & 0xFEFEFE) + (col & 0xFEFEFE)) >> 1) + (ablend128[*o32 >> 24] << 24);
            return;
            break;
        case 0x7F000000: //~50% alpha (optimized)
            o32 = write_page->offset32 + (y * write_page->width + x);
            *o32 = (((*o32 & 0xFEFEFE) + (col & 0xFEFEFE)) >> 1) + (ablend127[*o32 >> 24] << 24);
            return;
            break;
        default: // other alpha values (uses a lookup table)
            o32 = write_page->offset32 + (y * write_page->width + x);
            destcol = *o32;
            cp = cblend + (col >> 24 << 16);
            *o32 = cp[(col << 8 & 0xFF00) + (destcol & 255)] + (cp[(col & 0xFF00) + (destcol >> 8 & 255)] << 8) +
                   (cp[(col >> 8 & 0xFF00) + (destcol >> 16 & 255)] << 16) + (ablend[(col >> 24) + (destcol >> 16 & 0xFF00)] << 24);
        };
    }
}

// returns an index to free img structure
uint32 newimg() {
    static int32 i;
    if (lastfimg != -1) {
        i = fimg[lastfimg--];
        goto gotindex;
    }
    if (nextimg < nimg) {
        i = nextimg++;
        goto gotindex;
    }
    img = (img_struct *)realloc(img, (nimg + IMG_BUFFERSIZE) * sizeof(img_struct));
    if (!img)
        error(502);
    // update existing img pointers to new locations
    display_page = &img[display_page_index];
    write_page = &img[write_page_index];
    read_page = &img[read_page_index];
    memset(&img[nimg], 0, IMG_BUFFERSIZE * sizeof(img_struct));
    nimg += IMG_BUFFERSIZE;
    i = nextimg++;
gotindex:
    img[i].valid = 1;
    return i;
}

int32 freeimg(uint32 i) {
    // returns: 0=failed, 1=success
    if (i >= nimg)
        return 0;
    if (!img[i].valid)
        return 0;
    if (lastfimg >= (nfimg - 1)) { // extend
        fimg = (uint32 *)realloc(fimg, (nfimg + IMG_BUFFERSIZE) * 4);
        if (!fimg)
            error(503);
        nfimg += IMG_BUFFERSIZE;
    }
    if (img[i].lock_id) {
        free_mem_lock((mem_lock *)img[i].lock_offset); // untag
    }
    memset(&img[i], 0, sizeof(img_struct));
    lastfimg++;
    fimg[lastfimg] = i;
    return 1;
}

void imgrevert(int32 i) {
    static int32 bpp;
    static img_struct *im;

    im = &img[i];
    bpp = im->compatible_mode;

    // revert to assumed default values
    im->bytes_per_pixel = 1;
    im->font = 16;
    im->color = 15;
    im->print_mode = 3;
    im->background_color = 0;
    im->draw_ta = 0.0;
    im->draw_scale = 1.0;

    // revert to mode's set values
    switch (bpp) {
    case 0:
        im->bits_per_pixel = 16;
        im->bytes_per_pixel = 2;
        im->color = 7;
        im->text = 1;
        im->cursor_show = 0;
        im->cursor_firstvalue = 4;
        im->cursor_lastvalue = 4;
        break;
    case 1:
        im->bits_per_pixel = 2;
        im->font = 8;
        im->color = 3;
        break;
    case 2:
        im->bits_per_pixel = 1;
        im->font = 8; // it gets stretched from 8 to 16 later
        im->color = 1;
        break;
    case 7:
        im->bits_per_pixel = 4;
        im->font = 8;
        break;
    case 8:
        im->bits_per_pixel = 4;
        im->font = 8;
        break;
    case 9:
        im->bits_per_pixel = 4;
        im->font = 14;
        break;
    case 10:
        im->bits_per_pixel = 2;
        im->font = 14;
        im->color = 3;
        break;
    case 11:
        im->bits_per_pixel = 1;
        im->color = 1;
        break;
    case 12:
        im->bits_per_pixel = 4;
        break;
    case 13:
        im->bits_per_pixel = 8;
        im->font = 8;
        break;
    case 256:
        im->bits_per_pixel = 8;
        break;
    case 32:
        im->bits_per_pixel = 32;
        im->bytes_per_pixel = 4;
        im->color = 0xFFFFFFFF;
        im->background_color = 0xFF000000;
        break;
    };
    im->draw_color = im->color;

    // revert palette
    if (bpp != 32) {
        restorepalette(im);
        im->transparent_color = -1;
    }

    // revert calculatable values
    if (im->bits_per_pixel < 32)
        im->mask = (1 << im->bits_per_pixel) - 1;
    else
        im->mask = 0xFFFFFFFF;
    // text
    im->cursor_x = 1;
    im->cursor_y = 1;
    im->top_row = 1;
    if (bpp)
        im->bottom_row = (im->height / im->font);
    else
        im->bottom_row = im->height;
    im->bottom_row--;
    if (im->bottom_row <= 0)
        im->bottom_row = 1;
    if (!bpp)
        return;
    // graphics
    // clipping/scaling
    im->x = ((double)im->width) / 2.0;
    im->y = ((double)im->height) / 2.0;
    im->view_x2 = im->width - 1;
    im->view_y2 = im->height - 1;
    im->scaling_x = 1;
    im->scaling_y = 1;
    im->window_x2 = im->view_x2;
    im->window_y2 = im->view_y2;

    // clear
    if (bpp) { // graphics
        memset(im->offset, 0, im->width * im->height * im->bytes_per_pixel);
    } else { // text
        static int32 i2, i3;
        static uint16 *sp;
        i3 = im->width * im->height;
        sp = (uint16 *)im->offset;
        for (i2 = 0; i2 < i3; i2++) {
            *sp++ = 0x0720;
        }
    }

} // imgrevert

int32 imgframe(uint8 *o, int32 x, int32 y, int32 bpp) {
    static int32 i;
    static img_struct *im;
    if (x <= 0 || y <= 0)
        return 0;
    i = newimg();
    im = &img[i];
    im->offset = o;
    im->width = x;
    im->height = y;

    // assume default values
    im->bytes_per_pixel = 1;
    im->font = 16;
    im->color = 15;
    im->compatible_mode = bpp;
    im->print_mode = 3;
    im->draw_ta = 0.0;
    im->draw_scale = 1.0;

    // set values
    switch (bpp) {
    case 0:
        im->bits_per_pixel = 16;
        im->bytes_per_pixel = 2;
        im->color = 7;
        im->text = 1;
        im->cursor_show = 0;
        im->cursor_firstvalue = 4;
        im->cursor_lastvalue = 4;
        break;
    case 1:
        im->bits_per_pixel = 2;
        im->font = 8;
        im->color = 3;
        break;
    case 2:
        im->bits_per_pixel = 1;
        im->font = 8; // it gets stretched from 8 to 16 later
        im->color = 1;
        break;
    case 7:
        im->bits_per_pixel = 4;
        im->font = 8;
        break;
    case 8:
        im->bits_per_pixel = 4;
        im->font = 8;
        break;
    case 9:
        im->bits_per_pixel = 4;
        im->font = 14;
        break;
    case 10:
        im->bits_per_pixel = 2;
        im->font = 14;
        im->color = 3;
        break;
    case 11:
        im->bits_per_pixel = 1;
        im->color = 1;
        break;
    case 12:
        im->bits_per_pixel = 4;
        break;
    case 13:
        im->bits_per_pixel = 8;
        im->font = 8;
        break;
    case 256:
        im->bits_per_pixel = 8;
        break;
    case 32:
        im->bits_per_pixel = 32;
        im->bytes_per_pixel = 4;
        im->color = 0xFFFFFFFF;
        im->background_color = 0xFF000000;
        break;
    default:
        return 0;
    };
    im->draw_color = im->color;

    // attach palette
    if (bpp != 32) {
        im->pal = (uint32 *)calloc(256, 4);
        if (!im->pal) {
            freeimg(i);
            return 0;
        }
        im->flags |= IMG_FREEPAL;
        restorepalette(im);
        im->transparent_color = -1;
    }

    // set calculatable values
    if (im->bits_per_pixel < 32)
        im->mask = (1 << im->bits_per_pixel) - 1;
    else
        im->mask = 0xFFFFFFFF;
    // text
    im->cursor_x = 1;
    im->cursor_y = 1;
    im->top_row = 1;
    if (bpp)
        im->bottom_row = (im->height / im->font);
    else
        im->bottom_row = im->height;
    im->bottom_row--;
    if (im->bottom_row <= 0)
        im->bottom_row = 1;
    if (!bpp)
        return i;
    // graphics
    // clipping/scaling
    im->x = ((double)im->width) / 2.0;
    im->y = ((double)im->height) / 2.0;
    im->view_x2 = im->width - 1;
    im->view_y2 = im->height - 1;
    im->scaling_x = 1;
    im->scaling_y = 1;
    im->window_x2 = im->view_x2;
    im->window_y2 = im->view_y2;

    return i;
}

int32 imgnew(int32 x, int32 y, int32 bpp) {
    static int32 i, i2, i3;
    static img_struct *im;
    static uint16 *sp;
    static uint32 *lp;
    i = imgframe(NULL, x, y, bpp);
    if (!i)
        return 0;
    im = &img[i];
    if (bpp) { // graphics
        if (bpp == 32) {
            if (!cblend)
                init_blend();
            im->offset = (uint8 *)calloc(x * y, 4);
            if (!im->offset) {
                sub__freeimage(-i, 1);
                return 0;
            }
        } else {
            im->offset = (uint8 *)calloc(x * y * im->bytes_per_pixel, 1);
            if (!im->offset) {
                sub__freeimage(-i, 1);
                return 0;
            }
        }
    } else { // text
        im->offset = (uint8 *)malloc(x * y * im->bytes_per_pixel);
        if (!im->offset) {
            sub__freeimage(-i, 1);
            return 0;
        }
        i3 = x * y;
        sp = (uint16 *)im->offset;
        for (i2 = 0; i2 < i3; i2++) {
            *sp++ = 0x0720;
        }
    }
    im->flags |= IMG_FREEMEM;
    return i;
}

void sub__font(int32 f, int32 i, int32 passed); // forward def

void flush_old_hardware_commands() {
    static int32 old_command;
    static int32 command_to_remove;
    static hardware_graphics_command_struct *last_rendered_hgc;
    static hardware_graphics_command_struct *old_hgc;
    static hardware_graphics_command_struct *next_hgc;

    if (next_hardware_command_to_remove && last_hardware_command_rendered) {

        last_rendered_hgc = (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, last_hardware_command_rendered);

        old_command = next_hardware_command_to_remove;
        old_hgc = (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, old_command);

    remove_next_hgc:

        if (old_hgc->next_command == 0)
            goto cant_remove;
        next_hgc = (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, old_hgc->next_command);
        if (next_hgc->order >= last_rendered_hgc->order)
            goto cant_remove;

        command_to_remove = old_command;

        if (old_hgc->command == HARDWARE_GRAPHICS_COMMAND__FREEIMAGE_REQUEST) {
            static hardware_img_struct *himg;
            himg = (hardware_img_struct *)list_get(hardware_img_handles, old_hgc->src_img);
            // add command to free image
            // create new command handle & structure
            int32 hgch = list_add(hardware_graphics_command_handles);
            hardware_graphics_command_struct *hgc = (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, hgch);
            hgc->remove = 0;
            // set command values
            hgc->command = HARDWARE_GRAPHICS_COMMAND__FREEIMAGE;
            hgc->src_img = old_hgc->src_img;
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
        }

        old_command = old_hgc->next_command;
        next_hardware_command_to_remove = old_command;
        old_hgc = (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, old_command);
        list_remove(hardware_graphics_command_handles, command_to_remove);

        goto remove_next_hgc;

    cant_remove:;

    } // next_hardware_command_to_remove&&last_hardware_command_rendered
} // flush_old_hardware_commands

uint8 charset8x8[256][8][8];
uint8 charset8x16[256][16][8];
