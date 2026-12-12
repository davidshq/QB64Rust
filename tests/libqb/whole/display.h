// Tests of display() (libqb/internal/c/libqb/src/display.cpp), which builds the frame of the display page that the
// window shows: images of each mode and text images in each font, the cursor's shapes, blinking, and frames
// compared with the last one. The test turns _AUTODISPLAY off, so that the main loop does not call display() beside
// it, makes its own image the display page and calls _DISPLAY. Every value was recorded from qb64pe.exe (the parity
// target, 16f629784e) on 2026-12-12, by the same calls in a header built with it. The loaded-font check uses
// Windows' Courier New (C:/Windows/Fonts/cour.ttf) and is skipped without it.

#include "check.h"

#include <cstdio>

// The software frames display() builds, and the state it reads (libqb.cpp).
struct display_frame_struct {
    int32 state;
    int64 order;
    uint32 *bgra;
    int32 w;
    int32 h;
    int32 bytes;
};
extern display_frame_struct display_frame[3];
extern int64 display_frame_order_next;
extern int64 last_hardware_display_frame_order;
extern uint32 display_page_index;
extern uint32 frame;
extern int32 force_display_update;
extern int32 H3C0_blink_enable;
extern int32 displayorder_screen;
extern int32 screen_hide;
extern int32 lastfont;
#if __has_include("qb64rust-utf8.h")
#    include <atomic>
extern std::atomic<int32> screen_last_valid; // QB64Rust's libqb makes it atomic
#else
extern int32 screen_last_valid;
#endif
void sub__display();
void sub__autodisplay();

namespace display_help {

// Shows an image as the display page: display() builds a frame of it, as _DISPLAY does once _AUTODISPLAY is off.
// Returns a sum of the frame's pixels, each weighted by its place, or -1 when no new frame was built.
inline int64_t show(int32_t handle, bool fresh = true) {
    img_struct *saved = display_page;
    uint32 saved_index = display_page_index;
    if (handle) {
        display_page = &img[-handle];
        display_page_index = -handle;
    } else {
        display_page = NULL;
    }
    if (fresh)
        screen_last_valid = 0;
    int64 before = display_frame_order_next;
    sub__display();
    display_page = saved;
    display_page_index = saved_index;
    if (display_frame_order_next == before)
        return -2; // display() returned before choosing a frame
    for (int k = 0; k < 3; k++) {
        if (display_frame[k].order == last_hardware_display_frame_order && display_frame[k].state == 3) {
            int64_t s = 0, n = (int64_t)display_frame[k].w * display_frame[k].h;
            for (int64_t p = 0; p < n; p++)
                s += (int64_t)display_frame[k].bgra[p] * (p % 9973 + 1);
            return s;
        }
    }
    return -1;
}

// The size of the frame display() built last, as width * 10000 + height.
inline int64_t frame_size() {
    for (int k = 0; k < 3; k++)
        if (display_frame[k].order == last_hardware_display_frame_order)
            return (int64_t)display_frame[k].w * 10000 + display_frame[k].h;
    return -1;
}

// Fills an image's bytes with a pattern.
inline void fill(int32_t handle, int seed) {
    img_struct *im = &img[-handle];
    for (int k = 0; k < im->width * im->height * im->bytes_per_pixel; k++)
        im->offset[k] = (uint8_t)(k * 13 + seed * 7 + (k >> 3));
}

// Fills a text image with characters and colors, one cell with a blinking attribute.
inline void fill_text(int32_t handle) {
    img_struct *im = &img[-handle];
    for (int k = 0; k < im->width * im->height; k++) {
        im->offset[k * 2] = (uint8_t)(65 + k % 40);
        im->offset[k * 2 + 1] = (uint8_t)(k % 7 == 3 ? 0x9E : (k * 5) & 0x7F);
    }
}

} // namespace display_help
using namespace display_help;

