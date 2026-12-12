// display(), which builds the frame of the display page that the window shows. libqb.cpp's main loop calls it, and
// so does _DISPLAY.

#include "libqb-common.h"

#include "datetime.h"
#include "display-frame.h"
#include "font.h"
#include "graphics.h"
#include "gui.h"

#include <atomic>
#include <cstdint>
#include <cstdlib>
#include <cstring>

#ifdef QB64_WINDOWS
#    include <windows.h> // Sleep
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using int64 = int64_t;
using uint8 = uint8_t;
using uint32 = uint32_t;

// libqb.cpp's state that this code shares.
extern display_frame_struct display_frame[3];
extern int64 display_frame_order_next;
extern int64 last_hardware_display_frame_order;
extern int32 H3C0_blink_enable;
extern std::atomic<int32> autodisplay;
extern std::atomic<int32> display_called;
extern std::atomic<int32> lock_display;
extern std::atomic<int32> screen_last_valid;
extern uint8 *screen_last;
extern uint32 screen_last_size;
extern uint16_t codepage437_to_unicode16[];
extern int32 conversion_required;
extern uint32 *display_surface_offset;
extern int32 displayorder_screen;
extern int32 force_display_update;
extern uint32 frame;
extern uint8 *pixeldata;
extern int32 pixeldatasize;
extern uint32 paldata[256];
extern uint32 pal_mode10[2][9];
extern int32 screen_hide;
extern int32 x_monitor, y_monitor;
void swap_paldata_BGRA_with_RGBA();

