// Tests of what draws in libqb/internal/c/libqb/src/hardware-rendering.cpp: hardware images drawn onto images and the
// window in 2D and 3D, where the software screen goes in the window (prepare_environment_2d), and the frames
// GLUT_DISPLAY_REQUEST puts together from a program's hardware images. OpenGL belongs to the window's thread, so the
// direct calls are made from the program's SUB _GL (hardware_drawing.bas), and the pixels are read back there.
//
// The pictures use flat colors and no smoothing, where every OpenGL driver gives the same pixels. The values follow
// from the code's own rules and were confirmed by a run before its static variables became locals.

#include "check.h"
#include "qb64rust-hardware-rendering.h"
#include "window.h"

#include <cstdlib>
#include <string>

#ifndef GL_BGRA
#    define GL_BGRA 0x80E1
#endif

// The renderer's functions, which no header of libqb declares.
int32 new_hardware_img(int32 x, int32 y, uint32 *pixels, int32 flags);
void free_hardware_img(int32 handle, int32 caller_id);
void prepare_environment_2d();
int32 environment_2d__get_window_x1_coord(int32 x);
int32 environment_2d__get_window_y1_coord(int32 y);
int32 environment_2d__get_window_x2_coord(int32 x);
int32 environment_2d__get_window_y2_coord(int32 y);
void hardware_buffer_flush();
void clear_depthbuffer(int32 dst_img);
void hardware_img_put(int32 dst_x1, int32 dst_y1, int32 dst_x2, int32 dst_y2, int32 src_img, int32 dst_img, int32 src_x1, int32 src_y1, int32 src_x2,
                      int32 src_y2, int32 use_alpha, int32 smooth);
void hardware_img_tri2d(float dst_x1, float dst_y1, float dst_x2, float dst_y2, float dst_x3, float dst_y3, int32 src_img, int32 dst_img, float src_x1,
                        float src_y1, float src_x2, float src_y2, float src_x3, float src_y3, int32 use_alpha, int32 smooth);
void hardware_img_tri3d(float dst_x1, float dst_y1, float dst_z1, float dst_x2, float dst_y2, float dst_z2, float dst_x3, float dst_y3, float dst_z3,
                        int32 src_img, int32 dst_img, float src_x1, float src_y1, float src_x2, float src_y2, float src_x3, float src_y3, int32 use_alpha,
                        int32 smooth, int32 cull_mode, int32 depthbuffer_mode);