namespace display_test {

using namespace libqb_test;

void check_graphics() {
    // _AUTODISPLAY off, so that the main loop no longer calls display() beside the test.
    sub__display(); int32_t h;
    h = func__newimage(24, 10, 13, 1); fill(h, 13);
    CHECK_INT("mode 13: frame", show(h), 123930555191762LL);
    CHECK_INT("mode 13: size", frame_size(), 240010LL);
    CHECK_INT("mode 13 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 13, a pixel changed", show(h, false), 123930555191714LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 13, the palette changed", show(h, false), 123930555191714LL);
    force_display_update = 1;
    CHECK_INT("mode 13, forced", show(h, false), 123930555191714LL);
    displayorder_screen = 0;
    CHECK_INT("mode 13, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 12, 1); fill(h, 12);
    CHECK_INT("mode 12: frame", show(h), 123931909458609LL);
    CHECK_INT("mode 12: size", frame_size(), 240010LL);
    CHECK_INT("mode 12 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 12, a pixel changed", show(h, false), 123931909483185LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 12, the palette changed", show(h, false), 123931909483185LL);
    force_display_update = 1;
    CHECK_INT("mode 12, forced", show(h, false), 123931909483185LL);
    displayorder_screen = 0;
    CHECK_INT("mode 12, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 1, 1); fill(h, 1);
    CHECK_INT("mode 1: frame", show(h), 123907947998073LL);
    CHECK_INT("mode 1: size", frame_size(), 240010LL);
    CHECK_INT("mode 1 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 1, a pixel changed", show(h, false), 123907947998271LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 1, the palette changed", show(h, false), 123907947998271LL);
    force_display_update = 1;
    CHECK_INT("mode 1, forced", show(h, false), 123907947998271LL);
    displayorder_screen = 0;
    CHECK_INT("mode 1, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 2, 1); fill(h, 2);
    CHECK_INT("mode 2: frame", show(h), 120408584498427LL);
    CHECK_INT("mode 2: size", frame_size(), 240010LL);
    CHECK_INT("mode 2 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 2, a pixel changed", show(h, false), 120408584547579LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 2, the palette changed", show(h, false), 120408584547579LL);
    force_display_update = 1;
    CHECK_INT("mode 2, forced", show(h, false), 120408584547579LL);
    displayorder_screen = 0;
    CHECK_INT("mode 2, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 9, 1); fill(h, 9);
    CHECK_INT("mode 9: frame", show(h), 123916282420614LL);
    CHECK_INT("mode 9: size", frame_size(), 240010LL);
    CHECK_INT("mode 9 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 9, a pixel changed", show(h, false), 123916287139206LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 9, the palette changed", show(h, false), 123916287139206LL);
    force_display_update = 1;
    CHECK_INT("mode 9, forced", show(h, false), 123916287139206LL);
    displayorder_screen = 0;
    CHECK_INT("mode 9, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 7, 1); fill(h, 7);
    CHECK_INT("mode 7: frame", show(h), 123916945463116LL);
    CHECK_INT("mode 7: size", frame_size(), 240010LL);
    CHECK_INT("mode 7 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 7, a pixel changed", show(h, false), 123916945506124LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 7, the palette changed", show(h, false), 123916945506124LL);
    force_display_update = 1;
    CHECK_INT("mode 7, forced", show(h, false), 123916945506124LL);
    displayorder_screen = 0;
    CHECK_INT("mode 7, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 8, 1); fill(h, 8);
    CHECK_INT("mode 8: frame", show(h), 123911896568392LL);
    CHECK_INT("mode 8: size", frame_size(), 240010LL);
    CHECK_INT("mode 8 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 8, a pixel changed", show(h, false), 123911896568224LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 8, the palette changed", show(h, false), 123911896568224LL);
    force_display_update = 1;
    CHECK_INT("mode 8, forced", show(h, false), 123911896568224LL);
    displayorder_screen = 0;
    CHECK_INT("mode 8, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 11, 1); fill(h, 11);
    CHECK_INT("mode 11: frame", show(h), 123929443848609LL);
    CHECK_INT("mode 11: size", frame_size(), 240010LL);
    CHECK_INT("mode 11 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 11, a pixel changed", show(h, false), 123929437557153LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 11, the palette changed", show(h, false), 123929437557153LL);
    force_display_update = 1;
    CHECK_INT("mode 11, forced", show(h, false), 123929437557153LL);
    displayorder_screen = 0;
    CHECK_INT("mode 11, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 256, 1); fill(h, 256);
    CHECK_INT("mode 256: frame", show(h), 123910264075640LL);
    CHECK_INT("mode 256: size", frame_size(), 240010LL);
    CHECK_INT("mode 256 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 256, a pixel changed", show(h, false), 123910264024952LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 256, the palette changed", show(h, false), 123910264024952LL);
    force_display_update = 1;
    CHECK_INT("mode 256, forced", show(h, false), 123910264024952LL);
    displayorder_screen = 0;
    CHECK_INT("mode 256, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    h = func__newimage(24, 10, 32, 1); fill(h, 32);
    CHECK_INT("mode 32: frame", show(h), 62895531284284LL);
    CHECK_INT("mode 32: size", frame_size(), 240010LL);
    CHECK_INT("mode 32 again, unchanged", show(h, false), -1LL);
    img[-h].offset[5] ^= 1;
    CHECK_INT("mode 32, a pixel changed", show(h, false), 62895531283772LL);
    if (img[-h].pal) img[-h].pal[1] ^= 0x0F0F0F;
    CHECK_INT("mode 32, the palette changed", show(h, false), -1LL);
    force_display_update = 1;
    CHECK_INT("mode 32, forced", show(h, false), 62895531283772LL);
    displayorder_screen = 0;
    CHECK_INT("mode 32, software content not shown", show(h, false), -1LL);
    displayorder_screen = 1; sub__freeimage(h, 1);
    // A 32-bit image of another size after one of this size.
    h = func__newimage(30, 20, 32, 1); fill(h, 3); show(h); sub__freeimage(h, 1); h = func__newimage(12, 6, 32, 1); fill(h, 3);
    CHECK_INT("another size, unforced", show(h, false), 5795838524174LL);
    CHECK_INT("its size", frame_size(), 120006LL);
    sub__freeimage(h, 1);
    // Mode 10 blinks its palette with the time: only the size is checked.
    h = func__newimage(24, 10, 10, 1); fill(h, 10); show(h);
    CHECK_INT("mode 10: size", frame_size(), 240010LL);
    sub__freeimage(h, 1);
    // No display page, and a hidden screen.
    CHECK_INT("no display page", show(0), -1LL);
    h = func__newimage(8, 8, 13, 1); screen_hide = 1;
    CHECK_INT("a hidden screen", show(h), -2LL);
    screen_hide = 0; sub__freeimage(h, 1);
}

void check_text() {
    int32_t t;
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 1;
    CHECK_INT("text font 8 frame 0 blink 1: frame", show(t), 20225429163104225LL);
    CHECK_INT("text font 8 frame 0 blink 1: size", frame_size(), 960032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 0;
    CHECK_INT("text font 8 frame 0 blink 0: frame", show(t), 20228033602036775LL);
    CHECK_INT("text font 8 frame 0 blink 0: size", frame_size(), 960032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 1;
    CHECK_INT("text font 8 frame 8 blink 1: frame", show(t), 20221303346264315LL);
    CHECK_INT("text font 8 frame 8 blink 1: size", frame_size(), 960032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 0;
    CHECK_INT("text font 8 frame 8 blink 0: frame", show(t), 20228033856280615LL);
    CHECK_INT("text font 8 frame 8 blink 0: size", frame_size(), 960032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 14; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 1;
    CHECK_INT("text font 14 frame 0 blink 1: frame", show(t), 61926655250181845LL);
    CHECK_INT("text font 14 frame 0 blink 1: size", frame_size(), 960056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 14; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 0;
    CHECK_INT("text font 14 frame 0 blink 0: frame", show(t), 61935525162425765LL);
    CHECK_INT("text font 14 frame 0 blink 0: size", frame_size(), 960056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 14; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 1;
    CHECK_INT("text font 14 frame 8 blink 1: frame", show(t), 61916677759220845LL);
    CHECK_INT("text font 14 frame 8 blink 1: size", frame_size(), 960056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 14; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 0;
    CHECK_INT("text font 14 frame 8 blink 0: frame", show(t), 61935525617209765LL);
    CHECK_INT("text font 14 frame 8 blink 0: size", frame_size(), 960056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 1;
    CHECK_INT("text font 16 frame 0 blink 1: frame", show(t), 80879511678699890LL);
    CHECK_INT("text font 16 frame 0 blink 1: size", frame_size(), 960064LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 0;
    CHECK_INT("text font 16 frame 0 blink 0: frame", show(t), 80891591010656855LL);
    CHECK_INT("text font 16 frame 0 blink 0: size", frame_size(), 960064LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 1;
    CHECK_INT("text font 16 frame 8 blink 1: frame", show(t), 80867957094185805LL);
    CHECK_INT("text font 16 frame 8 blink 1: size", frame_size(), 960064LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 0;
    CHECK_INT("text font 16 frame 8 blink 0: frame", show(t), 80891591515575895LL);
    CHECK_INT("text font 16 frame 8 blink 0: size", frame_size(), 960064LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 9; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 1;
    CHECK_INT("text font 9 frame 0 blink 1: frame", show(t), 80888554570434105LL);
    CHECK_INT("text font 9 frame 0 blink 1: size", frame_size(), 1920032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 9; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 0;
    CHECK_INT("text font 9 frame 0 blink 0: frame", show(t), 80898970788252930LL);
    CHECK_INT("text font 9 frame 0 blink 0: size", frame_size(), 1920032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 9; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 1;
    CHECK_INT("text font 9 frame 8 blink 1: frame", show(t), 80872054205299760LL);
    CHECK_INT("text font 9 frame 8 blink 1: size", frame_size(), 1920032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 9; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 0;
    CHECK_INT("text font 9 frame 8 blink 0: frame", show(t), 80898971805054210LL);
    CHECK_INT("text font 9 frame 8 blink 0: size", frame_size(), 1920032LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 15; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 1;
    CHECK_INT("text font 15 frame 0 blink 1: frame", show(t), 214382009461274925LL);
    CHECK_INT("text font 15 frame 0 blink 1: size", frame_size(), 1920056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 15; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 0;
    CHECK_INT("text font 15 frame 0 blink 0: frame", show(t), 214412466481841625LL);
    CHECK_INT("text font 15 frame 0 blink 0: size", frame_size(), 1920056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 15; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 1;
    CHECK_INT("text font 15 frame 8 blink 1: frame", show(t), 214348461489579345LL);
    CHECK_INT("text font 15 frame 8 blink 1: size", frame_size(), 1920056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 15; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 0;
    CHECK_INT("text font 15 frame 8 blink 0: frame", show(t), 214412468300803545LL);
    CHECK_INT("text font 15 frame 8 blink 0: size", frame_size(), 1920056LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 17; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 1;
    CHECK_INT("text font 17 frame 0 blink 1: frame", show(t), 224529804572342915LL);
    CHECK_INT("text font 17 frame 0 blink 1: size", frame_size(), 1920064LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 17; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0; H3C0_blink_enable = 0;
    CHECK_INT("text font 17 frame 0 blink 0: frame", show(t), 224563728783346325LL);
    CHECK_INT("text font 17 frame 0 blink 0: size", frame_size(), 1920064LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 17; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 1;
    CHECK_INT("text font 17 frame 8 blink 1: frame", show(t), 224504672048133745LL);
    CHECK_INT("text font 17 frame 8 blink 1: size", frame_size(), 1920064LL);
    sub__freeimage(t, 1);
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].font = 17; img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 8; H3C0_blink_enable = 0;
    CHECK_INT("text font 17 frame 8 blink 0: frame", show(t), 224563730802848405LL);
    CHECK_INT("text font 17 frame 8 blink 0: size", frame_size(), 1920064LL);
    sub__freeimage(t, 1);
    H3C0_blink_enable = 1;
    // Each cursor shape, from LOCATE's start and stop lines.
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 0; img[-t].cursor_lastvalue = 0; frame = 8;
    CHECK_INT("cursor 0 to 0 font 16", show(t), 11372406547941715LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 0; img[-t].cursor_lastvalue = 0; frame = 8;
    CHECK_INT("cursor 0 to 0 font 8", show(t), 2844619407728005LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 5; img[-t].cursor_lastvalue = 0; frame = 8;
    CHECK_INT("cursor 5 to 0 font 16", show(t), 11372406546880235LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 5; img[-t].cursor_lastvalue = 0; frame = 8;
    CHECK_INT("cursor 5 to 0 font 8", show(t), 2844619407457705LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 6; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 6 to 3 font 16", show(t), 11372406560942635LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 6; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 6 to 3 font 8", show(t), 2844619409939195LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 2; frame = 8;
    CHECK_INT("cursor 2 to 2 font 16", show(t), 11372406547476595LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 2; frame = 8;
    CHECK_INT("cursor 2 to 2 font 8", show(t), 2844619407793285LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 3 to 3 font 16", show(t), 11372406547509235LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 3 to 3 font 8", show(t), 2844619407642495LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 5; img[-t].cursor_lastvalue = 5; frame = 8;
    CHECK_INT("cursor 5 to 5 font 16", show(t), 11372406548855635LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 5; img[-t].cursor_lastvalue = 5; frame = 8;
    CHECK_INT("cursor 5 to 5 font 8", show(t), 2844619408453905LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 4; frame = 8;
    CHECK_INT("cursor 3 to 4 font 16", show(t), 11372406550765755LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 4; frame = 8;
    CHECK_INT("cursor 3 to 4 font 8", show(t), 2844619408920045LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 5; frame = 8;
    CHECK_INT("cursor 3 to 5 font 16", show(t), 11372406552610595LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 5; frame = 8;
    CHECK_INT("cursor 3 to 5 font 8", show(t), 2844619409353545LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 9; frame = 8;
    CHECK_INT("cursor 3 to 9 font 16", show(t), 11372406558015915LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 3; img[-t].cursor_lastvalue = 9; frame = 8;
    CHECK_INT("cursor 3 to 9 font 8", show(t), 2844619409754405LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 4; img[-t].cursor_lastvalue = 12; frame = 8;
    CHECK_INT("cursor 4 to 12 font 16", show(t), 11372406558015915LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 4; img[-t].cursor_lastvalue = 12; frame = 8;
    CHECK_INT("cursor 4 to 12 font 8", show(t), 2844619409754405LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 0; img[-t].cursor_lastvalue = 2; frame = 8;
    CHECK_INT("cursor 0 to 2 font 16", show(t), 11372406549664835LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 0; img[-t].cursor_lastvalue = 2; frame = 8;
    CHECK_INT("cursor 0 to 2 font 8", show(t), 2844619408366525LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 1; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 1 to 3 font 16", show(t), 11372406549232355LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 1; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 1 to 3 font 8", show(t), 2844619408281015LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 0; img[-t].cursor_lastvalue = 7; frame = 8;
    CHECK_INT("cursor 0 to 7 font 16", show(t), 11372406563727235LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 0; img[-t].cursor_lastvalue = 7; frame = 8;
    CHECK_INT("cursor 0 to 7 font 8", show(t), 2844619410848015LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 1; img[-t].cursor_lastvalue = 15; frame = 8;
    CHECK_INT("cursor 1 to 15 font 16", show(t), 11372406562665755LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 1; img[-t].cursor_lastvalue = 15; frame = 8;
    CHECK_INT("cursor 1 to 15 font 8", show(t), 2844619410577715LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 2 to 3 font 16", show(t), 11372406548105595LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 3; frame = 8;
    CHECK_INT("cursor 2 to 3 font 8", show(t), 2844619407978075LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 4; frame = 8;
    CHECK_INT("cursor 2 to 4 font 16", show(t), 11372406552610595LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 4; frame = 8;
    CHECK_INT("cursor 2 to 4 font 8", show(t), 2844619409353545LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 5; frame = 8;
    CHECK_INT("cursor 2 to 5 font 16", show(t), 11372406561538995LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 5; frame = 8;
    CHECK_INT("cursor 2 to 5 font 8", show(t), 2844619410274775LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 31; frame = 8;
    CHECK_INT("cursor 2 to 31 font 16", show(t), 11372406561538995LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 2; img[-t].cursor_lastvalue = 31; frame = 8;
    CHECK_INT("cursor 2 to 31 font 8", show(t), 2844619410274775LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 16; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 20; img[-t].cursor_lastvalue = 30; frame = 8;
    CHECK_INT("cursor 20 to 30 font 16", show(t), 11372406558015915LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].font = 8; img[-t].cursor_show = 1; img[-t].cursor_x = 2; img[-t].cursor_y = 2; img[-t].cursor_firstvalue = 20; img[-t].cursor_lastvalue = 30; frame = 8;
    CHECK_INT("cursor 20 to 30 font 8", show(t), 2844619409754405LL);
    sub__freeimage(t, 1);
    // The cursor held at the end of a line (holding_cursor 2) shows at the start of the next.
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].cursor_show = 1; img[-t].cursor_x = 6; img[-t].cursor_y = 2; img[-t].holding_cursor = 2; frame = 8;
    CHECK_INT("held cursor on row 2", show(t), 11372701956959735LL);
    sub__freeimage(t, 1);
    t = func__newimage(6, 3, 0, 1); fill_text(t); img[-t].cursor_show = 1; img[-t].cursor_x = 6; img[-t].cursor_y = 3; img[-t].holding_cursor = 2; frame = 8;
    CHECK_INT("held cursor on row 3", show(t), 11372708866167735LL);
    sub__freeimage(t, 1);
    // A frame compared with the last one: unchanged, a cell changed, the cursor moved, blinking, the palette.
    t = func__newimage(12, 4, 0, 1); fill_text(t); img[-t].cursor_show = 1; img[-t].cursor_x = 3; img[-t].cursor_y = 2; frame = 0;
    CHECK_INT("compared: first", show(t), 80879511678699890LL);
    CHECK_INT("compared: unchanged", show(t, false), -1LL);
    img[-t].offset[10] = 'Z';
    CHECK_INT("compared: a cell changed", show(t, false), 80879532678180665LL);
    img[-t].cursor_x = 5;
    CHECK_INT("compared: the cursor moved", show(t, false), 80879532678180665LL);
    frame = 8;
    CHECK_INT("compared: the cursor and blinking shown", show(t, false), 80867717640169260LL);
    frame = 0;
    CHECK_INT("compared: hidden again", show(t, false), 80879532678180665LL);
    img[-t].pal[2] = 0x123456;
    CHECK_INT("compared: the palette changed", show(t, false), 72391754252848773LL);
    displayorder_screen = 0;
    CHECK_INT("compared: software content not shown", show(t, false), -1LL);
    displayorder_screen = 1; sub__freeimage(t, 1);
    t = func__newimage(20, 2, 0, 1); fill_text(t); show(t); sub__freeimage(t, 1); t = func__newimage(12, 4, 0, 1); fill_text(t);
    CHECK_INT("another size", show(t, false), 80879511678699890LL);
    CHECK_INT("its size", frame_size(), 960064LL);
    sub__freeimage(t, 1);
    frame = 0;
}

void check_loaded_font() {
    FILE *ff = fopen("C:/Windows/Fonts/cour.ttf", "rb"); if (!ff) { printf("display: no Courier New, the loaded-font check skipped\n"); sub__autodisplay(); return; } fclose(ff);
    int32_t f = func__loadfont(libqb_test::string_of("C:/Windows/Fonts/cour.ttf"), 16, libqb_test::string_of("monospace"), 0, 1);
    CHECK_INT("loaded", f >= 32, 1LL);
    int32_t t = func__newimage(8, 3, 0, 1); fill_text(t); sub__font(f, t, 1); frame = 0;
    CHECK_INT("a text image in a loaded font", show(t), 31604219444690115LL);
    CHECK_INT("its size", frame_size(), 800048LL);
    sub__freeimage(t, 1); sub__freefont(f);
    sub__autodisplay();
}

} // namespace display_test

int32_t display_tests() {
    using namespace display_test;
    check_graphics();
    check_text();
    check_loaded_font();
    return finish("display");
}
