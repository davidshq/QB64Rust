// Tests of _MAPTRIANGLE between software images (sub__maptriangle in libqb/internal/c/libqb/src/graphics.cpp), and of
// the command it queues for a hardware image. Each picture case draws 80 triangles with corners from a fixed series of
// numbers onto one image, and compares a sum of the image's bytes. The sums were recorded on 2026-12-19 from the
// code as it was before its static variables became locals; the errors follow from the code's own rules.

#include "check.h"
#include "qb64rust-hardware-rendering.h"

#include <string>

extern int32 last_hardware_command_added;
int32 new_hardware_img(int32 x, int32 y, uint32 *pixels, int32 flags);

namespace maptriangle_test {
using namespace libqb_test;

// _MAPTRIANGLE's options as `passed` gives them.
const int32 SEAMLESS = 1, SOURCE = 2, ALL_Z = 4 + 8 + 16, DEST = 32, SMOOTH = 64;

uint32 series = 1;

// The next number of the series, from lo to hi.
int32 next(int32 lo, int32 hi) {
    series = series * 1664525u + 1013904223u;
    return lo + (int32)((series >> 8) % (uint32)(hi - lo + 1));
}

img_struct &image(int32 handle) { return img[-handle]; }

// A w by h image of a mode, its pixels from the series. In 32-bit color every alpha value comes up.
int32 patterned(int32 w, int32 h, int32 mode) {
    int32 i = func__newimage(w, h, mode, 1);
    img_struct &p = image(i);
    for (int32 n = 0; n < w * h * p.bytes_per_pixel; n++)
        p.offset[n] = (uint8)next(0, 255);
    return i;
}

// A sum of an image's bytes in which their order counts (FNV-1a).
int64_t sum(int32 handle) {
    img_struct &p = image(handle);
    uint32 s = 2166136261u;
    for (int32 n = 0; n < p.width * p.height * p.bytes_per_pixel; n++)
        s = (s ^ p.offset[n]) * 16777619u;
    return s;
}

enum where { INSIDE, OVER_THE_EDGES, TILED, FLAT, FAR_OUT };

// Draws 80 triangles from a 16 by 12 image onto a 64 by 48 one and gives the sum of the result.
int64_t drawn(int32 mode, int32 blend, where w, int32 seamless) {
    series = 1 + mode + 1000 * w;
    int32 src = patterned(16, 12, mode), dst = patterned(64, 48, mode);
    if (mode == 32)
        image(src).alpha_disabled = !blend;
    else
        image(src).transparent_color = blend ? 7 : -1;
    if (mode != 32 && blend) // a third of the source is see-through
        for (int32 n = 0; n < 16 * 12; n += 3)
            image(src).offset[n] = 7;
    for (int32 n = 0; n < 80; n++) {
        float s[6], d[6];
        for (int32 c = 0; c < 6; c++) {
            int32 sm = c & 1 ? 11 : 15, dm = c & 1 ? 47 : 63;
            s[c] = w == TILED ? next(-160, 240) / 4.0f : next(0, sm * 4) / 4.0f;
            d[c] = w == OVER_THE_EDGES || w == TILED ? next(-40, dm + 40) : w == FAR_OUT ? next(-900, 900) : next(0, dm);
        }
        if (w == FLAT) { // the first, the second, the third or every side flat, some of them off the image
            int32 side = n % 4;
            float y = next(-2, 49);
            if (side == 0 || side == 3)
                d[1] = d[3] = y;
            if (side == 1 || side == 3)
                d[3] = d[5] = y;
            if (side == 2)
                d[5] = d[1] = y;
        }
        sub__maptriangle(0, s[0], s[1], s[2], s[3], s[4], s[5], src, d[0], d[1], 0, d[2], d[3], 0, d[4], d[5], 0, dst, 0,
                         SOURCE | DEST | (seamless ? SEAMLESS : 0));
    }
    CHECK_INT("a picture case: no error", take_error(), 0);
    int64_t result = sum(dst);
    sub__freeimage(src, 1);
    sub__freeimage(dst, 1);
    return result;
}

void pictures() {
    CHECK_INT("32-bit, inside", drawn(32, 0, INSIDE, 0), 978670083);
    CHECK_INT("32-bit, over the edges", drawn(32, 0, OVER_THE_EDGES, 0), 4294124946);
    CHECK_INT("32-bit, tiled", drawn(32, 0, TILED, 0), 651875336);
    CHECK_INT("32-bit, flat", drawn(32, 0, FLAT, 0), 2058124279);
    CHECK_INT("32-bit, far out", drawn(32, 0, FAR_OUT, 0), 4250532082);
    CHECK_INT("32-bit, inside, seamless", drawn(32, 0, INSIDE, 1), 1076061705);
    CHECK_INT("32-bit, over the edges, seamless", drawn(32, 0, OVER_THE_EDGES, 1), 2971254881);
    CHECK_INT("32-bit, tiled, seamless", drawn(32, 0, TILED, 1), 4292734350);
    CHECK_INT("32-bit, flat, seamless", drawn(32, 0, FLAT, 1), 3921037481);
    CHECK_INT("32-bit, far out, seamless", drawn(32, 0, FAR_OUT, 1), 3027245109);
    CHECK_INT("32-bit blended, inside", drawn(32, 1, INSIDE, 0), 119466538);
    CHECK_INT("32-bit blended, over the edges", drawn(32, 1, OVER_THE_EDGES, 0), 1303519414);
    CHECK_INT("32-bit blended, tiled", drawn(32, 1, TILED, 0), 1244272127);
    CHECK_INT("32-bit blended, flat", drawn(32, 1, FLAT, 0), 2998873303);
    CHECK_INT("32-bit blended, far out", drawn(32, 1, FAR_OUT, 0), 4133354080);
    CHECK_INT("32-bit blended, inside, seamless", drawn(32, 1, INSIDE, 1), 1859551189);
    CHECK_INT("32-bit blended, over the edges, seamless", drawn(32, 1, OVER_THE_EDGES, 1), 2845011995);
    CHECK_INT("32-bit blended, tiled, seamless", drawn(32, 1, TILED, 1), 997917225);
    CHECK_INT("32-bit blended, flat, seamless", drawn(32, 1, FLAT, 1), 618656420);
    CHECK_INT("32-bit blended, far out, seamless", drawn(32, 1, FAR_OUT, 1), 1045694302);
    CHECK_INT("256 colors, inside", drawn(256, 0, INSIDE, 0), 4022344607);
    CHECK_INT("256 colors, over the edges", drawn(256, 0, OVER_THE_EDGES, 0), 2104794216);
    CHECK_INT("256 colors, tiled", drawn(256, 0, TILED, 0), 2054622603);
    CHECK_INT("256 colors, flat", drawn(256, 0, FLAT, 0), 1510985397);
    CHECK_INT("256 colors, far out", drawn(256, 0, FAR_OUT, 0), 1257589186);
    CHECK_INT("256 colors, inside, seamless", drawn(256, 0, INSIDE, 1), 2313961701);
    CHECK_INT("256 colors, over the edges, seamless", drawn(256, 0, OVER_THE_EDGES, 1), 1442383151);
    CHECK_INT("256 colors, tiled, seamless", drawn(256, 0, TILED, 1), 1612825928);
    CHECK_INT("256 colors, flat, seamless", drawn(256, 0, FLAT, 1), 7184018);
    CHECK_INT("256 colors, far out, seamless", drawn(256, 0, FAR_OUT, 1), 1257589186);
    CHECK_INT("a transparent color, inside", drawn(256, 1, INSIDE, 0), 3098943310);
    CHECK_INT("a transparent color, over the edges", drawn(256, 1, OVER_THE_EDGES, 0), 2210408692);
    CHECK_INT("a transparent color, tiled", drawn(256, 1, TILED, 0), 80345239);
    CHECK_INT("a transparent color, flat", drawn(256, 1, FLAT, 0), 4115156792);
    CHECK_INT("a transparent color, far out", drawn(256, 1, FAR_OUT, 0), 1679295729);
    CHECK_INT("a transparent color, inside, seamless", drawn(256, 1, INSIDE, 1), 2505311401);
    CHECK_INT("a transparent color, over the edges, seamless", drawn(256, 1, OVER_THE_EDGES, 1), 93251368);
    CHECK_INT("a transparent color, tiled, seamless", drawn(256, 1, TILED, 1), 1849766405);
    CHECK_INT("a transparent color, flat, seamless", drawn(256, 1, FLAT, 1), 2675123654);
    CHECK_INT("a transparent color, far out, seamless", drawn(256, 1, FAR_OUT, 1), 1679295729);
}

// Draws one triangle with its six texture and six destination coordinates, and gives the error.
int32 error_of(int32 src, int32 dst, int32 passed, const float (&s)[6], const float (&d)[6]) {
    sub__maptriangle(0, s[0], s[1], s[2], s[3], s[4], s[5], src, d[0], d[1], 0, d[2], d[3], 0, d[4], d[5], 0, dst, 0, passed);
    return take_error();
}

void errors() {
    int32 src = patterned(16, 12, 32), dst = patterned(64, 48, 32), indexed = patterned(8, 8, 256), text = func__newimage(80, 25, 0, 1);
    const float s[6] = {0, 0, 15, 0, 0, 11}, d[6] = {0, 0, 63, 0, 0, 47};
    const int32 both = SOURCE | DEST;
    int64_t before = sum(dst);
    CHECK_INT("a source that is no image", error_of(-3000, dst, both, s, d), 258);
    CHECK_INT("a source past the last image", error_of(-nextimg - 5, dst, both, s, d), 258);
    CHECK_INT("a destination that is no image", error_of(src, -3000, both, s, d), 258);
    CHECK_INT("a destination past the last image", error_of(src, -nextimg - 5, both, s, d), 258);
    CHECK_INT("a text image", error_of(text, dst, both, s, d), 5);
    CHECK_INT("32-bit onto 256 colors", error_of(src, indexed, both, s, d), 5);
    CHECK_INT("a 3D triangle", error_of(src, dst, both | ALL_Z, s, d), 5);
    for (int32 n = 0; n < 6; n++)
        for (float far_out : {-20000.0f, 20000.0f}) {
            float s2[6], d2[6];
            memcpy(s2, s, sizeof(s));
            memcpy(d2, d, sizeof(d));
            s2[n] = far_out;
            CHECK_INT("a texture coordinate too far out", error_of(src, dst, both, s2, d), 5);
            d2[n] = far_out;
            CHECK_INT("a destination coordinate too far out", error_of(src, dst, both, s, d2), 5);
        }
    new_error = 5;
    sub__maptriangle(0, 0, 0, 15, 0, 0, 11, src, 0, 0, 0, 63, 0, 0, 0, 47, 0, dst, 0, both);
    take_error();
    CHECK_INT("nothing drawn after an error", sum(dst), before);

    // Without images it uses _SOURCE and _DEST; a page number names a page of the screen.
    int32 old_source = func__source(), old_dest = func__dest();
    sub__source(src);
    sub__dest(dst);
    CHECK_INT("_SOURCE and _DEST", error_of(0, 0, 0, s, d), 0);
    int64_t by_default = sum(dst);
    CHECK_INT("_SOURCE and _DEST: drawn", by_default != before, 1);
    CHECK_INT("the same images named", error_of(src, dst, both, s, d), 0);
    CHECK_INT("_SOURCE again: an error from the text screen", error_of(0, 0, SOURCE, s, d), 5);
    CHECK_INT("_DEST 0: an error from the text screen", error_of(0, 0, DEST, s, d), 5);
    sub__source(old_source);
    sub__dest(old_dest);
    for (int32 i : {src, dst, indexed, text})
        sub__freeimage(i, 1);
}

// The command _MAPTRIANGLE queues for a hardware image, as text.
std::string queued(int32 cull, int32 src, int32 dst, int32 smooth, int32 passed) {
    int32 was = last_hardware_command_added;
    sub__maptriangle(cull, 1, 2, 3, 4, 5, 6, src, 7, 8, 9, 10, 11, 12, 13, 14, 15, dst, smooth, passed);
    if (int32 e = take_error())
        return "error " + std::to_string(e);
    if (last_hardware_command_added == was)
        return "none";
    auto c = (hardware_graphics_command_struct *)list_get(hardware_graphics_command_handles, last_hardware_command_added);
    auto n = [](float v) { return std::to_string((int32)v) + " "; };
    std::string s = "command " + n(c->command) + "from " + n(c->src_x1) + n(c->src_y1) + n(c->src_x2) + n(c->src_y2) + n(c->src_x3) + n(c->src_y3) + "to " +
                    n(c->dst_x1) + n(c->dst_y1) + n(c->dst_x2) + n(c->dst_y2) + n(c->dst_x3) + n(c->dst_y3);
    if (passed & ALL_Z)
        s += "z " + n(c->dst_z1) + n(c->dst_z2) + n(c->dst_z3) + "cull " + n(c->cull_mode) + "depth " + n(c->depthbuffer_mode);
    return s + "dst " + n(c->dst_img > 0 ? 1 : c->dst_img) + "smooth " + n(c->smooth) + "alpha " + std::to_string(c->use_alpha);
}

void hardware() {
    uint32 p[4] = {};
    int32 flags = NEW_HARDWARE_IMG__BUFFER_CONTENT | NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER;
    int32 a = new_hardware_img(2, 2, p, flags), b = new_hardware_img(2, 2, p, flags);
    int32 src = a + HARDWARE_IMG_HANDLE_OFFSET, dst = b + HARDWARE_IMG_HANDLE_OFFSET;
    auto image_a = (hardware_img_struct *)list_get(hardware_img_handles, a);
    auto image_b = (hardware_img_struct *)list_get(hardware_img_handles, b);
    const int32 both = SOURCE | DEST;
    CHECK_TEXT("2D onto the window", queued(0, src, 0, 0, SOURCE), "command 4 from 1 2 3 4 5 6 to 7 8 10 11 13 14 dst 0 smooth 0 alpha 1");
    CHECK_TEXT("2D onto layer 1", queued(0, src, 1, 2, both | SMOOTH), "command 4 from 1 2 3 4 5 6 to 7 8 10 11 13 14 dst -1 smooth 2 alpha 1");
    CHECK_TEXT("2D onto an image", queued(0, src, dst, 0, both), "command 4 from 1 2 3 4 5 6 to 7 8 10 11 13 14 dst 1 smooth 0 alpha 1");
    sub__depthbuffer(2, 1, 1);
    CHECK_TEXT("3D onto the window", queued(0, src, 0, 0, SOURCE | ALL_Z),
               "command 5 from 1 2 3 4 5 6 to 7 8 10 11 13 14 z 9 12 15 cull 0 depth 1 dst 0 smooth 0 alpha 1");
    CHECK_TEXT("3D onto layer 1", queued(1, src, 1, 0, both | ALL_Z),
               "command 5 from 1 2 3 4 5 6 to 7 8 10 11 13 14 z 9 12 15 cull 1 depth 0 dst -1 smooth 0 alpha 1");
    sub__depthbuffer(1, 1, 1);
    image_b->depthbuffer_mode = DEPTHBUFFER_MODE__LOCKED;
    image_b->alpha_disabled = 1;
    CHECK_TEXT("3D onto an image", queued(2, src, dst, 0, both | ALL_Z),
               "command 5 from 1 2 3 4 5 6 to 7 8 10 11 13 14 z 9 12 15 cull 2 depth 2 dst 1 smooth 0 alpha 0");
    image_a->alpha_disabled = 1;
    CHECK_TEXT("a source without alpha", queued(0, src, 0, 0, SOURCE), "command 4 from 1 2 3 4 5 6 to 7 8 10 11 13 14 dst 0 smooth 0 alpha 0");
    CHECK_TEXT("_SEAMLESS in 2D", queued(0, src, 0, 0, SOURCE | SEAMLESS), "error 5");
    CHECK_TEXT("onto page 2", queued(0, src, 2, 0, both), "error 5");
    CHECK_TEXT("onto a software image", queued(0, src, -2, 0, both), "error 258");
}

} // namespace maptriangle_test

int32_t maptriangle_tests() {
    maptriangle_test::pictures();
    maptriangle_test::errors();
    maptriangle_test::hardware();
    return libqb_test::finish("maptriangle");
}