extern int32 force_NPO2_fix;
namespace hardware_drawing_test {
using namespace libqb_test;

const uint32 RED = 0xFFFF0000, GREEN = 0xFF00FF00, BLUE = 0xFF0000FF, WHITE = 0xFFFFFFFF, BLACK = 0xFF000000;

// A pixel as one letter: R, G, B, W and K (black), '.' for one that is see-through, '?' for any other color. The
// alpha of the window's pixels is not looked at.
char letter(uint32 c, bool alpha) {
    if (alpha && !(c >> 24))
        return '.';
    switch (c | 0xFF000000) {
    case RED: return 'R';
    case GREEN: return 'G';
    case BLUE: return 'B';
    case WHITE: return 'W';
    case BLACK: return 'K';
    }
    return '?';
}

// Image dst as letters, row by row from its top row, once what was drawn on it is done.
std::string picture(int32 dst) {
    hardware_buffer_flush();
    set_render_dest(dst);
    auto img = (hardware_img_struct *)list_get(hardware_img_handles, dst);
    std::string s;
    for (int32 y = 0; y < img->h; y++) {
        if (y)
            s += " ";
        for (int32 x = 0; x < img->w; x++) {
            uint32 c = 0;
            glReadPixels(x, y, 1, 1, GL_BGRA, GL_UNSIGNED_BYTE, &c);
            s += letter(c, true);
        }
    }
    return s;
}

// The pixel at x, y of the window, from its top left, as a letter.
char window_pixel(int32 x, int32 y) {
    hardware_buffer_flush();
    set_render_dest(0);
    uint32 c = 0;
    glReadPixels(x, GLUTEmu_WindowGetFramebufferSize().second - 1 - y, 1, 1, GL_BGRA, GL_UNSIGNED_BYTE, &c);
    return letter(c, false);
}

// A w by h image of one color, its pixels kept for later (as _COPYIMAGE(..., 33) leaves it).
int32 plain(int32 w, int32 h, uint32 color) {
    uint32 *p = (uint32 *)malloc(w * h * 4);
    for (int32 i = 0; i < w * h; i++)
        p[i] = color;
    return new_hardware_img(w, h, p, NEW_HARDWARE_IMG__BUFFER_CONTENT);
}

// Red and green over blue and white.
int32 four() {
    uint32 p[4] = {RED, GREEN, BLUE, WHITE};
    return new_hardware_img(2, 2, p, NEW_HARDWARE_IMG__BUFFER_CONTENT | NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER);
}

void put_onto_images() {
    int32 src = four();
    int32 dst = plain(4, 4, BLACK);
    hardware_img_put(0, 0, 3, 3, src, dst, 0, 0, 1, 1, 0, 0);
    CHECK_TEXT("put, twice as large", picture(dst), "RRGG RRGG BBWW BBWW");
    hardware_img_put(3, 0, 0, 3, src, dst, 0, 0, 1, 1, 0, 0);
    CHECK_TEXT("put, right to left", picture(dst), "GGRR GGRR WWBB WWBB");
    hardware_img_put(0, 3, 3, 0, src, dst, 0, 0, 1, 1, 0, 0);
    CHECK_TEXT("put, bottom to top", picture(dst), "BBWW BBWW RRGG RRGG");
    hardware_img_put(0, 0, 3, 3, src, dst, 1, 1, 0, 0, 0, 0);
    CHECK_TEXT("put, the source's corners swapped", picture(dst), "WWBB WWBB GGRR GGRR");
    hardware_img_put(0, 0, 3, 3, src, dst, 1, 0, 1, 0, 0, 0);
    CHECK_TEXT("put, one pixel", picture(dst), "GGGG GGGG GGGG GGGG");
    hardware_img_put(1, 1, 2, 2, src, dst, 0, 0, 1, 1, 0, 0);
    CHECK_TEXT("put, in the middle", picture(dst), "GGGG GRGG GBWG GGGG");

    int32 clear = plain(1, 1, 0x00FF0000);
    hardware_img_put(0, 0, 1, 3, clear, dst, 0, 0, 0, 0, 1, 0);
    CHECK_TEXT("put a see-through image, with alpha", picture(dst), "GGGG GRGG GBWG GGGG");
    hardware_img_put(0, 0, 1, 3, clear, dst, 0, 0, 0, 0, 0, 0);
    CHECK_TEXT("put a see-through image, without alpha", picture(dst), "..GG ..GG ..WG ..GG");

    // Smoothing a plain image changes nothing.
    int32 blue = plain(2, 2, BLUE);
    hardware_img_put(0, 0, 3, 3, blue, dst, 0, 0, 1, 1, 0, 1);
    CHECK_TEXT("put a plain image, smoothed", picture(dst), "BBBB BBBB BBBB BBBB");

    // An image whose pixels go to OpenGL at once, as the software screen's do.
    uint32 p[2] = {WHITE, RED};
    int32 now = new_hardware_img(2, 1, p, 0);
    hardware_img_put(0, 0, 3, 3, now, dst, 0, 0, 1, 0, 0, 0);
    CHECK_TEXT("put an image made from its pixels at once", picture(dst), "WWRR WWRR WWRR WWRR");

    // An image drawn on is the source of the next one.
    int32 copy = plain(2, 2, BLACK);
    hardware_img_put(0, 0, 1, 1, dst, copy, 1, 0, 2, 1, 0, 0);
    CHECK_TEXT("put an image that was drawn on", picture(copy), "WR WR");

    for (int32 h : {src, dst, clear, blue, now, copy})
        free_hardware_img(h, 0);
}

void sizes_not_powers_of_two() {
    // With force_NPO2_fix, what an old card needs: the texture is widened to a power of two.
    force_NPO2_fix = 1;
    uint32 p[3] = {RED, GREEN, BLUE};
    int32 at_once = new_hardware_img(3, 1, p, 0);
    int32 kept = new_hardware_img(3, 1, p, NEW_HARDWARE_IMG__BUFFER_CONTENT | NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER);
    force_NPO2_fix = 0;
    auto img = (hardware_img_struct *)list_get(hardware_img_handles, at_once);
    CHECK_INT("a widened image: its way", img->source_state.PO2_fix, PO2_FIX__EXPANDED);
    CHECK_INT("a widened image: its width", img->PO2_w, 4);
    CHECK_INT("a widened image: its height", img->PO2_h, 1);
    int32 dst = plain(4, 4, BLACK);
    hardware_img_put(0, 0, 2, 2, at_once, dst, 0, 0, 2, 0, 0, 0);
    CHECK_TEXT("put a widened image", picture(dst), "RGBK RGBK RGBK KKKK");
    force_NPO2_fix = 1;
    hardware_img_put(1, 1, 3, 3, kept, dst, 0, 0, 2, 0, 0, 0);
    force_NPO2_fix = 0;
    CHECK_TEXT("put an image widened when first used", picture(dst), "RGBK RRGB RRGB KRGB");
    hardware_img_tri2d(0, 0, 3, 0, 0, 3, kept, dst, 0, 0, 0, 0, 0, 0, 0, 0);
    CHECK_INT("a triangle from a widened image: its corner", picture(dst)[0], 'R');
    for (int32 h : {at_once, kept, dst})
        free_hardware_img(h, 0);
}

void triangles_2d() {
    int32 src = four();
    int32 dst = plain(8, 8, BLACK);
    // Two triangles that make the whole image.
    hardware_img_tri2d(0, 0, 7, 0, 0, 7, src, dst, 0, 0, 0, 0, 0, 0, 0, 0);
    hardware_img_tri2d(7, 7, 0, 7, 7, 0, src, dst, 1, 1, 1, 1, 1, 1, 0, 0);
    std::string s = picture(dst);
    CHECK_INT("triangles: the top left", s[0], 'R');
    CHECK_INT("triangles: the middle of the left side", s[9 * 4], 'R');
    CHECK_INT("triangles: the bottom right", s[9 * 7 + 7], 'W');
    CHECK_INT("triangles: the middle of the right side", s[9 * 4 + 7], 'W');
    // One triangle in each order of its corners, and each way of smoothing, over black.
    int32 black = plain(1, 1, BLACK);
    int32 green = plain(1, 1, GREEN);
    for (int32 smooth = 0; smooth <= 3; smooth++) {
        hardware_img_put(0, 0, 7, 7, black, dst, 0, 0, 0, 0, 0, 0);
        hardware_img_tri2d(6, 1, 1, 6, 1, 1, green, dst, 0, 0, 0, 0, 0, 0, smooth & 1, smooth);
        s = picture(dst);
        CHECK_INT("a triangle: outside, top left", s[0], 'K');
        CHECK_INT("a triangle: inside", s[9 * 2 + 2], 'G');
        CHECK_INT("a triangle: outside, bottom right", s[9 * 6 + 6], 'K');
    }
    // A flat triangle draws nothing, in either direction.
    hardware_img_put(0, 0, 7, 7, black, dst, 0, 0, 0, 0, 0, 0);
    hardware_img_tri2d(3, 1, 3, 4, 3, 6, green, dst, 0, 0, 0, 0, 0, 0, 0, 0);
    hardware_img_tri2d(1, 3, 4, 3, 6, 3, green, dst, 0, 0, 0, 0, 0, 0, 0, 0);
    CHECK_TEXT("flat triangles", picture(dst), "KKKKKKKK KKKKKKKK KKKKKKKK KKKKKKKK KKKKKKKK KKKKKKKK KKKKKKKK KKKKKKKK");
    for (int32 h : {src, dst, black, green})
        free_hardware_img(h, 0);
}

// Draws a triangle that covers the whole of image dst (or the window, 0) at depth z, clockwise or not.
void cover(int32 src, int32 dst, float z, int32 cull, int32 depth, bool turned = false) {
    float far_x = turned ? -50 : 50, far_y = turned ? 50 : -50;
    hardware_img_tri3d(-50, 50, z, 50, 50, z, far_x, far_y, z, src, dst, 0, 0, 0, 0, 0, 0, 0, 0, cull, depth);
    hardware_img_tri3d(far_x, far_y, z, 50, 50, z, 50, -50, z, src, dst, 0, 0, 0, 0, 0, 0, 1, 1, cull, depth);
    hardware_img_tri3d(-50, 50, z, far_x, far_y, z, -50, -50, z, src, dst, 0, 0, 0, 0, 0, 0, 1, 2, cull, depth);
}

void triangles_3d() {
    int32 red = plain(1, 1, RED), green = plain(1, 1, GREEN), blue = plain(1, 1, BLUE), black = plain(1, 1, BLACK);
    for (int32 size : {3, 5}) { // wider than high, then higher than wide
        int32 dst = plain(size, 8 - size, BLACK);
        int32 middle = (8 - size) / 2 * (size + 1) + size / 2;
        auto center = [&] { return picture(dst)[middle]; };
        clear_depthbuffer(dst);
        cover(red, dst, -2, CULL_MODE__NONE, DEPTHBUFFER_MODE__ON);
        CHECK_INT("3D: drawn", center(), 'R');
        cover(green, dst, -3, CULL_MODE__NONE, DEPTHBUFFER_MODE__ON);
        CHECK_INT("3D: hidden behind it", center(), 'R');
        cover(green, dst, -1, CULL_MODE__NONE, DEPTHBUFFER_MODE__LOCKED);
        CHECK_INT("3D: in front, the depth buffer locked", center(), 'G');
        cover(blue, dst, -1.5, CULL_MODE__NONE, DEPTHBUFFER_MODE__ON);
        CHECK_INT("3D: the locked one left no depth", center(), 'B');
        cover(red, dst, -3, CULL_MODE__NONE, DEPTHBUFFER_MODE__OFF);
        CHECK_INT("3D: behind, the depth buffer off", center(), 'R');
        clear_depthbuffer(dst);
        cover(green, dst, -3, CULL_MODE__NONE, DEPTHBUFFER_MODE__ON);
        CHECK_INT("3D: behind, the depth buffer cleared", center(), 'G');
        hardware_img_put(0, 0, size - 1, 7 - size, black, dst, 0, 0, 0, 0, 0, 0);
        CHECK_INT("2D after 3D", center(), 'K');
        free_hardware_img(dst, 0);
    }

    // Which side of a triangle is drawn: the corners right, top, left go round against the clock.
    int32 dst = plain(4, 4, BLACK);
    const float X[3] = {50, 0, -50}, Y[3] = {-50, 50, -50};
    for (int32 turned = 0; turned <= 1; turned++)
        for (int32 cull : {CULL_MODE__NONE, CULL_MODE__CLOCKWISE_ONLY, CULL_MODE__ANTICLOCKWISE_ONLY, CULL_MODE__CLOCKWISE_ONLY}) {
            int32 a = turned ? 2 : 0, c = turned ? 0 : 2;
            hardware_img_put(0, 0, 3, 3, black, dst, 0, 0, 0, 0, 0, 0);
            hardware_img_tri3d(X[a], Y[a], -2, X[1], Y[1], -2, X[c], Y[c], -2, red, dst, 0, 0, 0, 0, 0, 0, 0, 3, cull, DEPTHBUFFER_MODE__OFF);
            bool drawn = cull == CULL_MODE__NONE || (cull == CULL_MODE__CLOCKWISE_ONLY) == (turned == 1);
            CHECK_INT("3D: the side drawn", picture(dst)[6], drawn ? 'R' : 'K');
        }
    for (int32 h : {red, green, blue, black, dst})
        free_hardware_img(h, 0);
}

// On the window, whose size is that of the program's screen (320 by 200).
void onto_the_window() {
    int32 src = four(), black = plain(1, 1, BLACK), red = plain(1, 1, RED), green = plain(1, 1, GREEN);
    hardware_img_put(0, 0, 319, 199, black, 0, 0, 0, 0, 0, 0, 0);
    hardware_img_put(100, 50, 199, 149, src, -1, 0, 0, 1, 1, 0, 0);
    CHECK_INT("window: left of the image", window_pixel(99, 60), 'K');
    CHECK_INT("window: the image's top left", window_pixel(100, 50), 'R');
    CHECK_INT("window: its top right", window_pixel(199, 50), 'G');
    CHECK_INT("window: its bottom left", window_pixel(100, 149), 'B');
    CHECK_INT("window: its bottom right", window_pixel(199, 149), 'W');
    CHECK_INT("window: below the image", window_pixel(150, 150), 'K');
    hardware_img_tri2d(200, 0, 319, 0, 319, 100, green, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    hardware_img_tri2d(0, 199, 0, 150, 50, 199, red, -1, 0, 0, 0, 0, 0, 0, 0, 0);
    CHECK_INT("window: a triangle", window_pixel(300, 10), 'G');
    CHECK_INT("window: beside the triangle", window_pixel(210, 90), 'K');
    CHECK_INT("window: the other triangle", window_pixel(5, 190), 'R');
    hardware_img_tri2d(310, 20, 310, 60, 310, 90, red, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    hardware_img_tri2d(210, 5, 250, 5, 300, 5, red, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    CHECK_INT("window: a flat triangle", window_pixel(250, 5), 'G');
    clear_depthbuffer(0);
    cover(red, 0, -2, CULL_MODE__NONE, DEPTHBUFFER_MODE__ON);
    cover(green, -1, -3, CULL_MODE__NONE, DEPTHBUFFER_MODE__ON);
    CHECK_INT("window: 3D", window_pixel(160, 100), 'R');
    for (int32 h : {src, black, red, green})
        free_hardware_img(h, 0);
}

// Where a screen of sw by sh goes in a window of ww by wh: its corners, its size, the two scales in thousandths, then
// whether it is smoothed and which stripes it needs.
std::string place(int32 sw, int32 sh, int32 ww, int32 wh) {
    environment_2d__screen_width = sw;
    environment_2d__screen_height = sh;
    environment__window_width = ww;
    environment__window_height = wh;
    prepare_environment_2d();
    auto n = [](int64_t v) { return std::to_string(v) + " "; };
    return n(environment_2d__screen_x1) + n(environment_2d__screen_y1) + n(environment_2d__screen_x2) + n(environment_2d__screen_y2) + "size " +
           n(environment_2d__screen_scaled_width) + n(environment_2d__screen_scaled_height) + "scale " +
           n((int64_t)(environment_2d__screen_x_scale * 1000 + 0.5f)) + n((int64_t)(environment_2d__screen_y_scale * 1000 + 0.5f)) + "smooth " +
           n(environment_2d__screen_smooth) + "stripes " + std::to_string(environment_2d__letterbox);
}

void screen_in_the_window() {
    int32 was_full = full_screen, was_auto = resize_auto, was_smooth = fullscreen_smooth;
    int32 ww = environment__window_width, wh = environment__window_height;
    int32 sw = environment_2d__screen_width, sh = environment_2d__screen_height;

    CHECK_TEXT("the same size", place(320, 200, 320, 200), "0 0 319 199 size 320 200 scale 1000 1000 smooth 0 stripes 0");
    CHECK_TEXT("a larger window", place(320, 200, 640, 480), "0 0 319 199 size 320 200 scale 1000 1000 smooth 0 stripes 0");
    resize_auto = 1;
    CHECK_TEXT("_STRETCH, the same shape", place(320, 200, 640, 400), "0 0 639 399 size 640 400 scale 2000 2000 smooth 0 stripes 0");
    CHECK_TEXT("_STRETCH, a wider window", place(320, 200, 800, 400), "80 0 719 399 size 640 400 scale 2000 2000 smooth 0 stripes 1");
    CHECK_TEXT("a pixel in it", std::to_string(environment_2d__get_window_x1_coord(10)) + " " + std::to_string(environment_2d__get_window_y1_coord(10)) + " " +
                                    std::to_string(environment_2d__get_window_x2_coord(10)) + " " + std::to_string(environment_2d__get_window_y2_coord(10)),
               "100 20 101 21");
    resize_auto = 2;
    CHECK_TEXT("_SMOOTH, a higher window", place(320, 200, 640, 480), "0 40 639 439 size 640 400 scale 2000 2000 smooth 1 stripes 2");
    CHECK_TEXT("_SMOOTH, a window one pixel high", place(320, 200, 640, 1), "319 0 319 0 size 1 1 scale 3 5 smooth 1 stripes 1");
    CHECK_TEXT("_SMOOTH, a window one pixel wide", place(320, 200, 1, 640), "0 319 0 319 size 1 1 scale 3 5 smooth 1 stripes 2");
    resize_auto = 0;
    full_screen = 1;
    fullscreen_smooth = 1;
    CHECK_TEXT("full screen, stretched", place(320, 200, 800, 400), "0 0 799 399 size 800 400 scale 2500 2000 smooth 1 stripes 0");
    full_screen = 2;
    fullscreen_smooth = 0;
    CHECK_TEXT("full screen, square pixels", place(320, 200, 800, 400), "80 0 719 399 size 640 400 scale 2000 2000 smooth 0 stripes 1");
    CHECK_TEXT("full screen, square pixels, the same shape", place(320, 200, 640, 400), "0 0 639 399 size 640 400 scale 2000 2000 smooth 0 stripes 0");

    full_screen = was_full;
    resize_auto = was_auto;
    fullscreen_smooth = was_smooth;
    place(sw, sh, ww, wh);
}

// What the program's frames looked like, read in SUB _GL: the pixels at five points of the window, and a count of
// the calls.
std::string seen;
volatile int32_t calls = 0;

} // namespace hardware_drawing_test

// SUB _GL: the first call runs the direct tests; each call notes what the frame shows so far.
void hardware_drawing_gl() {
    using namespace hardware_drawing_test;
    seen.clear();
    for (int32 x : {10, 60, 110, 160, 210})
        seen += window_pixel(x, 20);
    if (calls == 0) {
        // The direct calls keep to the renderer's record of OpenGL's state, so it is set again before and after.
        set_render_dest(INVALID_HARDWARE_HANDLE);
        put_onto_images();
        sizes_not_powers_of_two();
        triangles_2d();
        triangles_3d();
        onto_the_window();
        screen_in_the_window();
        set_render_dest(INVALID_HARDWARE_HANDLE);
    }
    calls = calls + 1;
}

int32_t hardware_drawing_calls() { return hardware_drawing_test::calls; }

// Compares the frame the program waited for with the one it should show.
void hardware_drawing_frame(char *name, char *want) { CHECK_TEXT(name, hardware_drawing_test::seen, want); }

int32_t hardware_drawing_finish() { return libqb_test::finish("hardware_drawing"); }