// display updates the visual page onto the visible window/monitor
void display() {

    // general variables
    static int32 i, i2, i3, i4;
    static uint8 c, c2, c3, c4;
    static int32 x, x2, x3, x4;
    static int32 y, y2, y3, y4;
    static int32 z, z2, z3, z4;
    static float f, f2, f3, f4;
    static uint8 *cp, *cp2, *cp3, *cp4;
    uint32 *pixel;

    static uint8 BGRA_to_RGBA; // set to 1 to invert the output to RGBA
    BGRA_to_RGBA = 0;          // default is 0 but 1 is fun

    if (lock_display == 1) {
        lock_display = 2;
        Sleep(0);
    }

    if (screen_hide) {
        display_called = 1;
        return;
    }

    if (lock_display == 0) {

        // Identify which display_frame to build
        static int32 frame_i;
        frame_i = -1;
        // use LOWEST order ready frame
        static int64 lowest_order;
        lowest_order = display_frame_order_next;
        for (i = 0; i <= 2; i++) {
            if (display_frame[i].order < lowest_order && display_frame[i].state == DISPLAY_FRAME_STATE__READY) {
                lowest_order = display_frame[i].order;
                frame_i = i;
            }
        }
        // or preferably an unused frame if possible (note: this check happens 2nd for threading reasons)
        for (i = 0; i <= 2; i++) {
            if (display_frame[i].state == DISPLAY_FRAME_STATE__EMPTY) {
                frame_i = i;
            }
        }
        if (frame_i == -1) {
            gui_alert("Software frame buffer: Failed to find available frame");
            return;
        }
        display_frame[frame_i].state = DISPLAY_FRAME_STATE__BUILDING;
        display_frame[frame_i].order = display_frame_order_next++;

        // validate display_page
        if (!display_page)
            goto display_page_invalid;

        // check what is possible in full screen
        x = display_page->width;
        y = display_page->height;

        if (display_page->compatible_mode == 0) {
            x = display_page->width * fontwidth[display_page->font];
            y = display_page->height * fontheight[display_page->font];
        }

        // check for y-stretch flag?
        if (x <= 512 && y <= 384) {
            x *= 2;
            y *= 2;
        }

        static int32 mode_square, mode_stretch;

        // find best fullscreen mode(s) (eg. square/"1:1", stretched)
        mode_square = -1;
        mode_stretch = -1;

        x = display_page->width;
        y = display_page->height;
        if (display_page->compatible_mode == 0) {
            x = display_page->width * fontwidth[display_page->font];
            y = display_page->height * fontheight[display_page->font];
        }
        x_monitor = x;
        y_monitor = y;

        z = 0; //?

        conversion_required = 0;
        pixel = display_surface_offset; //<-will be made obsolete

        if (!display_page->compatible_mode) { // text

            static int32 show_flashing_last = 0;
            static int32 show_cursor_last = 0;
            static int32 check_last;
            static uint8 *cp, *cp2, *cp_last;
            static uint32 *lp;
            static int32 cx, cy;
            static int32 cx_last = -1, cy_last = -1;
            static int32 show_cursor;
            static int32 show_flashing;
            static uint8 chr, col, chr_last, col_last;
            static int32 qbg_y_offset;

            static int32 f, f_pitch, f_width, f_height; // font info
            f = display_page->font;
            f_width = fontwidth[f];
            f_height = fontheight[f];

            static int32 content_changed;

            check_last = screen_last_valid; // If set, modify the previous pixelbuffer's contents
            content_changed = 0;

            // Realloc pixel-buffer if necessary
            i = display_page->width * display_page->height * 2;
            if (screen_last_size != i) {
                free(screen_last);
                screen_last = (uint8 *)malloc(i);
                screen_last_size = i;
                check_last = 0;
            }

            if (displayorder_screen == 0 && check_last == 1) {
                // a valid frame of the correct dimensions exists and we are not required to display software content
                goto no_new_frame;
            }

            // Check/Prepare palette-buffer
            if (!check_last) {
                // set pal_last (no prev pal was available to compare to)
                memcpy(&paldata, display_page->pal, 256 * 4);
            } else {
                // if palette has changed, update paldata and draw all characters
                if (memcmp(&paldata[0], display_page->pal, 256 * 4)) {
                    // Different palette
                    memcpy(&paldata[0], display_page->pal, 256 * 4);
                    check_last = 0;
                }
            }

            // Check/Prepare content
            if (check_last) {
                if (memcmp(screen_last, display_page->offset, screen_last_size)) {
                    // Different content
                    content_changed = 1;
                }
            }

            // Note: frame is a global variable incremented ~32 times per second [2013]
            if (frame & 8)
                show_cursor = 1;
            else
                show_cursor = 0; //[2013]halved cursor blink rate from 8 changes p/sec -> 4 changes p/sec
            if (frame & 8)
                show_flashing = 1;
            else
                show_flashing = 0;

            // calculate cursor position (base 0)
            cx = display_page->cursor_x - 1;
            cy = display_page->cursor_y - 1;
            if (display_page->holding_cursor == 2) { // special case
                if (cy < (display_page->height - 1)) {
                    cy++;
                    cx = 0;
                }
            }

            if (check_last) {
                if (show_flashing != show_flashing_last)
                    content_changed = 1;
                if (show_cursor != show_cursor_last)
                    content_changed = 1;
                if ((cx != cx_last) || (cy != cy_last))
                    content_changed = 1;
            }

            if (!check_last)
                content_changed = 1;

            if (!content_changed) {
                // No content has changed, so skip the generation & display of this frame
                goto no_new_frame;
            }

            static int64 last_frame_i = 0;

            // ################################ Setup new frame ################################
            {
                static int32 new_size_bytes;
                new_size_bytes = x_monitor * y_monitor * 4;
                if (new_size_bytes > display_frame[frame_i].bytes) {
                    free(display_frame[frame_i].bgra);
                    display_frame[frame_i].bgra = (uint32 *)malloc(new_size_bytes);
                    display_frame[frame_i].bytes = new_size_bytes;
                }
                display_frame[frame_i].w = x_monitor;
                display_frame[frame_i].h = y_monitor;
            }

            display_surface_offset = display_frame[frame_i].bgra;

            // If a compare & update changes method will be used copy the previous content to the new buffer

            if (check_last) {
                // find the most recently published page to compare with
                //(the most recent READY or DISPLAYING page)
                static int64 highest_order;
                highest_order = 0;
                i2 = -1;
                for (i3 = 0; i3 <= 2; i3++) {
                    if ((display_frame[i3].state == DISPLAY_FRAME_STATE__DISPLAYING || display_frame[i3].state == DISPLAY_FRAME_STATE__READY) &&
                        display_frame[i3].order > highest_order) {
                        highest_order = display_frame[i3].order;
                        i2 = i3;
                    }
                }
                if (i2 != -1) {
                    memcpy(display_frame[frame_i].bgra, display_frame[i2].bgra, display_frame[frame_i].w * display_frame[frame_i].h * 4);
                } else {
                    gui_alert("Text Screen Update: Failed to locate previous frame's data for comparison");
                    check_last = 0; // never occurs, safe-guard only
                }
            }

            qbg_y_offset = 0;          // the screen base offset
            cp = display_page->offset; // read from
            cp_last = screen_last;     // written to for future comparisons

            if (BGRA_to_RGBA)
                swap_paldata_BGRA_with_RGBA();

            // outer loop
            y2 = 0;
            for (y = 0; y < display_page->height; y++) {
                x2 = 0;
                for (x = 0; x < display_page->width; x++) {

                    chr = *cp;
                    cp++;
                    col = *cp;
                    cp++;

                    // can be skipped?
                    chr_last = *cp_last;
                    cp_last++;
                    col_last = *cp_last;
                    cp_last++;

                    if (check_last) {
                        if (chr == chr_last) {     // same character
                            if (col == col_last) { // same colours
                                if (col & 128)
                                    if (show_flashing != show_flashing_last)
                                        goto cantskip; // same flash
                                if (x == cx)
                                    if (y == cy)
                                        if (show_cursor != show_cursor_last)
                                            goto cantskip; // same cursor
                                if (x == cx_last) {
                                    if (y == cy_last) {
                                        if ((cx != cx_last) || (cy != cy_last))
                                            goto cantskip; // fixup old cursor's location
                                    }
                                }
                                goto skip;
                            }
                        }
                    }
                cantskip:
                    cp_last -= 2;
                    *cp_last = chr;
                    cp_last++;
                    *cp_last = col;
                    cp_last++;

                    // set cp2 to the character's data
                    z2 = 0; // double-width if set

                    if (f >= 32) { // custom font

                        static uint32 chr_utf32;
                        chr_utf32 = codepage437_to_unicode16[chr];

                        static uint8 *rt_data_last = NULL;
                        static int32 render_option;
                        static int32 ok;
                        static uint8 *rt_data;
                        static int32 rt_w, rt_h;
                        render_option = 1;
                        if (rt_data_last)
                            free(rt_data_last);
                        ok = FontRenderTextUTF32(font[f], (char32_t *)&chr_utf32, 1, render_option, &rt_data, &rt_w, &rt_h);
                        rt_data_last = rt_data;
                        cp2 = rt_data;
                        f_pitch = 0;

                    } else { // default font
                        f_pitch = 0;
                        if (f == 8)
                            cp2 = &charset8x8[chr][0][0];
                        if (f == 14)
                            cp2 = &charset8x16[chr][1][0];
                        if (f == 16)
                            cp2 = &charset8x16[chr][0][0];
                        if (f == (8 + 1)) {
                            cp2 = &charset8x8[chr][0][0];
                            z2 = 1;
                        }
                        if (f == (14 + 1)) {
                            cp2 = &charset8x16[chr][1][0];
                            z2 = 1;
                        }
                        if (f == (16 + 1)) {
                            cp2 = &charset8x16[chr][0][0];
                            z2 = 1;
                        }
                    }
                    c = col & 0xF; // foreground col
                    if (H3C0_blink_enable) {
                        c2 = (col >> 4) & 7; // background col
                        c3 = col >> 7;       // flashing?
                    } else {
                        c2 = (col >> 4); // background col
                    }
                    if (c3 && show_flashing && H3C0_blink_enable)
                        c = c2;
                    i2 = paldata[c];
                    i3 = paldata[c2];
                    lp = display_surface_offset + qbg_y_offset + y2 * x_monitor + x2;
                    z = x_monitor - fontwidth[display_page->font];

                    // inner loop
                    for (y3 = 0; y3 < f_height; y3++) {
                        for (x3 = 0; x3 < f_width; x3++) {
                            if (*cp2)
                                *lp = i2;
                            else
                                *lp = i3;
                            if (z2) {
                                if (x3 & z2)
                                    cp2++;
                            } else {
                                cp2++;
                            }
                            lp++;
                        }
                        lp += z;
                        cp2 += f_pitch;
                    } // y3,x3

                    // draw cursor
                    if (display_page->cursor_show && show_cursor && (cx == x) && (cy == y)) {
                        static int32 v1, v2;
                        static uint8 from_bottom; // bottom is the 2nd bottom scanline in width ?x25
                        static uint8 half_cursor; // if set, overrides all following values
                        static uint8 size;        // if 0, no cursor is drawn, if 255, from begin to bottom
                        static uint8 begin;       // only relevant if from_bottom was not specified
                        v1 = display_page->cursor_firstvalue;
                        v2 = display_page->cursor_lastvalue;
                        from_bottom = 0;
                        half_cursor = 0;
                        size = 0;
                        begin = 0;
                        // RULE: IF V2=0, NOTHING (UNLESS V1=0)
                        if (v2 == 0) {
                            if (v1 == 0) {
                                size = 1;
                                goto cursor_created;
                            }
                            goto nocursor; // no cursor!
                        }
                        // RULE: IF V2<V1, FROM V2 TO BOTTOM
                        if (v2 < v1) {
                            begin = v2;
                            size = 255;
                            goto cursor_created;
                        }
                        // RULE: IF V1=V2, SINGLE SCANLINE AT V1 (OR BOTTOM IF V1>=4)
                        if (v1 == v2) {
                            if (v1 <= 3) {
                                begin = v1;
                                size = 1;
                                goto cursor_created;
                            }
                            from_bottom = 1;
                            size = 1;
                            goto cursor_created;
                        }
                        // NOTE: V2 MUST BE LARGER THAN V1!
                        // RULE: IF V1>=3, CALC. DIFFERENCE BETWEEN V1 & V2
                        //                IF DIFF=1, 2 SCANLINES AT BOTTOM
                        //                IF DIFF=2, 3 SCANLINES AT BOTTOM
                        //                OTHERWISE HALF CURSOR
                        if (v1 >= 3) {
                            if ((v2 - v1) == 1) {
                                from_bottom = 1;
                                size = 2;
                                goto cursor_created;
                            }
                            if ((v2 - v1) == 2) {
                                from_bottom = 1;
                                size = 3;
                                goto cursor_created;
                            }
                            half_cursor = 1;
                            goto cursor_created;
                        }
                        // RULE: IF V1<=1, IF V2<=3 FROM V1 TO V3 ELSE FROM V1 TO BOTTOM
                        if (v1 <= 1) {
                            if (v2 <= 3) {
                                begin = v1;
                                size = v2 - v1 + 1;
                                goto cursor_created;
                            }
                            begin = v1;
                            size = 255;
                            goto cursor_created;
                        }
                        // RULE: IF V1=2, IF V2=3, 2 TO 3
                        //               IF V2=4, 3 SCANLINES AT BOTTOM
                        //               IF V2>=5, FROM 2 TO BOTTOM
                        //(assume V1=2)
                        if (v2 == 3) {
                            begin = 2;
                            size = 2;
                            goto cursor_created;
                        }
                        if (v2 == 4) {
                            from_bottom = 1;
                            size = 3;
                            goto cursor_created;
                        }
                        begin = 2;
                        size = 255;
                    cursor_created:
                        static int32 cw, ch;
                        cw = fontwidth[display_page->font];
                        ch = fontheight[display_page->font];
                        if (half_cursor) {
                            // half cursor
                            y3 = ch - 1;
                            size = ch / 2;
                            c = col & 0xF; // foreground col
                            i2 = paldata[c];
                        draw_half_curs:
                            lp = display_surface_offset + qbg_y_offset + (y2 + y3) * x_monitor + x2;
                            for (x3 = 0; x3 < cw; x3++) {
                                *lp = i2;
                                lp++;
                            }
                            y3--;
                            size--;
                            if (size)
                                goto draw_half_curs;
                        } else {
                            if (from_bottom) {
                                // cursor from bottom
                                y3 = ch - 1;
                                if (y3 == 15)
                                    y3 = 14;   // leave bottom line blank in 8x16 char set
                                c = col & 0xF; // foreground col
                                i2 = paldata[c];
                            draw_curs_from_bottom:
                                lp = display_surface_offset + qbg_y_offset + (y2 + y3) * x_monitor + x2;
                                for (x3 = 0; x3 < cw; x3++) {
                                    *lp = i2;
                                    lp++;
                                }
                                y3--;
                                size--;
                                if (size)
                                    goto draw_curs_from_bottom;
                            } else {
                                // cursor from begin using size
                                if (begin < ch) {
                                    y3 = begin;
                                    c = col & 0xF; // foreground col
                                    i2 = paldata[c];
                                    if (size == 255)
                                        size = ch - begin;
                                draw_curs_from_begin:
                                    lp = display_surface_offset + qbg_y_offset + (y2 + y3) * x_monitor + x2;
                                    for (x3 = 0; x3 < cw; x3++) {
                                        *lp = i2;
                                        lp++;
                                    }
                                    y3++;
                                    size--;
                                    if (size)
                                        goto draw_curs_from_begin;
                                }
                            }
                        }
                    } // draw cursor?
                nocursor:

                // outer loop
                skip:
                    x2 = x2 + fontwidth[display_page->font];
                }
                y2 = y2 + fontheight[display_page->font];
            }

            show_flashing_last = show_flashing;
            show_cursor_last = show_cursor;
            cx_last = cx;
            cy_last = cy;
            screen_last_valid = 1;

            if (BGRA_to_RGBA)
                swap_paldata_BGRA_with_RGBA();

            last_frame_i = frame_i;

            goto screen_refreshed;

        } // text

        if (display_page->bits_per_pixel == 32) {

            // note: as software->hardware should be avoided at all costs, pixeldata is
            //      still backed up for comparison purposes because in the very likely
            //      event the data has not changed there is no point generating a
            //      new hardware surface from the software frame when the old hardware surface
            //      can be reused. It also saves on BGRA->RGBA conversion on some platforms.

            if (!BGRA_to_RGBA) {
                // find the most recently published page to compare with
                //(the most recent READY or DISPLAYING page)
                static int64 highest_order;
                highest_order = 0;
                i2 = -1;
                for (i3 = 0; i3 <= 2; i3++) {
                    if ((display_frame[i3].state == DISPLAY_FRAME_STATE__DISPLAYING || display_frame[i3].state == DISPLAY_FRAME_STATE__READY) &&
                        display_frame[i3].order > highest_order) {
                        highest_order = display_frame[i3].order;
                        i2 = i3;
                    }
                }
                if (force_display_update)
                    goto update_display32b; // force update
                if (i2 != -1) {
                    if (!screen_last_valid)
                        goto update_display32b; // force update because of mode change?
                    i = display_page->width * display_page->height * 4;
                    if (i != (display_frame[i2].w * display_frame[i2].h * 4))
                        goto update_display32b;

                    if (displayorder_screen == 0) {
                        // a valid frame of the correct dimensions exists and we are not required to display software content
                        goto no_new_frame;
                    }

                    if (memcmp(display_frame[i2].bgra, display_page->offset, i))
                        goto update_display32b;
                    goto no_new_frame; // no need to update display
                }
            update_display32b:;
            } else {

                // BGRA_to_RGBA
                i = display_page->width * display_page->height * 4;
                if (i != pixeldatasize) {
                    free(pixeldata);
                    pixeldata = (uint8 *)malloc(i);
                    pixeldatasize = i;
                    goto update_display32;
                }
                if (force_display_update)
                    goto update_display32; // force update

                if (displayorder_screen == 0) {
                    // a valid frame of the correct dimensions exists and we are not required to display software content
                    goto no_new_frame;
                }

                if (memcmp(pixeldata, display_page->offset, i))
                    goto update_display32;
                if (!screen_last_valid)
                    goto update_display32; // force update because of mode change?
                goto no_new_frame;         // no need to update display
            update_display32:
                memcpy(pixeldata, display_page->offset, i);
            }

            // ################################ Setup new frame ################################
            {
                static int32 new_size_bytes;
                new_size_bytes = x_monitor * y_monitor * 4;
                if (new_size_bytes > display_frame[frame_i].bytes) {
                    free(display_frame[frame_i].bgra);
                    display_frame[frame_i].bgra = (uint32 *)malloc(new_size_bytes);
                    display_frame[frame_i].bytes = new_size_bytes;
                }
                display_frame[frame_i].w = x_monitor;
                display_frame[frame_i].h = y_monitor;
            }

            if (!BGRA_to_RGBA) {
                memcpy(display_frame[frame_i].bgra, display_page->offset, display_frame[frame_i].w * display_frame[frame_i].h * 4);
            } else {
                static uint32 col;
                static uint32 *src_pos;
                static uint32 *dst_pos;
                src_pos = (uint32 *)pixeldata;
                dst_pos = display_frame[frame_i].bgra;
                static int32 pixels;
                pixels = display_frame[frame_i].w * display_frame[frame_i].h;
                if (pixels > 0) {
                    while (pixels--) {
                        col = *src_pos++;
                        *dst_pos++ = (col & 0xFF00FF00) | ((col & 0xFF0000) >> 16) | ((col & 0x0000FF) << 16);
                    }
                }
            }

            goto screen_refreshed;
        } // 32

        // assume <=256 colors using palette

        if (display_page->compatible_mode == 10) { // update SCREEN 10 palette
            i2 = GetTicks() & 512;
            if (i2)
                i2 = 1;
            for (i = 0; i <= 3; i++) {
                display_page->pal[i] = pal_mode10[i2][display_page->pal[i + 4]]; // pal_mode10[0-1][0-8]
            }
        }

        i = display_page->width * display_page->height;
        i2 = 1 << display_page->bits_per_pixel; // unique colors

        // data changed?
        if (i != pixeldatasize) {
            free(pixeldata);
            pixeldata = (uint8 *)malloc(i);
            pixeldatasize = i;
            goto update_display;
        }

        if (force_display_update)
            goto update_display; // force update

        if (displayorder_screen == 0) {
            // a valid frame of the correct dimensions exists and we are not required to display software content
            goto no_new_frame;
        }

        if (memcmp(pixeldata, display_page->offset, i))
            goto update_display;
        // palette changed?
        if (memcmp(paldata, display_page->pal, i2 * 4))
            goto update_display;
        // force update because of mode change?
        if (!screen_last_valid)
            goto update_display;

        goto no_new_frame; // no need to update display

    update_display:

        // ################################ Setup new frame ################################
        {
            static int32 new_size_bytes;
            new_size_bytes = x_monitor * y_monitor * 4;
            if (new_size_bytes > display_frame[frame_i].bytes) {
                free(display_frame[frame_i].bgra);
                display_frame[frame_i].bgra = (uint32 *)malloc(new_size_bytes);
                display_frame[frame_i].bytes = new_size_bytes;
            }
            display_frame[frame_i].w = x_monitor;
            display_frame[frame_i].h = y_monitor;
        }

        display_surface_offset = display_frame[frame_i].bgra;

        memcpy(pixeldata, display_page->offset, i);
        memcpy(paldata, display_page->pal, i2 * 4);

        if (BGRA_to_RGBA)
            swap_paldata_BGRA_with_RGBA();
        static uint8 *cp;
        static uint32 *lp2;
        static uint32 c;
        cp = pixeldata;
        lp2 = display_surface_offset;
        x2 = display_page->width;
        y2 = display_page->height;
        for (y = 0; y < y2; y++) {
            for (x = 0; x < x2; x++) {
                *lp2++ = paldata[*cp++];
            } // x
        } // y
        if (BGRA_to_RGBA)
            swap_paldata_BGRA_with_RGBA();

        goto screen_refreshed;

    screen_refreshed:

        force_display_update = 0;

        screen_last_valid = 1;

        // Set new display frame as ready

        display_frame[frame_i].state = DISPLAY_FRAME_STATE__READY;
        last_hardware_display_frame_order = display_frame[frame_i].order;

    no_new_frame:;
    display_page_invalid:;

        // cancel frame if not built
        if (display_frame[frame_i].state == DISPLAY_FRAME_STATE__BUILDING) {
            last_hardware_display_frame_order = display_frame[frame_i].order;
            display_frame[frame_i].state = DISPLAY_FRAME_STATE__EMPTY;
        }

    } // lock_display==0
    if (lock_display == 1) {
        lock_display = 2;
        Sleep(0);
    }
    if (autodisplay == -1)
        autodisplay = 0;
    display_called = 1;
    return;
}
