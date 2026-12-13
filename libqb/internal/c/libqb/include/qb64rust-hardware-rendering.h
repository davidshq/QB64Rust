// What the hardware renderer (libqb/src/hardware-rendering.cpp) shares with libqb.cpp: state libqb.cpp defines and
// the renderer reads or sets. Both include it, so the compiler checks that the two agree (QB64Rust, OpenSpec change
// libqb-flags-out).

#pragma once

#include "display-frame.h"
#include "graphics.h"
#include "qblist.h"

#include <atomic>
#include <cstdint>

// The software frames display() builds, and which of them the renderer last drew with the hardware images.
extern display_frame_struct display_frame[3];
extern int64_t last_rendered_hardware_display_frame_order;
extern int64_t last_hardware_display_frame_order;

// The hardware images and the queue of hardware commands.
extern RENDER_STATE_GLOBAL render_state;
extern RENDER_STATE_DEST dest_render_state0;
extern list *hardware_img_handles;
extern list *hardware_graphics_command_handles;
extern int32_t first_hardware_command;
extern int32_t last_hardware_command_rendered;
extern int32_t next_hardware_command_to_remove;
extern int32_t HARDWARE_IMG_HANDLE_OFFSET;
extern int32_t framebufferobjects_supported;
extern int32_t requestedKeyboardOverlayImage;
// Defined by the renderer below their first callers.
void set_render_source(int32_t new_handle);
void set_render_dest(int32_t new_handle);

// Where the software screen goes in the window, which the renderer works out each frame.
extern int32_t environment_2d__screen_width;
extern int32_t environment_2d__screen_height;
extern int32_t environment_2d__screen_x1;
extern int32_t environment_2d__screen_y1;
extern int32_t environment_2d__screen_x2;
extern int32_t environment_2d__screen_y2;
extern int32_t environment_2d__screen_scaled_width;
extern int32_t environment_2d__screen_scaled_height;
extern float environment_2d__screen_x_scale;
extern float environment_2d__screen_y_scale;
extern int32_t environment_2d__screen_smooth;
extern int32_t environment_2d__letterbox;

// _LIMIT's frame rate for the idle function, and SUB _GL's state.
extern double max_fps;
extern int32_t sub_gl_called;
extern int32_t dont_call_sub_gl;

// The display lock between the program's thread and the window's thread, which SUB _GL runs under.
extern int64_t display_lock_request;
extern int64_t display_lock_confirmed;
extern int64_t display_lock_released;
extern std::atomic<int32_t> display_lock_modal_count;

// The program's end, set from either thread.
extern std::atomic<uint8_t> close_program;
extern std::atomic<uint8_t> suspend_program;
extern std::atomic<uint8_t> stop_program;
