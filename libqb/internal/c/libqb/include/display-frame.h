// The software frames that display() builds from the display page and the window shows: what libqb.cpp shares
// with display() (libqb/src/display.cpp).

#pragma once

#include <cstdint>

struct display_frame_struct {
    int32_t state;
    int64_t order;
    uint32_t *bgra;
    int32_t w;
    int32_t h;
    int32_t bytes; // w*h*4
};

#define DISPLAY_FRAME_STATE__EMPTY 1
#define DISPLAY_FRAME_STATE__BUILDING 2
#define DISPLAY_FRAME_STATE__READY 3
#define DISPLAY_FRAME_STATE__DISPLAYING 4
