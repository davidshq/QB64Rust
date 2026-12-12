#include "common.h"

#ifdef QB64_WINDOWS
#    include <fcntl.h>
#    include <shellapi.h>
#endif

#ifdef QB64_MACOSX
#    include <ApplicationServices/ApplicationServices.h>

#    include <mach-o/dyld.h> //required for _NSGetExecutablePath
#endif

#include "audio.h"
#include "bitops.h"
#include "cmem.h"
#include "command.h"
#include "completion.h"
#include "compression.h"
#include "console.h"
#include "datetime.h"
#include "display-frame.h"
#include "encoding.h"
#include "error_handle.h"
#include "event.h"
#include "extended_math.h"
#include "file-fields.h"
#include "filepath.h"
#include "filesystem.h"
#include "font.h"
#include "game_controller.h"
#include "gfs.h"
#include "glut-emu.h"
#include "graphics.h"
#include "gui.h"
#include "hashing.h"
#include "image.h"
#include "key-events.h"
#include "keyboard.h"
#include "logging.h"
#include "main-thread.h"
#include "memblock.h"
#include "mouse.h"
#include "mutex.h"
#include "printer.h"
#include "qb_http.h"
#include "qblist.h"
#include "qbs.h"
#include "rounding.h"
#include "shell.h"
#include "thread.h"
#include "window.h"

#include <algorithm>
#include <atomic>
#include <cmath>
#include <string>
#include <vector>

// This next block used to be in common.cpp; put here until I can find a better
// place for it (LC, 2018-01-05)

uint32 rotateLeft(uint32 word, uint32 shift) {
    return (word << shift) | (word >> (32 - shift));
}

#ifdef QB64_UNIX
#    include <libgen.h> //required for dirname()
#    include <pthread.h>
#endif

// GUI notification variables
int32 force_display_update = 0;
//...

// forward references
void set_render_source(int32 new_handle);
void set_render_dest(int32 new_handle);

int32 framebufferobjects_supported = 0;

int32 environment_2d__screen_width = 0; // the size of the software SCREEN
int32 environment_2d__screen_height = 0;
int32 environment_2d__screen_x1 = 0; // offsets of 'screen' within the window
int32 environment_2d__screen_y1 = 0;
int32 environment_2d__screen_x2 = 0;
int32 environment_2d__screen_y2 = 0;
int32 environment_2d__screen_scaled_width = 640; // initial values prevent _SCALEDWIDTH/_SCALEDHEIGHT returning 0
int32 environment_2d__screen_scaled_height = 400;
float environment_2d__screen_x_scale = 1.0f;
float environment_2d__screen_y_scale = 1.0f;
int32 environment_2d__screen_smooth = 0; // 1(LINEAR) or 0(NEAREST)
int32 environment_2d__letterbox = 0;     // 1=vertical black stripes required, 2=horizontal black stripes required

double max_fps = 60; // 60 is the default
int32 auto_fps = 0;  // set to 1 to make QB64 auto-adjust fps based on load

int32 sub_gl_called = 0;
int32 dont_call_sub_gl = 0;

display_frame_struct display_frame[3];
int64 display_frame_order_next = 1;

// when a new software frame is not required by display(), hardware content may exist,
// and if it does then this variable is used to determine to highest order index to render
int64 last_rendered_hardware_display_frame_order = 0;
int64 last_hardware_display_frame_order = 0;

// The special handles and their streams, which the network code (libqb/src/network.cpp) shares.
#include "connections.h"

list *special_handles = NULL;
list *stream_handles = NULL;

void stream_free(stream_struct *st) {
    if (st->in_limit)
        free(st->in);
    list_remove(stream_handles, list_get_index(stream_handles, st));
}

RENDER_STATE_GLOBAL render_state;
RENDER_STATE_DEST dest_render_state0;

list *hardware_img_handles = NULL;

int32 first_hardware_command = 0;          // only set once
int32 last_hardware_command_added = 0;     // 0 if none exist
int32 last_hardware_command_rendered = 0;  // 0 if all have been processed
int32 next_hardware_command_to_remove = 0; // 0 if all have been processed

list *hardware_graphics_command_handles = NULL;

int32 SOFTWARE_IMG_HANDLE_MIN = -8388608;
int32 HARDWARE_IMG_HANDLE_OFFSET = -16777216; // added to all hardware image handles to avoid collision
// the lowest integer value a single precision number can exactly represent,
// because users put handles in SINGLEs

// Common
int32 requestedKeyboardOverlayImage = 0;

#ifndef QB64_GUI // begin stubs

// STUB: simulate generating a hardware surface
int32 new_hardware_img(int32 x, int32 y, uint32 *pixels, int32 flags) {
    // create hardware img
    int32 handle;
    hardware_img_struct *hardware_img;
    handle = list_add(hardware_img_handles);
    hardware_img = (hardware_img_struct *)list_get(hardware_img_handles, handle);
    hardware_img->w = x;
    hardware_img->h = y;
    hardware_img->dest_context_handle = 0;
    hardware_img->depthbuffer_handle = 0;
    hardware_img->pending_commands = 0;
    hardware_img->remove = 0;
    hardware_img->alpha_disabled = 0;
    hardware_img->depthbuffer_mode = DEPTHBUFFER_MODE__ON;
    hardware_img->valid = 1;
    hardware_img->source_state.PO2_fix = PO2_FIX__OFF;
    hardware_img->source_state.texture_wrap = TEXTURE_WRAP_MODE__UNKNOWN;
    hardware_img->source_state.smooth_stretched = SMOOTH_MODE__UNKNOWN;
    hardware_img->source_state.smooth_shrunk = SMOOTH_MODE__UNKNOWN;
    if (flags & NEW_HARDWARE_IMG__BUFFER_CONTENT) {
        hardware_img->texture_handle = 0;
        if (flags & NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER) {
            hardware_img->software_pixel_buffer = NULL;
        } else {
            free(pixels); // the buffer was meant to be consumed, so we just
                          // free it immediately
            hardware_img->software_pixel_buffer = NULL;
        }
    }
    return handle;
}

#else // end stubs

int32 force_NPO2_fix = 0; // This should only be set to 1 for debugging QB64

uint32 *NPO2_buffer = (uint32 *)malloc(4);
int32 NPO2_buffer_size_in_pixels = 1;

uint32 *NPO2_texture_generate(int32 *px, int32 *py, uint32 *pixels) {
    auto ox = *px;
    auto oy = *py;

    // assume not negative & not 0
    int32_t nx = Math_RoundUpToPowerOf2(uint32_t(ox));
    int32_t ny = Math_RoundUpToPowerOf2(uint32_t(oy));

    if (nx == ox && ny == oy) {
        // no action required
        return pixels;
    }

    int32 size_in_pixels = nx * ny;
    if (size_in_pixels > NPO2_buffer_size_in_pixels) {
        NPO2_buffer = (uint32 *)realloc(NPO2_buffer, size_in_pixels * 4);
        NPO2_buffer_size_in_pixels = size_in_pixels;
    }

    // copy source NPO2 rectangle into destination PO2 rectangle
    if (nx == ox) { // can copy as a single block
        memcpy(NPO2_buffer, pixels, ox * oy * 4);
    } else {
        uint32 *dst_pixel_offset = NPO2_buffer;
        uint32 *src_pixel_offset = pixels;
        while (oy--) {
            memcpy(dst_pixel_offset, src_pixel_offset, ox * 4);
            dst_pixel_offset += nx;
            src_pixel_offset += ox;
        }
        oy = *py;
    }

    // tidy edges - extend the right-most column and bottom-most row to avoid
    // pixel/color bleeding rhs column
    if (ox != nx) {
        for (int y = 0; y < oy; y++) {
            NPO2_buffer[ox + nx * y] = NPO2_buffer[ox + nx * y - 1];
        }
    }
    // bottom row + 1 pixel for corner
    if (oy != ny) {
        for (int x = 0; x < (ox + 1); x++) {
            NPO2_buffer[nx * oy + x] = NPO2_buffer[nx * oy + x - nx];
        }
    }

    *px = nx;
    *py = ny;

    return NPO2_buffer;
}

int32 new_texture_handle() {
    GLuint texture = 0;
    glGenTextures(1, &texture);
    return (int32)texture;
}

int32 new_hardware_img(int32 x, int32 y, uint32 *pixels, int32 flags) {
    // note: non power-of-2 dimensioned textures are supported on modern 3D
    // cards and
    //      even on some older cards, as long as mip-mapping is not being used
    //      therefore, no attempt is made to convert the non-power-of-2 SCREEN
    //      sizes via software to avoid the performance hit this would incur
    // create hardware img
    int32 handle;
    hardware_img_struct *hardware_img;
    handle = list_add(hardware_img_handles);
    hardware_img = (hardware_img_struct *)list_get(hardware_img_handles, handle);
    hardware_img->w = x;
    hardware_img->h = y;
    hardware_img->dest_context_handle = 0;
    hardware_img->depthbuffer_handle = 0;
    hardware_img->pending_commands = 0;
    hardware_img->remove = 0;
    hardware_img->alpha_disabled = 0;
    hardware_img->depthbuffer_mode = DEPTHBUFFER_MODE__ON;
    hardware_img->valid = 1;
    hardware_img->source_state.PO2_fix = PO2_FIX__OFF;
    hardware_img->source_state.texture_wrap = TEXTURE_WRAP_MODE__UNKNOWN;
    hardware_img->source_state.smooth_stretched = SMOOTH_MODE__UNKNOWN;
    hardware_img->source_state.smooth_shrunk = SMOOTH_MODE__UNKNOWN;

    if (flags & NEW_HARDWARE_IMG__BUFFER_CONTENT) {
        hardware_img->texture_handle = 0;
        if (flags & NEW_HARDWARE_IMG__DUPLICATE_PROVIDED_BUFFER) {
            hardware_img->software_pixel_buffer = (uint32 *)malloc(x * y * 4);
            memcpy(hardware_img->software_pixel_buffer, pixels, x * y * 4);
        } else {
            hardware_img->software_pixel_buffer = pixels;
        }
    } else {
        hardware_img->software_pixel_buffer = NULL;
        hardware_img->texture_handle = new_texture_handle();
        glBindTexture(GL_TEXTURE_2D, hardware_img->texture_handle);
        // non-power of 2 dimensions fallback support
        static int glerrorcode;
        glerrorcode = glGetError(); // clear any previous errors
        if (force_NPO2_fix == 0)
            glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, x, y, 0, GL_BGRA, GL_UNSIGNED_BYTE, pixels);
        glerrorcode = glGetError();
        if (glerrorcode != 0 || force_NPO2_fix == 1) {
            int32 nx = x, ny = y;
            uint32 *npixels = NPO2_texture_generate(&nx, &ny, pixels);
            glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, nx, ny, 0, GL_BGRA, GL_UNSIGNED_BYTE, npixels);
            hardware_img->source_state.PO2_fix = PO2_FIX__EXPANDED;
            hardware_img->PO2_w = nx;
            hardware_img->PO2_h = ny;
            glerrorcode = glGetError();
            if (glerrorcode) {
                gluBuild2DMipmaps(GL_TEXTURE_2D, GL_RGBA, x, y, GL_BGRA, GL_UNSIGNED_BYTE, pixels);
                glerrorcode = glGetError();
                if (glerrorcode) {
                    gui_alert("gluBuild2DMipmaps failed: %i", glerrorcode);
                }
                hardware_img->source_state.PO2_fix = PO2_FIX__MIPMAPPED;
                hardware_img->PO2_w = x;
                hardware_img->PO2_h = y;
            }
        }
        set_render_source(INVALID_HARDWARE_HANDLE);
    }
    return handle;
}

void hardware_img_buffer_to_texture(int32 handle) {
    static hardware_img_struct *hardware_img;
    hardware_img = (hardware_img_struct *)list_get(hardware_img_handles, handle);
    if (hardware_img->texture_handle == 0) {
        hardware_img->texture_handle = new_texture_handle();
        glBindTexture(GL_TEXTURE_2D, hardware_img->texture_handle);
        // non-power of 2 dimensions fallback support
        static int glerrorcode;
        glerrorcode = glGetError(); // clear any previous errors
        if (force_NPO2_fix == 0)
            glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, hardware_img->w, hardware_img->h, 0, GL_BGRA, GL_UNSIGNED_BYTE, hardware_img->software_pixel_buffer);
        glerrorcode = glGetError();
        if (glerrorcode != 0 || force_NPO2_fix == 1) {
            hardware_img->source_state.PO2_fix = PO2_FIX__EXPANDED;
            int32 x = hardware_img->w;
            int32 y = hardware_img->h;
            uint32 *pixels = NPO2_texture_generate(&x, &y, hardware_img->software_pixel_buffer);
            hardware_img->PO2_w = x;
            hardware_img->PO2_h = y;
            glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, x, y, 0, GL_BGRA, GL_UNSIGNED_BYTE, pixels);
            glerrorcode = glGetError();
            if (glerrorcode) {
                gluBuild2DMipmaps(GL_TEXTURE_2D, GL_RGBA, hardware_img->w, hardware_img->h, GL_BGRA, GL_UNSIGNED_BYTE, hardware_img->software_pixel_buffer);
                glerrorcode = glGetError();
                if (glerrorcode) {
                    gui_alert("gluBuild2DMipmaps failed: %i", glerrorcode);
                }
                hardware_img->source_state.PO2_fix = PO2_FIX__MIPMAPPED;
                hardware_img->PO2_w = hardware_img->w;
                hardware_img->PO2_h = hardware_img->h;
            }
        }
        free(hardware_img->software_pixel_buffer);
        hardware_img->software_pixel_buffer = NULL; // 2015 critical bug fix
        set_render_source(INVALID_HARDWARE_HANDLE);
    }
}

void hardware_img_requires_depthbuffer(hardware_img_struct *hardware_img) {
    if (hardware_img->depthbuffer_handle == 0) {
        // inspiration...
        // http://www.opengl.org/wiki/Framebuffer_Object_Examples#Color_texture.2C_Depth_texture
        static GLuint depth_tex;
        glGenTextures(1, &depth_tex);
        glBindTexture(GL_TEXTURE_2D, depth_tex);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
        glTexParameteri(GL_TEXTURE_2D, GL_DEPTH_TEXTURE_MODE, GL_INTENSITY);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_COMPARE_MODE, GL_COMPARE_R_TO_TEXTURE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_COMPARE_FUNC, GL_LEQUAL);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT24, hardware_img->w, hardware_img->h, 0, GL_DEPTH_COMPONENT, GL_UNSIGNED_BYTE, NULL);
        glFramebufferTexture2DEXT(GL_FRAMEBUFFER_EXT, GL_DEPTH_ATTACHMENT_EXT, GL_TEXTURE_2D, depth_tex, 0 /*mipmap level*/);

        // NULL means reserve texture memory, but texels are undefined
        glClear(GL_DEPTH_BUFFER_BIT);
        hardware_img->depthbuffer_handle = depth_tex;
        set_render_source(INVALID_HARDWARE_HANDLE);
    }
}

#endif

// these lock values increment
int64 display_lock_request = 0;
int64 display_lock_confirmed = 0;
int64 display_lock_released = 0;

extern std::atomic<uint8> close_program;
extern std::atomic<uint8> suspend_program;
extern std::atomic<uint8> stop_program;

#ifdef DEPENDENCY_GL
static std::atomic<int32> display_lock_modal_count{0};
#endif

void gui_modal_lock_begin() {
#ifdef DEPENDENCY_GL
    display_lock_modal_count.fetch_add(1, std::memory_order_acq_rel);

    // If the render thread is already waiting for the QB thread to acknowledge
    // a display lock, acknowledge it before entering a modal OS dialog. The
    // dialog blocks the QB thread and would otherwise prevent evnt() from doing
    // this acknowledgement.
    if (display_lock_request > display_lock_confirmed)
        display_lock_confirmed = display_lock_request;
#endif
}

void gui_modal_lock_end() {
#ifdef DEPENDENCY_GL
    if (display_lock_modal_count.load(std::memory_order_acquire) > 0)
        display_lock_modal_count.fetch_sub(1, std::memory_order_acq_rel);

    // Close any last race where the render thread requested the display lock
    // just as the modal dialog returned. A dialog opened from SUB _GL already
    // runs on the GLUT thread, so it must not wait for the lock that the same
    // thread can release only after SUB _GL returns.
    if (display_lock_request > display_lock_confirmed)
        display_lock_confirmed = display_lock_request;

    if (!libqb_is_glut_thread()) {
        while ((display_lock_released < display_lock_confirmed) && (!close_program) && (!suspend_program) && (!stop_program))
            Sleep(1);
    }
#endif
}

// note: only to be used by user functions, not internal functions
hardware_img_struct *get_hardware_img(int32 handle) {
    hardware_img_struct *img;
    if (handle < HARDWARE_IMG_HANDLE_OFFSET || handle >= SOFTWARE_IMG_HANDLE_MIN)
        return NULL;
    img = (hardware_img_struct *)list_get(hardware_img_handles, handle - HARDWARE_IMG_HANDLE_OFFSET);
    if (img == NULL)
        return NULL;
    if (!img->valid)
        return NULL;
    return img;
}

int32 get_hardware_img_index(int32 handle) {
    return handle - HARDWARE_IMG_HANDLE_OFFSET;
}

// clang-format off
/// @brief Code page 437 to UTF16 LUT. This is not static because it is shared by other translation units
uint16_t codepage437_to_unicode16[] = {
    0x0000, 0x263A, 0x263B, 0x2665, 0x2666, 0x2663, 0x2660, 0x2022, 0x25D8, 0x25CB, 0x25D9, 0x2642, 0x2640, 0x266A, 0x266B, 0x263C,
    0x25BA, 0x25C4, 0x2195, 0x203C, 0x00B6, 0x00A7, 0x25AC, 0x21A8, 0x2191, 0x2193, 0x2192, 0x2190, 0x221F, 0x2194, 0x25B2, 0x25BC,
    0x0020, 0x0021, 0x0022, 0x0023, 0x0024, 0x0025, 0x0026, 0x0027, 0x0028, 0x0029, 0x002A, 0x002B, 0x002C, 0x002D, 0x002E, 0x002F,
    0x0030, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036, 0x0037, 0x0038, 0x0039, 0x003A, 0x003B, 0x003C, 0x003D, 0x003E, 0x003F,
    0x0040, 0x0041, 0x0042, 0x0043, 0x0044, 0x0045, 0x0046, 0x0047, 0x0048, 0x0049, 0x004A, 0x004B, 0x004C, 0x004D, 0x004E, 0x004F,
    0x0050, 0x0051, 0x0052, 0x0053, 0x0054, 0x0055, 0x0056, 0x0057, 0x0058, 0x0059, 0x005A, 0x005B, 0x005C, 0x005D, 0x005E, 0x005F,
    0x0060, 0x0061, 0x0062, 0x0063, 0x0064, 0x0065, 0x0066, 0x0067, 0x0068, 0x0069, 0x006A, 0x006B, 0x006C, 0x006D, 0x006E, 0x006F,
    0x0070, 0x0071, 0x0072, 0x0073, 0x0074, 0x0075, 0x0076, 0x0077, 0x0078, 0x0079, 0x007A, 0x007B, 0x007C, 0x007D, 0x007E, 0x2302,
    0x00C7, 0x00FC, 0x00E9, 0x00E2, 0x00E4, 0x00E0, 0x00E5, 0x00E7, 0x00EA, 0x00EB, 0x00E8, 0x00EF, 0x00EE, 0x00EC, 0x00C4, 0x00C5,
    0x00C9, 0x00E6, 0x00C6, 0x00F4, 0x00F6, 0x00F2, 0x00FB, 0x00F9, 0x00FF, 0x00D6, 0x00DC, 0x00A2, 0x00A3, 0x00A5, 0x20A7, 0x0192,
    0x00E1, 0x00ED, 0x00F3, 0x00FA, 0x00F1, 0x00D1, 0x00AA, 0x00BA, 0x00BF, 0x2310, 0x00AC, 0x00BD, 0x00BC, 0x00A1, 0x00AB, 0x00BB,
    0x2591, 0x2592, 0x2593, 0x2502, 0x2524, 0x2561, 0x2562, 0x2556, 0x2555, 0x2563, 0x2551, 0x2557, 0x255D, 0x255C, 0x255B, 0x2510,
    0x2514, 0x2534, 0x252C, 0x251C, 0x2500, 0x253C, 0x255E, 0x255F, 0x255A, 0x2554, 0x2569, 0x2566, 0x2560, 0x2550, 0x256C, 0x2567,
    0x2568, 0x2564, 0x2565, 0x2559, 0x2558, 0x2552, 0x2553, 0x256B, 0x256A, 0x2518, 0x250C, 0x2588, 0x2584, 0x258C, 0x2590, 0x2580,
    0x03B1, 0x00DF, 0x0393, 0x03C0, 0x03A3, 0x03C3, 0x00B5, 0x03C4, 0x03A6, 0x0398, 0x03A9, 0x03B4, 0x221E, 0x03C6, 0x03B5, 0x2229,
    0x2261, 0x00B1, 0x2265, 0x2264, 0x2320, 0x2321, 0x00F7, 0x2248, 0x00B0, 0x2219, 0x00B7, 0x221A, 0x207F, 0x00B2, 0x25A0, 0x00A0
};
// clang-format on

/* Restricted Functionality: (Security focused approach, does not include restricting sound etc)

    Block while compiling: (ONLY things that cannot be caught at runtime)
    - $CHECKING:OFF [X]
    - _MEM(x,y) [X]
    - DECLARE LIBRARY [X]

    Block at runtime:
    - paths [fixdir]
    - MKDIR [sub_mkdir]
    - SHELL(subs/functions)
    [func__shellhide,
    func__shell,
    sub_shell,
    sub_shell2,
    sub_shell3,
    sub_shell4]
    - RUN "filename" [sub_run]
    - CHAIN [sub_chain]
    - SCREENPRINT [sub__screenprint]
    - SCREENCLICK [sub__screenclick]
    - SCREENIMAGE (returns a blank 1024x768 image)[func__screenimage]
    - ENVIRON [func_environ(num&str), sub_environ]

    Reference notes:
    - KILL calls fixdir()

    Ports:
    - Client connections are unrestricted
    - Host ports values are either 1 or 2, but the default is port 1 for out of range values

*/

int64 device_event_index = 0;

std::atomic<int32> lock_mainloop = 0; // 0=unlocked, 1=lock requested, 2=locked

int32 lpos = 1;
int32 width_lprint = 80;

// forward refs
std::atomic<int32> autodisplay = 1;
void key_update();
int32 key_display_state = 0;
int32 key_display = 0;
int32 key_display_redraw = 0;

extern ontimer_struct *ontimer;
extern onkey_struct *onkey;
extern int32 onkey_inprogress;

extern int32 screen_hide_startup;
extern int32 asserts;
extern int32 vwatch;
//...

int64 exit_code = 0;

int32 console_child = 0; // set if console is only being used by this program
int32 console_image = -1;
int32 screen_hide = 0;

int32 convert_unicode(int32 src_fmt, void *src_buf, int32 src_size, int32 dest_fmt, void *dest_buf) {
    /*
        important: to ensure enough space is available for the conversion, dest_buf must be at least src_size*4+4 in length
        returns: the number of bytes written to dest_buf
        fmt values:
        1=ASCII(CP437)
        8=UTF8
        16=UTF16
        32=UTF32
    */

    static int32 dest_size;
    dest_size = 0;

    // setup source
    uint8 *src_uint8p = NULL;
    if (src_fmt == 1) {
        src_uint8p = (uint8 *)src_buf;
    }
    uint16 *src_uint16p = NULL;
    if (src_fmt == 16) {
        src_uint16p = (uint16 *)src_buf;
        src_size = src_size - (src_size & 1); // cull trailing bytes
    }
    uint32 *src_uint32p = NULL;
    if (src_fmt == 32) {
        src_uint32p = (uint32 *)src_buf;
        src_size = src_size - (src_size & 3); // cull trailing bytes
    }

    // setup dest
    uint16 *dest_uint16p = NULL;
    if (dest_fmt == 16) {
        dest_uint16p = (uint16 *)dest_buf;
    }
    uint32 *dest_uint32p = NULL;
    if (dest_fmt == 32) {
        dest_uint32p = (uint32 *)dest_buf;
    }

    uint32 x; // scalar

    while (src_size) {

        // convert src to scalar UNICODE value 'x'

        if (src_fmt == 1) { // CP437
            x = *src_uint8p++;
            src_size--;
            x = codepage437_to_unicode16[x];
        }
        if (src_fmt == 16) { // UTF16
            src_size -= 2;
            x = *src_uint16p++;
            // note: does not handle surrogate pairs yet
        }
        if (src_fmt == 32) { // UTF32
            src_size -= 4;
            x = *src_uint32p++;
        }

        // convert scalar UNICODE value 'x' to dest

        if (dest_fmt == 16) { // UTF16
            *dest_uint16p++ = x;
            dest_size += 2;
            // note: does not handle surrogate pairs yet
        }
        if (dest_fmt == 32) { // UTF32
            *dest_uint32p++ = x;
            dest_size += 4;
        }

    } // loop

    // add NULL terminator (does not change the size in bytes returned)
    if (dest_fmt == 16)
        *dest_uint16p = 0;
    if (dest_fmt == 32)
        *dest_uint32p = 0;

    return dest_size;
}

int32 lastfont = 48;
int32 *font = (int32 *)calloc(4 * (48 + 1), 1); // NULL=unused index
int32 *fontheight = (int32 *)calloc(4 * (48 + 1), 1);
int32 *fontwidth = (int32 *)calloc(4 * (48 + 1), 1);
int32 *fontflags = (int32 *)calloc(4 * (48 + 1), 1);

std::atomic<int32_t> exit_ok = 0;

// substitute Windows functionality
#ifndef QB64_WINDOWS
void AllocConsole() {
    return;
}

void FreeConsole() {
    return;
}
#endif

extern void QBMAIN(void *);
extern void TIMERTHREAD(void *);

extern qbs *FUNC__DECODEURL(qbs *_FUNC__DECODEURL_STRING__URL);
extern qbs *FUNC__WHATISMYIP();

int32 lprint = 0; // set to 1 during LPRINT operations
int32 lprint_image = 0;
double lprint_last = 0;    // TIMER(0.001) value at last time LPRINT was used
int32 lprint_buffered = 0; // set to 1 if content is pending to print
int32 lprint_locked = 0;   // set to 1 to deny access by QB64 program

#include "qb64rust-fonts.h"

static int32 file_qb64_pal_len = 1024;
static const uint8 file_qb64_pal[] = {
    0,   0,   0,   0, 170, 0,   0,   0, 0,   170, 0,   0, 170, 170, 0,   0, 0,   0,   170, 0, 170, 0,   170, 0, 0,   85,  170, 0, 170, 170, 170, 0,
    85,  85,  85,  0, 255, 85,  85,  0, 85,  255, 85,  0, 255, 255, 85,  0, 85,  85,  255, 0, 255, 85,  255, 0, 85,  255, 255, 0, 255, 255, 255, 0,
    0,   0,   0,   0, 20,  20,  20,  0, 32,  32,  32,  0, 45,  45,  45,  0, 57,  57,  57,  0, 69,  69,  69,  0, 81,  81,  81,  0, 97,  97,  97,  0,
    113, 113, 113, 0, 130, 130, 130, 0, 146, 146, 146, 0, 162, 162, 162, 0, 182, 182, 182, 0, 202, 202, 202, 0, 227, 227, 227, 0, 255, 255, 255, 0,
    255, 0,   0,   0, 255, 0,   65,  0, 255, 0,   125, 0, 255, 0,   190, 0, 255, 0,   255, 0, 190, 0,   255, 0, 125, 0,   255, 0, 65,  0,   255, 0,
    0,   0,   255, 0, 0,   65,  255, 0, 0,   125, 255, 0, 0,   190, 255, 0, 0,   255, 255, 0, 0,   255, 190, 0, 0,   255, 125, 0, 0,   255, 65,  0,
    0,   255, 0,   0, 65,  255, 0,   0, 125, 255, 0,   0, 190, 255, 0,   0, 255, 255, 0,   0, 255, 190, 0,   0, 255, 125, 0,   0, 255, 65,  0,   0,
    255, 125, 125, 0, 255, 125, 158, 0, 255, 125, 190, 0, 255, 125, 223, 0, 255, 125, 255, 0, 223, 125, 255, 0, 190, 125, 255, 0, 158, 125, 255, 0,
    125, 125, 255, 0, 125, 158, 255, 0, 125, 190, 255, 0, 125, 223, 255, 0, 125, 255, 255, 0, 125, 255, 223, 0, 125, 255, 190, 0, 125, 255, 158, 0,
    125, 255, 125, 0, 158, 255, 125, 0, 190, 255, 125, 0, 223, 255, 125, 0, 255, 255, 125, 0, 255, 223, 125, 0, 255, 190, 125, 0, 255, 158, 125, 0,
    255, 182, 182, 0, 255, 182, 198, 0, 255, 182, 219, 0, 255, 182, 235, 0, 255, 182, 255, 0, 235, 182, 255, 0, 219, 182, 255, 0, 198, 182, 255, 0,
    182, 182, 255, 0, 182, 198, 255, 0, 182, 219, 255, 0, 182, 235, 255, 0, 182, 255, 255, 0, 182, 255, 235, 0, 182, 255, 219, 0, 182, 255, 198, 0,
    182, 255, 182, 0, 198, 255, 182, 0, 219, 255, 182, 0, 235, 255, 182, 0, 255, 255, 182, 0, 255, 235, 182, 0, 255, 219, 182, 0, 255, 198, 182, 0,
    113, 0,   0,   0, 113, 0,   28,  0, 113, 0,   57,  0, 113, 0,   85,  0, 113, 0,   113, 0, 85,  0,   113, 0, 57,  0,   113, 0, 28,  0,   113, 0,
    0,   0,   113, 0, 0,   28,  113, 0, 0,   57,  113, 0, 0,   85,  113, 0, 0,   113, 113, 0, 0,   113, 85,  0, 0,   113, 57,  0, 0,   113, 28,  0,
    0,   113, 0,   0, 28,  113, 0,   0, 57,  113, 0,   0, 85,  113, 0,   0, 113, 113, 0,   0, 113, 85,  0,   0, 113, 57,  0,   0, 113, 28,  0,   0,
    113, 57,  57,  0, 113, 57,  69,  0, 113, 57,  85,  0, 113, 57,  97,  0, 113, 57,  113, 0, 97,  57,  113, 0, 85,  57,  113, 0, 69,  57,  113, 0,
    57,  57,  113, 0, 57,  69,  113, 0, 57,  85,  113, 0, 57,  97,  113, 0, 57,  113, 113, 0, 57,  113, 97,  0, 57,  113, 85,  0, 57,  113, 69,  0,
    57,  113, 57,  0, 69,  113, 57,  0, 85,  113, 57,  0, 97,  113, 57,  0, 113, 113, 57,  0, 113, 97,  57,  0, 113, 85,  57,  0, 113, 69,  57,  0,
    113, 81,  81,  0, 113, 81,  89,  0, 113, 81,  97,  0, 113, 81,  105, 0, 113, 81,  113, 0, 105, 81,  113, 0, 97,  81,  113, 0, 89,  81,  113, 0,
    81,  81,  113, 0, 81,  89,  113, 0, 81,  97,  113, 0, 81,  105, 113, 0, 81,  113, 113, 0, 81,  113, 105, 0, 81,  113, 97,  0, 81,  113, 89,  0,
    81,  113, 81,  0, 89,  113, 81,  0, 97,  113, 81,  0, 105, 113, 81,  0, 113, 113, 81,  0, 113, 105, 81,  0, 113, 97,  81,  0, 113, 89,  81,  0,
    65,  0,   0,   0, 65,  0,   16,  0, 65,  0,   32,  0, 65,  0,   49,  0, 65,  0,   65,  0, 49,  0,   65,  0, 32,  0,   65,  0, 16,  0,   65,  0,
    0,   0,   65,  0, 0,   16,  65,  0, 0,   32,  65,  0, 0,   49,  65,  0, 0,   65,  65,  0, 0,   65,  49,  0, 0,   65,  32,  0, 0,   65,  16,  0,
    0,   65,  0,   0, 16,  65,  0,   0, 32,  65,  0,   0, 49,  65,  0,   0, 65,  65,  0,   0, 65,  49,  0,   0, 65,  32,  0,   0, 65,  16,  0,   0,
    65,  32,  32,  0, 65,  32,  40,  0, 65,  32,  49,  0, 65,  32,  57,  0, 65,  32,  65,  0, 57,  32,  65,  0, 49,  32,  65,  0, 40,  32,  65,  0,
    32,  32,  65,  0, 32,  40,  65,  0, 32,  49,  65,  0, 32,  57,  65,  0, 32,  65,  65,  0, 32,  65,  57,  0, 32,  65,  49,  0, 32,  65,  40,  0,
    32,  65,  32,  0, 40,  65,  32,  0, 49,  65,  32,  0, 57,  65,  32,  0, 65,  65,  32,  0, 65,  57,  32,  0, 65,  49,  32,  0, 65,  40,  32,  0,
    65,  45,  45,  0, 65,  45,  49,  0, 65,  45,  53,  0, 65,  45,  61,  0, 65,  45,  65,  0, 61,  45,  65,  0, 53,  45,  65,  0, 49,  45,  65,  0,
    45,  45,  65,  0, 45,  49,  65,  0, 45,  53,  65,  0, 45,  61,  65,  0, 45,  65,  65,  0, 45,  65,  61,  0, 45,  65,  53,  0, 45,  65,  49,  0,
    45,  65,  45,  0, 49,  65,  45,  0, 53,  65,  45,  0, 61,  65,  45,  0, 65,  65,  45,  0, 65,  61,  45,  0, 65,  53,  45,  0, 65,  49,  45,  0,
    0,   0,   0,   0, 0,   0,   0,   0, 0,   0,   0,   0, 0,   0,   0,   0, 0,   0,   0,   0, 0,   0,   0,   0, 0,   0,   0,   0, 0,   0,   0,   0};

static int32 file_qb64ega_pal_len = 256;
static const uint8 file_qb64ega_pal[] = {
    0,  0,  0,  0, 170, 0,  0,  0, 0,  170, 0,  0, 170, 170, 0,  0, 0,  0,  170, 0, 170, 0,  170, 0, 0,  170, 170, 0, 170, 170, 170, 0,
    85, 0,  0,  0, 255, 0,  0,  0, 85, 170, 0,  0, 255, 170, 0,  0, 85, 0,  170, 0, 255, 0,  170, 0, 85, 170, 170, 0, 255, 170, 170, 0,
    0,  85, 0,  0, 170, 85, 0,  0, 0,  255, 0,  0, 170, 255, 0,  0, 0,  85, 170, 0, 170, 85, 170, 0, 0,  255, 170, 0, 170, 255, 170, 0,
    85, 85, 0,  0, 255, 85, 0,  0, 85, 255, 0,  0, 255, 255, 0,  0, 85, 85, 170, 0, 255, 85, 170, 0, 85, 255, 170, 0, 255, 255, 170, 0,
    0,  0,  85, 0, 170, 0,  85, 0, 0,  170, 85, 0, 170, 170, 85, 0, 0,  0,  255, 0, 170, 0,  255, 0, 0,  170, 255, 0, 170, 170, 255, 0,
    85, 0,  85, 0, 255, 0,  85, 0, 85, 170, 85, 0, 255, 170, 85, 0, 85, 0,  255, 0, 255, 0,  255, 0, 85, 170, 255, 0, 255, 170, 255, 0,
    0,  85, 85, 0, 170, 85, 85, 0, 0,  255, 85, 0, 170, 255, 85, 0, 0,  85, 255, 0, 170, 85, 255, 0, 0,  255, 255, 0, 170, 255, 255, 0,
    85, 85, 85, 0, 255, 85, 85, 0, 85, 255, 85, 0, 255, 255, 85, 0, 85, 85, 255, 0, 255, 85, 255, 0, 85, 255, 255, 0, 255, 255, 255, 0};

uint16 *unicode16_buf = (uint16 *)malloc(sizeof(uint16));
int32 unicode16_buf_size = 1;

void convert_text_to_utf16(int32 fonthandle, void *buf, int32 size) {
    // expand buffer if necessary
    if (unicode16_buf_size < (size * 4 + 4)) {
        unicode16_buf_size = size * 4 + 4;
        free(unicode16_buf);
        unicode16_buf = (uint16 *)malloc(unicode16_buf_size);
    }
    // convert text
    if ((fontflags[fonthandle] & FONT_LOAD_UNICODE) && fonthandle) { // unicode font
        if (size == 1)
            size = 4;
        convert_unicode(32, buf, size, 16, unicode16_buf);
    } else {
        convert_unicode(1, buf, size, 16, unicode16_buf);
    }
}

qbs *unknown_opcode_mess;

int32 exit_blocked = 0;
int32 exit_value = 0;
// 1=X-button
// 2=CTRL-BREAK
// 3=X-button and CTRL-BREAK

int32 width8050switch = 1; // if set, can automatically switch to WIDTH 80,50 if LOCATE'ing beyond row 26

uint32 pal[256];

int32 sub_screen_height_in_characters = -1; //-1=undefined
int32 sub_screen_width_in_characters = -1;  //-1=undefined
int32 sub_screen_font = -1;                 //-1=undefined
int32 sub_screen_keep_page0 = 0;

uint32 palette_256[256];
uint32 palette_64[64];

// QB64 2D PROTOTYPE 1.0

int32 pages = 1;
int32 *page = (int32 *)calloc(1, 4);

img_struct *img = (img_struct *)malloc(IMG_BUFFERSIZE * sizeof(img_struct));
int32 nimg = IMG_BUFFERSIZE;
int32 nextimg = 0;

uint32 *fimg = (uint32 *)malloc(IMG_BUFFERSIZE * 4); // a list to recover freed indexes
int32 nfimg = IMG_BUFFERSIZE;
int32 lastfimg = -1; //-1=no freed indexes exist

uint8 *cblend = NULL;
uint8 *ablend = NULL;
uint8 *ablend127;
uint8 *ablend128;

// The image table's functions and the pages in use (libqb/src/images.cpp).
extern uint32 display_page_index;
extern uint32 write_page_index;
extern uint32 read_page_index;
extern uint32 *display_surface_offset;
void init_blend();
void restorepalette(img_struct *im);
void pset(int32 x, int32 y, uint32 col);
uint32 newimg();
int32 freeimg(uint32 i);
void imgrevert(int32 i);
int32 imgframe(uint8 *o, int32 x, int32 y, int32 bpp);
int32 imgnew(int32 x, int32 y, int32 bpp);
void sub__font(int32 f, int32 i, int32 passed); // forward def

int32 selectfont(int32 f, img_struct *im) {
    im->font = f;
    im->cursor_x = 1;
    im->cursor_y = 1;
    im->top_row = 1;
    if (im->compatible_mode)
        im->bottom_row = im->height / fontheight[f];
    else
        im->bottom_row = im->height;
    im->bottom_row--;
    if (im->bottom_row <= 0)
        im->bottom_row = 1;
    return 1; // success
}

int32 nmodes = 0;
int32 anymode = 0;

int32 x_monitor = 0, y_monitor = 0;

int32 conversion_required = 0;
uint32 *conversion_layer = (uint32 *)malloc(8);

#define AUDIO_CHANNELS 256

#define sndqueue_lastindex 9999
uint32 sndqueue[sndqueue_lastindex + 1];
int32 sndqueue_next = 0;
int32 sndqueue_first = 0;
int32 sndqueue_wait = -1;
int32 sndqueue_played = 0;

#include "x86-emulator.h"

uint32 frame = 0;

extern uint8 cmem[1114099]; // 16*65535+65535+3 (enough for highest referencable dword in conv memory)

// The last screen drawn and the display lock.
std::atomic<int32> screen_last_valid = 0;
uint8 *screen_last = (uint8 *)malloc(1);
uint32 screen_last_size = 1;

std::atomic<int32> lock_display = 0;
std::atomic<int32> lock_display_required = 0;

// cost delay, made obsolete by managing thread priorities (consider removal)
#define cost_limit 10000
#define cost_delay 0
uint32 cost = 0;

int64 build_int64(uint32 val2, uint32 val1) {
    static int64 val;
    val = val2;
    val <<= 32;
    val |= val1;
    return val;
}

uint64 build_uint64(uint32 val2, uint32 val1) {
    static uint64 val;
    val = val2;
    val <<= 32;
    val |= val1;
    return val;
}

// nb. abbreviations are used in variable names to save typing, here are some of the expansions
// cmem=conventional memory
// qbs=qbick basic string (refers to the emulation of quick basic strings)
// sp=stack pointer
// dblock=a 64K memory block in conventional memory holding single variables and strings
extern uint8 *cmem_static_pointer;
uint8 *cmem_static_base = &cmem[0] + 1280 + 65536;
extern uint8 *cmem_dynamic_base;
//[1280][DBLOCK][STATIC-><-DYNAMIC][A000-]

extern uint32 qbs_cmem_sp; //=256;
extern uint32 cmem_sp;     //=65536;
extern uint64 *nothingvalue;

uint8 wait_needed = 1;

int32 vertical_retrace_in_progress = 0;
int32 vertical_retrace_happened = 0;

uint8 lock_subsystem = 0;

extern std::atomic<uint8> close_program; //=0;
uint8 program_wait = 0;

extern std::atomic<uint8> suspend_program;
extern std::atomic<uint8> stop_program;

int32 global_counter = 0;
extern double last_line;
void end(void);

void unlockvWatchHandle() {
    if (vwatch > 0)
        vwatch = -1;
}

int32 vWatchHandle() {
    return vwatch;
}

void sub__assert(int32 expression, qbs *assert_message, int32 passed) {
    if (asserts == 0)
        return;
    if (expression == 0) {
        if (console == 1 && passed == 1) {
            sub__echo(assert_message);
            error(315);
            return;
        }
        error(314);
    }
    return;
}

void end() {
    dont_call_sub_gl = 1;
    exit_ok |= 1;
    while (!stop_program)
        Sleep(16);
    while (1)
        Sleep(16);
}

int32 stop_program_state() {
    return stop_program;
}

// MEM_STATIC memory manager
/*
    mem_static uses a pointer called mem_static_pointer to allocate linear memory.
    It can also change mem_static_pointer back to a previous location, effectively erasing
    any memory after that point.
    Because memory cannot be guaranteed to be allocated in exactly the same location
    after realloc which QB64 requires to keep functionality of previous pointers when
    the current block of memory is full QB64 creates an entirely new block, much larger
    than the previous block (at least 2x), and "writes-off" the previous block as un-
    reclaimable memory. This tradeoff is worth the speed it recovers.
    This allocation strategy can be shown as follows: (X=1MB)
    X
    XX
    XXXX
    XXXXXXXX
    XXXXXXXXXXXXXXXX
    etc.
*/
uint32 mem_static_size;
extern uint8 *mem_static;
extern uint8 *mem_static_pointer;
extern uint8 *mem_static_limit;

uint8 *mem_static_malloc(uint32 size) {
    size += 7;
    size -= (size & 7); // align to 8 byte boundary
    if ((mem_static_pointer += size) < mem_static_limit)
        return mem_static_pointer - size;
    mem_static_size = (mem_static_size << 1) + size;
    mem_static = (uint8 *)malloc(mem_static_size);
    if (!mem_static)
        error(504);
    mem_static_pointer = mem_static + size;
    mem_static_limit = mem_static + mem_static_size;
    return mem_static_pointer - size;
}

void mem_static_restore(uint8 *restore_point) {
    if ((restore_point >= mem_static) && (restore_point <= mem_static_limit)) {
        mem_static_pointer = restore_point;
    } else {
        // if restore_point is not in the current block, use t=start of current block as a new base
        mem_static_pointer = mem_static;
    }
}

// CMEM_FAR_DYNAMIC memory manager
/*
    (uses a custom "links" based memory manager)
*/
//           &HA000    DBLOCK SIZE        DBLOCK OFFSET
//           655360 - (65536            + 1280         )=588544 links possible
// links limited to 588544/4=147136 (do not have enough links if avg. block size less than 4 bytes)
// stores blocks, not free memory, because blocks are easier to identify
// always scanned from beginning to end, so prev. pointer is unnecessary
struct cmem_dynamic_link_type {
    uint8 *offset;
    uint8 *top;
    uint32 size;
    uint32 i;
    cmem_dynamic_link_type *next;
};

cmem_dynamic_link_type cmem_dynamic_link[147136 + 1]; //+1 is added because array is used from index 1

cmem_dynamic_link_type *cmem_dynamic_link_first = NULL;
int32 cmem_dynamic_next_link = 0;
int32 cmem_dynamic_free_link = 0;
uint32 cmem_dynamic_free_list[147136];

uint8 *cmem_dynamic_malloc(uint32 size) {
    static int32 i;
    static uint8 *top;
    static cmem_dynamic_link_type *link;
    static cmem_dynamic_link_type *newlink;
    static cmem_dynamic_link_type *prev_link;
    if (size > 65536)
        error(505); //>64K
    // to avoid mismatches between offsets, all 0-byte blocks are given the special offset A000h (the top of the heap)
    if (!size)
        return (&cmem[0] + 655360); // top of heap
    // forces blocks to be multiples of 16 bytes so they align with segment boundaries
    if (size & 15)
        size = size - (size & 15) + 16;
    // is a space large enough between existing blocks available?
    //(if not, memory will be allocated at bottom of heap)
    top = &cmem[0] + 655360; // top is the base of the higher block
    prev_link = NULL;
    if ((link = cmem_dynamic_link_first)) {
    cmem_dynamic_findspace:
        if ((top - link->top) >= size) { // gpf
            // found free space
            goto cmem_dynamic_make_new_link;
        }
        prev_link = link;
        top = link->offset; // set top to the base of current block for future comparisons
        if ((link = link->next))
            goto cmem_dynamic_findspace;
    }
    // no space between existing blocks is large enough, alloc below 'top'
    if ((top - cmem_static_pointer) < size)
        error(506); // a large enough block cannot be created!
    cmem_dynamic_base = top - size;
// get a new link index
cmem_dynamic_make_new_link:
    if (cmem_dynamic_free_link) {
        i = cmem_dynamic_free_list[cmem_dynamic_free_link--];
    } else {
        i = cmem_dynamic_next_link++;
        if (i >= 147136)
            error(507); // not enough blocks
    }
    newlink = (cmem_dynamic_link_type *)&cmem_dynamic_link[i];
    // set link info
    newlink->i = i;
    newlink->offset = top - size;
    newlink->size = size;
    newlink->top = top;
    // attach below prev_link
    if (prev_link) {
        newlink->next = prev_link->next; // NULL if none
        prev_link->next = newlink;
    } else {
        newlink->next = cmem_dynamic_link_first; // NULL if none
        cmem_dynamic_link_first = newlink;
    }
    return newlink->offset;
}

void cmem_dynamic_free(uint8 *block) {
    static cmem_dynamic_link_type *link;
    static cmem_dynamic_link_type *prev_link;
    if (!cmem_dynamic_link_first)
        return;
    if (!block)
        return;
    if (block == (&cmem[0] + 655360))
        return; // to avoid mismatches between offsets, all 0-byte blocks are given the special offset A000h (the top of the heap)
    prev_link = NULL;
    link = cmem_dynamic_link_first;
check_next:
    if (link->offset == block) {
        // unlink
        if (prev_link) {
            prev_link->next = link->next;
        } else {
            cmem_dynamic_link_first = link->next;
        }
        // free link
        cmem_dynamic_free_link++;
        cmem_dynamic_free_list[cmem_dynamic_free_link] = link->i;
        // memory freed successfully!
        return;
    }
    prev_link = link;
    if ((link = link->next))
        goto check_next;
    return;
}

uint8 *defseg = &cmem[1280]; // set to base of DBLOCK

void sub_defseg(int32 segment, int32 passed) {
    if (is_error_pending())
        return;
    if (!passed) {
        defseg = &cmem[1280];
        return;
    }

    if ((segment < -65536) || (segment > 65535)) { // same range as QB checks
        error(6);
    } else {
        defseg = &cmem[0] + ((uint16)segment) * 16;
    }
}

int32 func_peek(int32 offset) {
    if ((offset < -65536) || (offset > 65535)) { // same range as QB checks
        error(6);
        return 0;
    }
    return defseg[(uint16)offset];
}

void sub_poke(int32 offset, int32 value) {
    if (is_error_pending())
        return;
    if ((offset < -65536) || (offset > 65535)) { // same range as QB checks
        error(6);
        return;
    }
    defseg[(uint16)offset] = value;
}

// gosub-return handling
extern uint32 next_return_point; //=0;
extern uint32 *return_point;     //=(uint32*)malloc(4*16384);
extern uint32 return_points;     //=16384;

void more_return_points() {
    if (return_points > 2147483647)
        error(256);
    return_points *= 2;
    return_point = (uint32 *)realloc(return_point, return_points * 4);
    if (return_point == NULL)
        error(256);
}

uint8 keyon[65536];

qbs *singlespace;

qbs *func_varptr_helper(uint8 type, uint16 offset) {
    //*creates a 3 byte string using the values given
    qbs *tqbs;
    tqbs = qbs_new(3, 1);
    tqbs->chr[0] = type;
    tqbs->chr[1] = offset & 255;
    tqbs->chr[2] = offset >> 8;
    return tqbs;
}

// QBG BLOCK
int32 qbg_mode = -1; //-1 means not initialized!
int32 qbg_text_only;
// text & graphics modes
int32 qbg_height_in_characters, qbg_width_in_characters;
int32 qbg_top_row, qbg_bottom_row;
int32 qbg_cursor_x, qbg_cursor_y;
int32 qbg_character_height, qbg_character_width;
uint32 qbg_color, qbg_background_color;
// text mode ONLY
int32 qbg_cursor_show;
int32 qbg_cursor_firstvalue, qbg_cursor_lastvalue; // these values need revision
// graphics modes ONLY
int32 qbg_width, qbg_height;
float qbg_x, qbg_y;
int32 qbg_bits_per_pixel, qbg_pixel_mask; // for monochrome modes 1b, for 16 color 1111b, for 256 color 11111111b
int32 qbg_bytes_per_pixel;
int32 qbg_clipping_or_scaling; // 1=clipping, 2=clipping and scaling
int32 qbg_view_x1, qbg_view_y1, qbg_view_x2, qbg_view_y2;
int32 qbg_view_offset_x, qbg_view_offset_y;
float qbg_scaling_x, qbg_scaling_y;
float qbg_scaling_offset_x, qbg_scaling_offset_y;
float qbg_window_x1, qbg_window_y1, qbg_window_x2, qbg_window_y2;
int32 qbg_pages;
uint32 *qbg_pageoffsets;
int32 *qbg_cursor_x_previous; // used to recover old cursor position
int32 *qbg_cursor_y_previous;
int32 qbg_active_page;
uint8 *qbg_active_page_offset;
int32 qbg_visual_page;
uint8 *qbg_visual_page_offset;
int32 qbg_color_assign[256]; // for modes with quasi palettes!
uint32 pal_mode10[2][9];

int32 lineclip_draw; // 1=draw, 0=don't draw
int32 lineclip_x1, lineclip_y1, lineclip_x2, lineclip_y2;
int32 lineclip_skippixels; // the number of pixels from x1,y1 which won't be drawn

void lineclip(int32 x1, int32 y1, int32 x2, int32 y2, int32 xmin, int32 ymin, int32 xmax, int32 ymax) {
    static double mx, my, y, x, d;
    static int32 xdis, ydis;
    lineclip_skippixels = 0;

    if (x1 >= xmin) {
        if (x1 <= xmax) {
            if (y1 >= ymin) {
                if (y1 <= ymax) { //(x1,y1) onscreen?
                    if (x1 == x2)
                        if (y1 == y2)
                            goto singlepoint; // is it a single point? (needed to avoid "division by 0" errors)
                    goto gotx1y1;
                }
            }
        }
    }

    //(x1,y1) offscreen...

    if (x1 == x2)
        if (y1 == y2) {
            lineclip_draw = 0;
            return;
        } // offscreen single point

    // ignore entirely offscreen lines requiring no further calculations
    if (x1 < xmin)
        if (x2 < xmin) {
            lineclip_draw = 0;
            return;
        }
    if (x1 > xmax)
        if (x2 > xmax) {
            lineclip_draw = 0;
            return;
        }
    if (y1 < ymin)
        if (y2 < ymin) {
            lineclip_draw = 0;
            return;
        }
    if (y1 > ymax)
        if (y2 > ymax) {
            lineclip_draw = 0;
            return;
        }

    mx = (x2 - x1) / std::fabs((double)(y2 - y1));
    my = (y2 - y1) / std::fabs((double)(x2 - x1));
    // right wall from right
    if (x1 > xmax) {
        if (mx < 0) {
            y = (double)y1 + ((double)x1 - (double)xmax) * my;
            if (y >= ymin) {
                if (y <= ymax) {
                    // double space indented values calculate pixels to skip
                    xdis = x1;
                    ydis = y1;
                    x1 = xmax;
                    y1 = qbr_float_to_long(y);
                    xdis = abs(xdis - x1);
                    ydis = abs(ydis - y1);
                    if (xdis >= ydis)
                        lineclip_skippixels = xdis;
                    else
                        lineclip_skippixels = ydis;
                    goto gotx1y1;
                }
            }
        }
    }
    // left wall from left
    if (x1 < xmin) {
        if (mx > 0) {
            y = (double)y1 + ((double)xmin - (double)x1) * my;
            if (y >= ymin) {
                if (y <= ymax) {
                    // double space indented values calculate pixels to skip
                    xdis = x1;
                    ydis = y1;
                    x1 = xmin;
                    y1 = qbr_float_to_long(y);
                    xdis = abs(xdis - x1);
                    ydis = abs(ydis - y1);

                    if (xdis >= ydis)
                        lineclip_skippixels = xdis;
                    else
                        lineclip_skippixels = ydis;
                    goto gotx1y1;
                }
            }
        }
    }
    // top wall from top
    if (y1 < ymin) {
        if (my > 0) {
            x = (double)x1 + ((double)ymin - (double)y1) * mx;
            if (x >= xmin) {
                if (x <= xmax) {
                    // double space indented values calculate pixels to skip
                    xdis = x1;
                    ydis = y1;
                    x1 = qbr_float_to_long(x);
                    y1 = ymin;
                    xdis = abs(xdis - x1);
                    ydis = abs(ydis - y1);
                    if (xdis >= ydis)
                        lineclip_skippixels = xdis;
                    else
                        lineclip_skippixels = ydis;
                    goto gotx1y1;
                }
            }
        }
    }
    // bottom wall from bottom
    if (y1 > ymax) {
        if (my < 0) {
            x = (double)x1 + ((double)y1 - (double)ymax) * mx;
            if (x >= xmin) {
                if (x <= xmax) {
                    // double space indented values calculate pixels to skip
                    xdis = x1;
                    ydis = y1;
                    x1 = qbr_float_to_long(x);
                    y1 = ymax;
                    xdis = abs(xdis - x1);
                    ydis = abs(ydis - y1);
                    if (xdis >= ydis)
                        lineclip_skippixels = xdis;
                    else
                        lineclip_skippixels = ydis;
                    goto gotx1y1;
                }
            }
        }
    }
    lineclip_draw = 0;
    return;
gotx1y1:

    if (x2 >= xmin) {
        if (x2 <= xmax) {
            if (y2 >= ymin) {
                if (y2 <= ymax) {
                    goto gotx2y2;
                }
            }
        }
    }

    mx = (x1 - x2) / std::fabs((double)(y1 - y2));
    my = (y1 - y2) / std::fabs((double)(x1 - x2));
    // right wall from right
    if (x2 > xmax) {
        if (mx < 0) {
            y = (double)y2 + ((double)x2 - (double)xmax) * my;
            if (y >= ymin) {
                if (y <= ymax) {
                    x2 = xmax;
                    y2 = qbr_float_to_long(y);
                    goto gotx2y2;
                }
            }
        }
    }
    // left wall from left
    if (x2 < xmin) {
        if (mx > 0) {
            y = (double)y2 + ((double)xmin - (double)x2) * my;
            if (y >= ymin) {
                if (y <= ymax) {
                    x2 = xmin;
                    y2 = qbr_float_to_long(y);
                    goto gotx2y2;
                }
            }
        }
    }
    // top wall from top
    if (y2 < ymin) {
        if (my > 0) {
            x = (double)x2 + ((double)ymin - (double)y2) * mx;
            if (x >= xmin) {
                if (x <= xmax) {
                    x2 = qbr_float_to_long(x);
                    y2 = ymin;
                    goto gotx2y2;
                }
            }
        }
    }
    // bottom wall from bottom
    if (y2 > ymax) {
        if (my < 0) {
            x = (double)x2 + ((double)y2 - (double)ymax) * mx;
            if (x >= xmin) {
                if (x <= xmax) {
                    x2 = qbr_float_to_long(x);
                    y2 = ymax;
                    goto gotx2y2;
                }
            }
        }
    }
    lineclip_draw = 0;
    return;
gotx2y2:
singlepoint:
    lineclip_draw = 1;
    lineclip_x1 = x1;
    lineclip_y1 = y1;
    lineclip_x2 = x2;
    lineclip_y2 = y2;

    return;
}

// The screen statements (libqb/src/screen.cpp).
void qbg_palette(uint32 attribute, uint32 col, int32 passed);
void qbg_sub_color(uint32 col1, uint32 col2, uint32 bordercolor, int32 i, int32 passed);
void qbg_screen(int32 mode, int32 color_switch, int32 active_page, int32 visual_page, int32 refresh, int32 passed);
void sub_pcopy(int32 src, int32 dst);
void qbsub_width(int32 option, int32 value1, int32 value2, int32 value3, int32 value4, int32 passed);

// The drawing statements and functions (libqb/src/drawing.cpp).
void pset_and_clip(int32 x, int32 y, uint32 col);
void qb32_boxfill(float x1f, float y1f, float x2f, float y2f, uint32 col);
void fast_boxfill(int32 x1, int32 y1, int32 x2, int32 y2, uint32 col);
void fast_line(int32 x1, int32 y1, int32 x2, int32 y2, uint32 col);
void qb32_line(float x1f, float y1f, float x2f, float y2f, uint32 col, uint32 style);
void sub_line(float x1, float y1, float x2, float y2, uint32 col, int32 bf, uint32 style, int32 passed);
void sub_paint(float x, float y, uint32 fillcol, uint32 bordercol, qbs *backgroundstr, int32 passed);
void sub_paint(float x, float y, qbs *fillstr, uint32 bordercol, qbs *backgroundstr, int32 passed);
void sub_circle(double x, double y, double r, uint32 col, double start, double end, double aspect, int32 passed);
uint32 point(int32 x, int32 y);
double func_point(float x, float y, int32 passed);
void sub_pset(float x, float y, uint32 col, int32 passed);
void sub_preset(float x, float y, uint32 col, int32 passed);

// Text output (libqb/src/text-output.cpp).
void newline();
void tab();
void qbs_lprint(qbs *str, int32 finish_on_new_line);
extern int32 no_control_characters;
void qbg_sub_view_print(int32_t topline, int32_t bottomline, int32_t passed);
void qbg_sub_window(float x1, float y1, float x2, float y2, int32_t passed);
void sub_cls(int32_t method, uint32_t use_color, int32_t passed);
void qbg_sub_locate(int32 row, int32 column, int32 cursor, int32 start, int32 stop, int32 passed);
extern uint64 hexoct2uint64_value;

// INPUT (libqb/src/input.cpp), and the lists of its variables (qbx.cpp).
void qbs_input(int32 numvariables, uint8 newline);
extern void *qbs_input_variableoffsets[257];
extern int32 qbs_input_variabletypes[257];

int32 unsupported_port_accessed = 0;

int32 H3C7_palette_register_read_index = 0;
int32 H3C8_palette_register_index = 0;
int32 H3C9_next = 0;
int32 H3C9_read_next = 0;

int32 H3C0_blink_enable = 1;

void sub__blink(int32 onoff) {
    if (onoff == 1)
        H3C0_blink_enable = 1;
    else
        H3C0_blink_enable = 0;
}

int32 func__blink() {
    return -H3C0_blink_enable;
}

void set_foreground_window(ptrszint i) {
#ifdef QB64_WINDOWS
    SetForegroundWindow((HWND)i);
#endif
}

void sub_out(int32 port, int32 data) {
    if (is_error_pending())
        return;
    unsupported_port_accessed = 0;
    port = port & 65535;
    data = data & 255;

    if (port == 0x3C0) {
        H3C0_blink_enable = data & (1 << 3);
        goto done;
    }

    if (port == 0x3C7) { //&H3C7, set palette register read index
        H3C7_palette_register_read_index = data;
        H3C9_read_next = 0;
        goto done;
    }
    if (port == 968) { //&H3C8, set palette register write index
        H3C8_palette_register_index = data;
        H3C9_next = 0;
        goto done;
    }
    if (port == 969) { //&H3C9, set palette color
        data = data & 63;
        if (write_page->pal) {    // avoid NULL pointer
            if (H3C9_next == 0) { // red
                write_page->pal[H3C8_palette_register_index] &= 0xFF00FFFF;
                write_page->pal[H3C8_palette_register_index] += (qbr((double)data * 4.063492f - 0.4999999f) << 16);
            }
            if (H3C9_next == 1) { // green
                write_page->pal[H3C8_palette_register_index] &= 0xFFFF00FF;
                write_page->pal[H3C8_palette_register_index] += (qbr((double)data * 4.063492f - 0.4999999f) << 8);
            }
            if (H3C9_next == 2) { // blue
                write_page->pal[H3C8_palette_register_index] &= 0xFFFFFF00;
                write_page->pal[H3C8_palette_register_index] += qbr((double)data * 4.063492f - 0.4999999f);
            }
        }
        H3C9_next = H3C9_next + 1;
        if (H3C9_next == 3) {
            H3C9_next = 0;
            H3C8_palette_register_index = H3C8_palette_register_index + 1;
            H3C8_palette_register_index &= 0xFF;
        }
        goto done;
    }

    unsupported_port_accessed = 1;
done:
    return;
error:
    error(5);
}

uint32 rnd_seed = 327680;
uint32 rnd_seed_first = 327680; // Note: must contain the same value as rnd_seed

void sub_randomize(double seed, int32 passed) {
    if (is_error_pending())
        return;

    if (passed == 3) { // USING
        // Dim As Uinteger m = cptr(Uinteger Ptr, @n)[1]
        static uint32 m;
        m = ((uint32 *)&seed)[1];
        // m Xor= (m Shr 16)
        m ^= (m >> 16);
        // rnd_seed = (m And &hffff) Shl 8 Or (rnd_seed And &hff)
        rnd_seed = ((m & 0xffff) << 8) | (rnd_seed_first & 0xff); // Note: rnd_seed changed to rnd_seed_first
        return;
    }

    if (passed == 1) {
        // Dim As Uinteger m = cptr(Uinteger Ptr, @n)[1]
        static uint32 m;
        m = ((uint32 *)&seed)[1];
        // m Xor= (m Shr 16)
        m ^= (m >> 16);
        // rnd_seed = (m And &hffff) Shl 8 Or (rnd_seed And &hff)
        rnd_seed = ((m & 0xffff) << 8) | (rnd_seed & 0xff);
        return;
    }

    qbs_print(qbs_new_txt("Random-number seed (-32768 to 32767)? "), 0);
    static int16 integerseed;
    qbs_input_variabletypes[1] = 16; // id.t=16 'a signed 16 bit integer
    qbs_input_variableoffsets[1] = &integerseed;
    qbs_input(1, 1);
    // rnd_seed = (m And &hffff) Shl 8 Or (rnd_seed And &hff) 'nb. same as above
    rnd_seed = ((integerseed & 0xffff) << 8) | (rnd_seed & 0xff);
    return;
}

float func_rnd(float n, int32 passed) {
    if (is_error_pending())
        return 0;

    static uint32 m;
    if (!passed)
        n = 1.0f;
    if (n != 0.0) {
        if (n < 0.0) {
            m = *((uint32 *)&n);
            rnd_seed = (m & 0xFFFFFF) + ((m & 0xFF000000) >> 24);
        }
        rnd_seed = (rnd_seed * 16598013 + 12820163) & 0xFFFFFF;
    }
    return (double)rnd_seed / 0x1000000;
}

void sub__fps(double fps, int32 passed) {
    // passed=1 means _AUTO
    // passed=2 means use fps
    if (is_error_pending())
        return;
    if (passed != 1 && passed != 2) {
        error(5);
        return;
    }
    if (passed == 1) {
        auto_fps = 1; //_AUTO
    }
    if (passed == 2) {
        if (fps < 1) {
            error(5);
            return;
        }
        if (fps > 200)
            fps = 200;
        max_fps = fps;
        auto_fps = 0;
    }
}

// Files (libqb/src/files.cpp).
int32 generic_put(int32 i, int32 offset, uint8 *cp, int32 bytes);
int32 generic_get(int32 i, int32 offset, uint8 *cp, int32 bytes);
void sub_close(int32 i2, int32 passed);
int32 file_input_chr(int32 i);
void file_input_skip1310(int32 i, int32 c);
extern uint8 sub_file_print_spaces[32];

void *byte_element(uint64 offset, int32 length) {
    if (length < 0)
        length = 0; // some calculations may result in negative values which mean 0 (no bytes available)
    // add structure to xms stack (byte_element structures are never stored in cmem!)
    void *p;
    if ((mem_static_pointer += 12) < mem_static_limit)
        p = mem_static_pointer - 12;
    else
        p = mem_static_malloc(12);
    *((uint64 *)p) = offset;
    ((uint32 *)p)[2] = length;
    return p;
}

void *byte_element(uint64 offset, int32 length, byte_element_struct *info) {
    if (length < 0)
        length = 0; // some calculations may result in negative values which mean 0 (no bytes available)
    info->length = length;
    info->offset = offset;
    return info;
}

void call_interrupt(int32 intno, void *inregs, void *outregs) {
    if (is_error_pending())
        return;
    static byte_element_struct *ele;
    static uint16 *sp;
    /* reference
        TYPE RegType
        AX AS INTEGER
        BX AS INTEGER
        CX AS INTEGER
        DX AS INTEGER
        BP AS INTEGER
        SI AS INTEGER
        DI AS INTEGER
        FLAGS AS INTEGER
        END TYPE
    */
    // error checking
    ele = (byte_element_struct *)outregs;
    if (ele->length < 16) {
        error(5);
        return;
    } // Illegal function call
    ele = (byte_element_struct *)inregs;
    if (ele->length < 16) {
        error(5);
        return;
    } // Illegal function call
    // load virtual registers
    sp = (uint16 *)(ele->offset);
    cpu.ax = sp[0];
    cpu.bx = sp[1];
    cpu.cx = sp[2];
    cpu.dx = sp[3];
    cpu.bp = sp[4];
    cpu.si = sp[5];
    cpu.di = sp[6];
    // note: flags ignored (revise)
    call_int(intno);
    // save virtual registers
    ele = (byte_element_struct *)outregs;
    sp = (uint16 *)(ele->offset);
    sp[0] = cpu.ax;
    sp[1] = cpu.bx;
    sp[2] = cpu.cx;
    sp[3] = cpu.dx;
    sp[4] = cpu.bp;
    sp[5] = cpu.si;
    sp[6] = cpu.di;
    // note: flags ignored (revise)
    return;
}

void call_interruptx(int32 intno, void *inregs, void *outregs) {
    if (is_error_pending())
        return;
    static byte_element_struct *ele;
    static uint16 *sp;
    /* reference
        TYPE RegTypeX
        AX AS INTEGER
        BX AS INTEGER
        CX AS INTEGER
        DX AS INTEGER
        BP AS INTEGER
        SI AS INTEGER
        DI AS INTEGER
        FLAGS AS INTEGER
        DS AS INTEGER
        ES AS INTEGER
        END TYPE
    */
    // error checking
    ele = (byte_element_struct *)outregs;
    if (ele->length < 20) {
        error(5);
        return;
    } // Illegal function call
    ele = (byte_element_struct *)inregs;
    if (ele->length < 20) {
        error(5);
        return;
    } // Illegal function call
    // load virtual registers
    sp = (uint16 *)(ele->offset);
    cpu.ax = sp[0];
    cpu.bx = sp[1];
    cpu.cx = sp[2];
    cpu.dx = sp[3];
    cpu.bp = sp[4];
    cpu.si = sp[5];
    cpu.di = sp[6];
    // note: flags ignored (revise)
    cpu.ds = sp[8];
    cpu.es = sp[9];
    call_int(intno);
    // save virtual registers
    ele = (byte_element_struct *)outregs;
    sp = (uint16 *)(ele->offset);
    sp[0] = cpu.ax;
    sp[1] = cpu.bx;
    sp[2] = cpu.cx;
    sp[3] = cpu.dx;
    sp[4] = cpu.bp;
    sp[5] = cpu.si;
    sp[6] = cpu.di;
    // note: flags ignored (revise)
    sp[8] = cpu.ds;
    sp[9] = cpu.es;
    return;
}

// File GET and PUT (libqb/src/file-get-put.cpp).
void sub_get(int32 i, int64 offset, void *element, int32 passed);
void sub_get2(int32 i, int64 offset, qbs *str, int32 passed);
void sub_put(int32 i, int64 offset, void *element, int32 passed);
void sub_put2(int32 i, int64 offset, void *element, int32 passed);

int32 func_csrlin() {
#ifdef QB64_WINDOWS // Windows console CSRLIN support
    if (write_page->console) {
        CONSOLE_SCREEN_BUFFER_INFO cl_bufinfo;
        SECURITY_ATTRIBUTES SecAttribs = {sizeof(SECURITY_ATTRIBUTES), 0, 1};
        HANDLE cl_conout = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, &SecAttribs, OPEN_EXISTING, 0, 0);
        GetConsoleScreenBufferInfo(cl_conout, &cl_bufinfo);
        return cl_bufinfo.dwCursorPosition.Y + 1;
    }
#endif
    if (write_page->holding_cursor) {
        if (write_page->cursor_y >= write_page->bottom_row)
            return write_page->bottom_row;
        else
            return write_page->cursor_y + 1;
    }
    return write_page->cursor_y;
}

int32_t func_pos(int32_t ignore) {
#ifdef QB64_WINDOWS
    if (write_page->console) { // qb64 console CSRLIN
        CONSOLE_SCREEN_BUFFER_INFO cl_bufinfo;
        SECURITY_ATTRIBUTES SecAttribs = {sizeof(SECURITY_ATTRIBUTES), 0, 1};
        HANDLE cl_conout = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, &SecAttribs, OPEN_EXISTING, 0, 0);
        GetConsoleScreenBufferInfo(cl_conout, &cl_bufinfo);
        return cl_bufinfo.dwCursorPosition.X + 1;
    }
#endif
    if (write_page->holding_cursor)
        return 1;
    return write_page->cursor_x;
}

std::atomic<int32> sleep_break = 0;

extern std::atomic<uint64_t> qb64rust_input_reads;

void sub_sleep(int32 seconds, int32 passed) {
    qb64rust_input_reads++;
    if (is_error_pending())
        return;

    sleep_break = 0;
    double prev, ms, now, elapsed; // cannot be static
    prev = GetTicks();
    ms = 1000.0 * (double)seconds;

#ifdef QB64_WINDOWS

    if (read_page->console) {
        int32 junk = 0, junk2 = 0;
        DWORD dwRet;
        HANDLE hStdin = GetStdHandle(STD_INPUT_HANDLE);
        FlushConsoleInputBuffer(hStdin);

        do {
            uint32_t sleepms = 10;

            // Check if ms is less than 10, if so sleep for that many ms to
            // try to make the sleep a bit more accurate
            if (passed && ms < 10 && ms > 0)
                sleepms = ms;

            // Only sleep for a max of 10ms intervals so that we can pump the evnt() handler
            dwRet = WaitForSingleObject(hStdin, sleepms); // this should provide our pause

            if (dwRet == WAIT_OBJECT_0) { // this says the console had input
                junk = func__getconsoleinput();
                if (junk == 1) {                     // this is a valid keyboard event.  Let's exit SLEEP in the console.
                    Sleep(100);                      // Give the user time to remove their finger from the key, before clearing the buffer.
                    FlushConsoleInputBuffer(hStdin); // flush the keyboard buffer after, so we don't leave stray events to be processed (such as key up events).
                    return;
                } else { // we had an input event such as the mouse.  Ignore it and clear the buffer so we don't keep responding to mouse inputs
                    FlushConsoleInputBuffer(hStdin);
                }
            }

            // Handle periodic events (timers and some other things)
            evnt(0);

            // evnt() may trigger us to end sleep early
            if (sleep_break)
                return;
            if (stop_program)
                return;

            // We only update the ms count if we were provided a max number of
            // seconds to sleep
            if (passed) {
                now = GetTicks();
                if (now < prev)
                    return;           // value looped?
                elapsed = now - prev; // elapsed time since prev
                ms = ms - elapsed;
                prev = now;
            }

        } while (!passed || ms > 0); // We loop if we weren't provided a number of seconds to sleep, or if we reached the timeout

        // If we got here, then we timed out
        return;
    }
#endif

recalculate:
wait:
    evnt(0); // handle general events
    // exit condition checks/events
    if (sleep_break)
        return;
    if (stop_program)
        return;
    if (ms <= 0) { // untimed SLEEP
        Sleep(9);
        goto wait;
    }
    now = GetTicks();
    if (now < prev) { // value looped?
        return;
    }
    elapsed = now - prev; // elapsed time since prev
    if (elapsed < ms) {
        int64 wait; // cannot be static
        wait = ms - elapsed;
        if (!wait)
            wait = 1;
        if (wait >= 10) {
            Sleep(9);
            // recalculate time
            goto recalculate;
        } else {
            Sleep(wait);
        }
    }
    return;
}

ptrszint func_lbound(ptrszint *array, int32 index, int32 num_indexes) {
    if ((index < 1) || (index > num_indexes) || ((array[2] & 1) == 0)) {
        error(9);
        return 0;
    }
    index = num_indexes - index + 1;
    return array[4 * index];
}

ptrszint func_ubound(ptrszint *array, int32 index, int32 num_indexes) {
    if ((index < 1) || (index > num_indexes) || ((array[2] & 1) == 0)) {
        error(9);
        return 0;
    }
    index = num_indexes - index + 1;
    return array[4 * index] + array[4 * index + 1] - 1;
}

int32 func_inp(int32 port) {
    static int32 value;
    unsupported_port_accessed = 0;
    if ((port > 65535) || (port < -65536)) {
        error(6);
        return 0; // Overflow
    }
    port &= 0xFFFF;

    if (port == 0x3C9) {       // read palette
        if (write_page->pal) { // avoid NULL pointer
            // convert 0-255 value to 0-63 value
            if (H3C9_read_next == 0) { // red
                value = qbr_double_to_long((((double)((write_page->pal[H3C7_palette_register_read_index] >> 16) & 255)) / 3.984376 - 0.4999999f));
            }
            if (H3C9_read_next == 1) { // green
                value = qbr_double_to_long((((double)((write_page->pal[H3C7_palette_register_read_index] >> 8) & 255)) / 3.984376 - 0.4999999f));
            }
            if (H3C9_read_next == 2) { // blue
                value = qbr_double_to_long((((double)(write_page->pal[H3C7_palette_register_read_index] & 255)) / 3.984376 - 0.4999999f));
            }
            H3C9_read_next = H3C9_read_next + 1;
            if (H3C9_read_next == 3) {
                H3C9_read_next = 0;
                H3C7_palette_register_read_index = H3C7_palette_register_read_index + 1;
                H3C7_palette_register_read_index &= 0xFF;
            }
            return value;
        } //->pal
        return 0; // non-palette modes
    }

    /*
        3dAh (R):  Input Status #1 Register
        bit   0  Either Vertical or Horizontal Retrace active if set
        1  Light Pen has triggered if set
        2  Light Pen switch is open if set
        3  Vertical Retrace in progress if set
        4-5  Shows two of the 6 color outputs, depending on 3C0h index 12h.
        Attr: Bit 4-5:   Out bit 4  Out bit 5
        0          Blue       Red
        1        I Blue       Green
        2        I Red      I Green
    */
    if (port == 0x3DA) {
        value = 0;
        if (vertical_retrace_happened || vertical_retrace_in_progress) {
            vertical_retrace_happened = 0;
            value |= 8;
        }
        return value;
    }

    if (port == 0x60) {
        // return last scancode event
        uint8_t event_val;
        if (keyboard_pop_port60h_event(&event_val)) {
            keyboard_set_last_port60h_value(event_val);
            return event_val;
        } else {
            return keyboard_get_last_port60h_value();
        }
    }

    unsupported_port_accessed = 1;
    return 0; // unknown port!
}

void sub_wait(int32 port, int32 andexpression, int32 xorexpression, int32 passed) {
    if (is_error_pending())
        return;
    // 1. read value from port
    // 2. value^=xorexpression (if passed!)
    // 3. value^=andexpression
    // IMPORTANT: Wait returns immediately if given port is unsupported by QB64 so program
    //           can continue
    static int32 value;

    // error & range checking
    if ((port > 65535) || (port < -65536)) {
        error(6);
        return; // Overflow
    }
    port &= 0xFFFF;
    if ((andexpression < -32768) || (andexpression > 65535)) {
        error(6);
        return; // Overflow
    }
    andexpression &= 0xFF;
    if (passed) {
        if ((xorexpression < -32768) || (xorexpression > 65535)) {
            error(6);
            return; // Overflow
        }
    }
    xorexpression &= 0xFF;

wait:
    value = func_inp(port);
    if (passed)
        value ^= xorexpression;
    value &= andexpression;
    if (value || unsupported_port_accessed || stop_program)
        return;
    Sleep(1);
    goto wait;
}

extern int32 tab_LPRINT;      // 1=dest is LPRINT image
extern int32 tab_spc_cr_size; //=1;//default
extern int32 tab_fileno;

qbs *func_tab(int32 pos) {
    if (is_error_pending())
        return qbs_new(0, 1);

    static int32 tab_LPRINT_olddest;
    if (tab_LPRINT) {
        if (!lprint_image)
            qbs_lprint(qbs_new(0, 1), 0); // send dummy data to init the LPRINT image
        tab_LPRINT_olddest = func__dest();
        sub__dest(lprint_image);
    }

    // returns a string to advance to the horizontal position "pos" on either
    // the current line or the next line.
    static int32 w, div, cursor;

    static int32 cr_size;      // a local in case file is SCRN
    cr_size = tab_spc_cr_size; // init to caller's value
    // calculate width in spaces & current position
    if (cr_size == 2) {
        // print to file
        div = 1;
        w = 2147483647;
        cursor = 1;
        // validate file
        static int32 i;
        i = tab_fileno;
        if (i < 0)
            goto invalid_file; // TCP/IP unsupported
        if (gfs_fileno_valid(i) != 1)
            goto invalid_file;                   // Bad file name or number
        i = gfs_get_fileno(i);                   // convert fileno to gfs index
        if (gfs_get_file_struct(i)->scrn == 1) { // going to screen, change the cr size
            cr_size = 1;
        } else {
            cursor = gfs_get_file_struct(i)->column;
        }
    invalid_file:;
    }
    if (cr_size == 1) {
        // print to surface
        if (write_page->text) {
            w = write_page->width;
            div = 1;
        } else {
            if (fontwidth[write_page->font]) {
                w = write_page->width / fontwidth[write_page->font];
                div = 1;
            } else {
                w = write_page->width;
                div = func__printwidth(singlespace, NULL, 0);
            }
        }
        cursor = write_page->cursor_x;
    }

    static qbs *tqbs;
    if ((pos < -32768) || (pos > 32767)) {
        if (tab_LPRINT)
            sub__dest(tab_LPRINT_olddest);
        tqbs = qbs_new(0, 1);
        error(6);
        return tqbs; // Overflow
    }
    if (pos > w)
        pos %= w;
    if (pos < 1)
        pos = 1;
    static int32 size, spaces, cr;
    size = 0;
    spaces = 0;
    cr = 0;
    if (cursor > pos) {
        cr = 1;
        size = cr_size;
        spaces = pos / div;
        if (pos % div)
            spaces++;
        spaces--; // don't put a space on the dest position
        size += spaces;
    } else {
        spaces = (pos - cursor) / div;
        if ((pos - cursor) % div)
            spaces++;
        size = spaces;
    }
    // build custom string
    tqbs = qbs_new(size, 1);
    if (cr) {
        tqbs->chr[0] = 13;
        if (cr_size == 2)
            tqbs->chr[1] = 10;
        memset(&tqbs->chr[cr_size], 32, spaces);
    } else {
        memset(tqbs->chr, 32, spaces);
    }
    if (tab_LPRINT)
        sub__dest(tab_LPRINT_olddest);
    return tqbs;
}

qbs *func_spc(int32 spaces) {
    if (is_error_pending())
        return qbs_new(0, 1);

    static qbs *tqbs;
    if ((spaces < -32768) || (spaces > 32767)) {
        tqbs = qbs_new(0, 1);
        error(6);
        return tqbs;
    } // Overflow
    if (spaces < 0)
        spaces = 0;

    // for files, spc simply adds that many spaces
    if (tab_spc_cr_size == 2) { // files
        tqbs = qbs_new(spaces, 1);
        memset(tqbs->chr, 32, spaces);
        return tqbs;
    }

    static int32 tab_LPRINT_olddest;
    if (tab_LPRINT) {
        if (!lprint_image)
            qbs_lprint(qbs_new(0, 1), 0); // send dummy data to init the LPRINT image
        tab_LPRINT_olddest = func__dest();
        sub__dest(lprint_image);
    }

    // for screens, spc adds that many spaces MOD screen_width_in_characters
    // if 2 rows are bridged, the top row's characters are not printed to, just the lower
    static int32 x, x2;
    // calc spaces remaining on current screen row & MOD
    static int32 spaces_left_on_line;
    static qbs *onespace = NULL;
    if (!onespace) {
        onespace = qbs_new(1, 0);
        onespace->chr[0] = 32;
    }
    static int32 onespace_width; // for variable width fonts
    if (write_page->text) {
        spaces_left_on_line = write_page->width - write_page->cursor_x + 1;
        spaces %= write_page->width; // MOD
    } else {
        x = fontwidth[write_page->font];
        if (x) {
            x2 = write_page->width / x; // characters per row
            spaces_left_on_line = x2 - write_page->cursor_x + 1;
            spaces %= x2; // MOD
        } else {
            x2 = write_page->width - write_page->cursor_x + 1; // pixels left on row
            onespace_width = func__printwidth(onespace, NULL, 0);
            spaces_left_on_line = x2 / onespace_width;
            spaces %= (write_page->width / onespace_width); // MOD
        }
    }

    // build string
    if (spaces_left_on_line >= spaces) {
        tqbs = qbs_new(spaces, 1);
        memset(tqbs->chr, 32, spaces);
    } else {
        spaces -= spaces_left_on_line;
        tqbs = qbs_new(1 + spaces, 1);
        tqbs->chr[0] = 13;
        memset(tqbs->chr + 1, 32, spaces);
    }

    if (tab_LPRINT)
        sub__dest(tab_LPRINT_olddest);
    return tqbs;
}

float func_pmap(float val, int32 option) {
    static int32 x, y;
    if (is_error_pending())
        return 0;
    if (!write_page->text) {
        // note: for QBASIC/4.5/7.1 compatibility clipping_or_scaling check is skipped
        if (option == 0) {
            x = qbr_float_to_long(val * write_page->scaling_x + write_page->scaling_offset_x);
            return x;
        }
        if (option == 1) {
            y = qbr_float_to_long(val * write_page->scaling_y + write_page->scaling_offset_y);
            return y;
        }
        if (option == 2) {
            return (((double)qbr_float_to_long(val)) - write_page->scaling_offset_x) / write_page->scaling_x;
        }
        if (option == 3) {
            return (((double)qbr_float_to_long(val)) - write_page->scaling_offset_y) / write_page->scaling_y;
        }
    } //! write_page->text
    error(5);
    return 0;
}

uint32 func_screen(int32 y, int32 x, int32 returncol, int32 passed) {

    static uint8 chr[65536];
    static int32 x2, y2, x3, y3, i, i2, i3;
    static uint32 col, firstcol;
    uint8 *cp;

    if (!passed)
        returncol = 0;

#ifdef QB64_WINDOWS
    if (read_page->console) {
        SECURITY_ATTRIBUTES SecAttribs = {sizeof(SECURITY_ATTRIBUTES), 0, 1};
        HANDLE cl_conout = CreateFileA("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, &SecAttribs, OPEN_EXISTING, 0, 0);
        COORD cp1 = {(SHORT)(x - 1), (SHORT)(y - 1)};
        DWORD t;
        uint16 a;
        if (returncol) {
            int x1 = ReadConsoleOutputAttribute(cl_conout, &a, 1, cp1, &t);
            return a;
        } else {
            ReadConsoleOutputCharacterA(cl_conout, (char *)&a, 1, cp1, &t);
            return a & 0xff;
        }
    }
#endif

    if (read_page->text) {
        // on screen?
        if ((y < 1) || (y > read_page->height)) {
            error(5);
            return 0;
        }
        if ((x < 1) || (x > read_page->width)) {
            error(5);
            return 0;
        }
        if (returncol) {
            return read_page->offset[((y - 1) * read_page->width + x - 1) * 2 + 1];
        }
        return read_page->offset[((y - 1) * read_page->width + x - 1) * 2];
    }

    // only 8x8,8x14,8x16 supported
    if ((read_page->font != 8) && (read_page->font != 14) && (read_page->font != 16)) {
        error(5);
        return 0;
    }

    // on screen?
    x2 = read_page->width / fontwidth[read_page->font];
    y2 = read_page->height / fontheight[read_page->font];
    if ((y < 1) || (y > y2)) {
        error(5);
        return 0;
    }
    if ((x < 1) || (x > x2)) {
        error(5);
        return 0;
    }

    // create "signature" of character on screen
    x--;
    y--;
    i = 0;
    i3 = 1;
    y3 = y * fontheight[read_page->font];
    for (y2 = 0; y2 < fontheight[read_page->font]; y2++) {
        x3 = x * fontwidth[read_page->font];
        for (x2 = 0; x2 < fontwidth[read_page->font]; x2++) {
            col = point(x3, y3);
            if (col) {
                if (i3) {
                    i3 = 0;
                    firstcol = col;
                }
                col = 255;
            }
            chr[i] = col;
            i++;
            x3++;
        }
        y3++;
    }

    if (i3) { // assume SPACE, no non-zero pixels were found
        if (returncol)
            return 1;
        return 32;
    }

    i3 = i; // number of bytes per character "signature"

    // compare signature with all ascii characters
    for (i = 0; i <= 255; i++) {
        if (read_page->font == 8)
            cp = &charset8x8[i][0][0];
        if (read_page->font == 14)
            cp = &charset8x16[i][1][0];
        if (read_page->font == 16)
            cp = &charset8x16[i][0][0];
        i2 = memcmp(cp, chr, i3);
        if (!i2) { // identical!
            if (returncol)
                return firstcol;
            return i;
        }
    }

    // no match found
    if (returncol)
        return 0;
    return 32;
}

void sub_bsave(qbs *filename, int32 offset, int32 size) {
    if (is_error_pending())
        return;
    static std::ofstream fh;

    static qbs *tqbs = NULL;
    if (!tqbs)
        tqbs = qbs_new(0, 0);
    static qbs *nullt = NULL;
    if (!nullt)
        nullt = qbs_new(1, 0);

    static int32 x;
    nullt->chr[0] = 0;
    if ((offset < -65536) || (offset > 65535)) {
        error(6);
        return;
    } // Overflow
    offset &= 0xFFFF;
    // note: QB64 allows a maximum of 65536 bytes, QB only allows 65535
    if ((size < -65536) || (size > 65536)) {
        error(6);
        return;
    } // Overflow
    if (size != 65536)
        size &= 0xFFFF;
    if ((defseg + offset - &cmem[0]) + (intptr_t)size > (intptr_t)sizeof(cmem)) {
        error(5);
        return;
    }
    qbs_set(tqbs, qbs_add(filename, nullt)); // prepare null-terminated filename
    fh.open(filepath_fix_directory(tqbs), std::ios::binary | std::ios::out);
    if (!fh.is_open()) {
        error(64);
        return;
    } // Bad file name
    x = 253;
    fh.write((char *)&x, 1); // signature byte
    x = (defseg - &cmem[0]) / 16;
    fh.write((char *)&x, 2); // segment
    x = offset;
    fh.write((char *)&x, 2); // offset
    x = size;
    if (x > 65535)
        x = 0;                                 // if filesize>65542 then size=filesize-7
    fh.write((char *)&x, 2);                   // size
    fh.write((char *)(defseg + offset), size); // data
    fh.close();
}

void sub_bload(qbs *filename, int32 offset, int32 passed) {
    if (is_error_pending())
        return;
    static uint8 header[7];
    static std::ifstream fh;
    static qbs *tqbs = NULL;
    if (!tqbs)
        tqbs = qbs_new(0, 0);
    static qbs *nullt = NULL;
    if (!nullt)
        nullt = qbs_new(1, 0);

    static int32 x, file_seg, file_off, file_size;
    nullt->chr[0] = 0;
    if (passed) {
        if ((offset < -65536) || (offset > 65535)) {
            error(6);
            return;
        } // Overflow
        offset &= 0xFFFF;
    }
    qbs_set(tqbs, qbs_add(filename, nullt)); // prepare null-terminated filename
    fh.open(filepath_fix_directory(tqbs), std::ios::binary | std::ios::in);
    if (!fh.is_open()) {
        error(53);
        return;
    } // File not found
    fh.read((char *)header, 7);
    if (fh.gcount() != 7)
        goto error;
    if (header[0] != 253)
        goto error;
    file_seg = header[1] + header[2] * 256;
    file_off = header[3] + header[4] * 256;
    file_size = header[5] + header[6] * 256;
    if (file_size == 0) {
        fh.seekg(0, std::ios::end);
        file_size = fh.tellg();
        fh.seekg(7, std::ios::beg);
        file_size -= 7;
        if (file_size < 65536)
            file_size = 0;
    }
    {
        uint8 *dest = passed ? defseg + offset : &cmem[0] + file_seg * 16 + file_off;
        if ((dest - &cmem[0]) + (intptr_t)file_size > (intptr_t)sizeof(cmem)) {
            fh.close();
            error(5);
            return;
        }
        fh.read((char *)dest, file_size);
    }
    if (fh.gcount() != file_size)
        goto error;
    fh.close();
    return;
error:
    fh.close();
    error(54); // Bad file mode
}

int64 func_lof(int32 i) {
    static int64 size;

    if (i < 0) { // special handle?
        static special_handle_struct *sh;
        uint64_t length;
        int x = -(i + 1);
        int err;

        sh = (special_handle_struct *)list_get(special_handles, x);
        if (!sh) {
            error(52);
            return 0;
        }

        static stream_struct *st;
        switch (sh->type) {
        case special_handle_type::Stream:
            st = (stream_struct *)sh->index;
            stream_update(st);
            return st->in_size;

        case special_handle_type::Http:
            err = libqb_http_get_content_length(x, &length);
            if (err != 0)
                return -1;

            return length;

        default:
            error(52);
            return 0;
        }
    } // special handle

    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return 0;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    size = gfs_lof(i);
    if (size < 0) {
        if (size == -2) {
            error(258);
            return 0;
        } // invalid handle
        if (size == -3) {
            error(54);
            return 0;
        } // bad file mode
        if (size == -4) {
            error(5);
            return 0;
        } // illegal function call
        error(75);
        return 0; // assume[-9]: path/file access error
    }
    return size;
}

int32 func_eof(int32 i) {
    static int32 pos, lof, x;

    if (i < 0) { // special handle?
        x = -(i + 1);
        static special_handle_struct *sh;
        sh = (special_handle_struct *)list_get(special_handles, x);
        if (!sh) {
            error(52);
            return 0;
        }

        static stream_struct *st;
        size_t length = 0;

        switch (sh->type) {
        case special_handle_type::Stream:
            st = (stream_struct *)sh->index;
            if (st->eof)
                return -1;
            return 0;

        case special_handle_type::Http:
            // If sh->index set it overrides the EOF() check. The caller will need to
            // use _CONNECTED() to determine whether more data could be coming.
            if (sh->index == 1)
                return -1;
            else if (sh->index == 2)
                return 0;

            // Only report EOF() if the program had read all incoming data and
            // the connection is finished.
            if (libqb_http_connected(x))
                return 0;

            libqb_http_get_length(x, &length);
            if (length != 0)
                return 0;

            return -1;

        default:
            error(52);
            return 0;
        }
    } // special handle

    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return 0;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (gfs->scrn) {
        error(5);
        return 0;
    }
    if (gfs->type != 3) { // uint8 type;//qb access method (1=RANDOM,2=BINARY,3=INPUT,4=OUTPUT)
        if (gfs_eof_passed(i) == 1)
            return -1;
    } else {
        if (gfs_eof_reached(i) == 1)
            return -1;
        if (gfs_eof_passed(i) == 1)
            return -1;
    }
    return 0;
}

int32 func__statusCode(int32 handle) {
    if (handle >= 0) {
        error(52);
        return -1;
    }

    int real_handle = -(handle + 1);

    special_handle_struct *sh = (special_handle_struct *)list_get(special_handles, real_handle);
    if (!sh || sh->type != special_handle_type::Http) {
        error(52);
        return -1;
    }

    int code = libqb_http_get_status_code(real_handle);

    if (code == -1) {
        // Connection isn't valid, it has no status code.
        error(9);
        return -1;
    }

    return code;
}

void sub_seek(int32 i, int64 pos) {
    if (is_error_pending())
        return;
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (gfs->type == 1) { // RANDOM
        pos--;
        if (pos < 0) {
            error(63);
            return;
        } // Bad record number
        pos *= gfs->record_length;
        pos++;
    }
    pos--;
    if (pos < 0) {
        error(63);
        return;
    } // Bad record number
    int32 e;
    e = gfs_setpos(i, pos);
    if (e < 0) {
        if (e == -2) {
            error(258);
            return;
        } // invalid handle
        if (e == -3) {
            error(54);
            return;
        } // bad file mode
        if (e == -4) {
            error(5);
            return;
        } // illegal function call
        error(75);
        return; // assume[-9]: path/file access error
    }
}

int64 func_seek(int32 i) {
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return 0;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);
    if (gfs->scrn)
        return 0;
    if (gfs->type == 1) { // RANDOM
        return gfs_getpos(i) / gfs->record_length + 1;
    }
    return gfs_getpos(i) + 1;
}

int64 func_loc(int32 i) {
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return 0;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);

    if (gfs->scrn) {
        error(5);
        return 0;
    }
    if (gfs->com_port) {
#ifdef QB64_WINDOWS
        static COMSTAT c;
        ZeroMemory(&c, sizeof(COMSTAT));
        static DWORD ignore;
        if (!ClearCommError(gfs->win_handle, &ignore, &c))
            return 0;
        return c.cbInQue; // bytes in COM input buffer
#endif
    }

    if (gfs->type == 1) { // RANDOM
        return gfs_getpos(i) / gfs->record_length;
    }
    if (gfs->type == 2) { // BINARY
        return gfs_getpos(i);
    }
    // APPEND/OUTPUT/INPUT
    return gfs_getpos(i) / 128;
}

qbs *func_input(int32 n, int32 i, int32 passed) {
    if (is_error_pending())
        return qbs_new(0, 1);
    static qbs *str, *str2;
    static int32 x, c;
    if (n < 0)
        str = qbs_new(0, 1);
    else
        str = qbs_new(n, 1);
    if (passed) {

        if (gfs_fileno_valid(i) != 1) {
            error(52);
            return str;
        } // Bad file name or number
        i = gfs_get_fileno(i); // convert fileno to gfs index
        static gfs_file_struct *gfs;
        gfs = gfs_get_file_struct(i);
        if ((gfs->type < 2) || (gfs->type > 3)) {
            error(62);
            return str;
        } // Input past end of file
        // note: RANDOM should be supported
        // note: Unusually, QB returns "Input past end of file" instead of "Bad file mode"
        if (!gfs->read) {
            error(75);
            return str;
        } // Path/file access error

        if (n < 0) {
            error(52);
            return str;
        } // Bad file name or number
        if (n == 0)
            return str;

        // INPUT -> Input past end of file at EOF or CHR$(26)
        //         unlike BINARY, partial strings cannot be returned
        //         (use input_file_chr and modify it to support CHR$(26)
        if (gfs->type == 3) {
            x = 0;
            do {
                c = file_input_chr(i);
                if (c == -1) {
                    error(62);
                    return str;
                } // Input past end of file
                if (c == -2) {
                    error(75);
                    return str;
                } // path/file access error
                str->chr[x] = c;

                if (gfs_get_file_struct(i)->eof_passed != 1) { // If we haven't declared the End of the File, check to see if the next byte is an EOF byte
                    c = file_input_chr(i);                     // read the next byte
                    if (gfs_get_file_struct(i)->eof_passed != 1) {
                        gfs_setpos(i, gfs_getpos(i) - 1);
                    } // and if it's not EOF, move our position back to where it should be
                }

                x++;
            } while (x < n);
            return str;
        }

        // BINARY -> If past EOF, returns a NULL length string!
        //          or as much of the data that was valid as possible
        //          Seek POS is only advanced as far as was read!
        //          Binary can read past CHR$(26)
        //          (simply call C's read statement and manage via .eof
        if (gfs->type == 2) {
            static int32 e;
            e = gfs_read(i, -1, str->chr, n);
            if (e) {
                if (e != -10) { // note: on eof, unread buffer area becomes NULL
                    str->len = 0;
                    if (e == -2) {
                        error(258);
                        return str;
                    } // invalid handle
                    if (e == -3) {
                        error(54);
                        return str;
                    } // bad file mode
                    if (e == -4) {
                        error(5);
                        return str;
                    } // illegal function call
                    if (e == -7) {
                        error(70);
                        return str;
                    } // permission denied
                    error(75);
                    return str; // assume[-9]: path/file access error
                }
            }
            str->len = gfs_read_bytes(); // adjust if not enough data was available
            return str;
        }

        // RANDOM (todo)

        return str;
    } else {
        // keyboard/piped
        //      For extended-two-byte character codes, only the first, CHR$(0), is returned and counts a 1 byte
        if (n < 0) {
            error(52);
            return str;
        }
        if (n == 0)
            return str;
        if (write_page->console) {
#ifdef QB64_WINDOWS
            DWORD input_mode;
            bool redirected = !GetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), &input_mode);
#else
            bool redirected = !isatty(fileno(stdin));
#endif
            if (redirected) {
                // redirected input: read it, Input past end of file at its end
                for (x = 0; x < n; x++) {
                    c = fgetc(stdin);
                    if (c == EOF) {
                        str->len = x;
                        error(62);
                        return str;
                    }
                    str->chr[x] = c;
                }
                return str;
            }
        }
        x = 0;
        if (qb64rust_strings_utf8) {
            // QB64Rust: n counts keys, and a typed character is taken whole (utf8-input, design D3)
            std::string keys;
            while (x < n) {
                str2 = qbs_inkey();
                if (str2->len) {
                    keys.append((const char *)str2->chr, str2->chr[0] >= 192 ? str2->len : 1);
                    x++;
                }
                qbs_free(str2);
                if (stop_program)
                    break;
                if (x < n) {
                    evnt(0); // check for new events
                    Sleep(10);
                }
            }
            str = qbs_new((int32)keys.size(), 1);
            memcpy(str->chr, keys.data(), keys.size());
            return str;
        }
    waitforinput:
        str2 = qbs_inkey();
        if (str2->len) {
            str->chr[x] = str2->chr[0];
            x++;
        }
        qbs_free(str2);
        if (stop_program)
            return str;
        if (x < n) {
            evnt(0); // check for new events
            Sleep(10);
            goto waitforinput;
        }
        return str;
    }
}

void file_line_input_string_character(int32 filehandle, qbs *deststr) {
    static qbs *str, *character;
    int32 c, nextc;
    int32 inspeechmarks;

    str = qbs_new(0, 0);
    c = file_input_chr(filehandle);
    if (c == -2)
        return;
    if (c == -1) {
        qbs_set(deststr, str);
        qbs_free(str);
        error(62); // input past end of file
        return;
    }
    character = qbs_new(1, 0);
nextchr:
    if (c == -1)
        goto gotstr;
    if (c == 10)
        goto gotstr;
    if (c == 13)
        goto gotstr;
    character->chr[0] = c;
    qbs_set(str, qbs_add(str, character));
    c = file_input_chr(filehandle);
    if (c == -2)
        return;
    goto nextchr;
gotstr:
nextstr:
    // scan until next item (or eof) reached
    if (c == -1)
        goto returnstr;
    if ((c == 10) || (c == 13)) { // lf cr
        file_input_skip1310(filehandle, c);
        goto returnstr;
    }
    c = file_input_chr(filehandle);
    if (c == -2)
        return;
    goto nextstr;
// return string
returnstr:
    qbs_set(deststr, str);
    qbs_free(str);
    qbs_free(character);
    return;
}

void file_line_input_string_binary(int32 fileno, qbs *deststr) {
    int32 filebuf_size = 512;
    int32 filehandle;
    qbs *eol;

    filehandle = gfs_get_fileno(fileno); // convert fileno to gfs index
    eol = qbs_new_txt_len("\n", 1);

    int64 start_byte = func_seek(fileno);
    int64 filelength = func_lof(fileno);
    if (start_byte > filelength) {
        error(62); // input past end of file
        return;
    }
    qbs *buffer = qbs_new(filebuf_size, 0);
    qbs_set(deststr, qbs_new_txt_len("", 0));
    do {
        if (start_byte + filebuf_size > filelength)
            filebuf_size = filelength - start_byte + 1;
        qbs_set(buffer, func_space(qbr(filebuf_size)));

        sub_get2(fileno, start_byte, buffer, 1);
        int32 eol_pos = func_instr(0, buffer, eol, 0);
        if (eol_pos == 0) {
            if ((start_byte + filebuf_size) >= filelength) {
                qbs_set(deststr, buffer);
                gfs_setpos(filehandle, filelength);              // set the position right before the EOF marker
                gfs_get_file_struct(filehandle)->eof_passed = 1; // also set EOF flag;
                qbs_free(buffer);
                return;
            }
            filebuf_size += 512;
        } else {
            qbs_set(deststr, qbs_add(deststr, qbs_left(buffer, eol_pos - 1)));
            break;
        }
    } while (!func_eof(fileno));
    qbs_free(buffer);
    if (start_byte + deststr->len + 2 >= filelength) {   // if we've read to the end of the line
        gfs_setpos(filehandle, filelength);              // set the position right before the EOF marker
        gfs_get_file_struct(filehandle)->eof_passed = 1; // also set EOF flag;
        if (deststr->chr[deststr->len - 1] == '\r')
            qbs_set(deststr, qbs_left(deststr, deststr->len - 1));
        return;
    }
    gfs_setpos(filehandle, start_byte + deststr->len); // set the position at the end of the text
    if (deststr->chr[deststr->len - 1] == '\r')
        qbs_set(deststr, qbs_left(deststr, deststr->len - 1));
}

void sub_file_line_input_string(int32 fileno, qbs *deststr) {
    int32 filehandle;
    if (is_error_pending())
        return;
    if (gfs_fileno_valid(fileno) != 1) {
        error(52);
        return;
    } // Bad file name or number
    filehandle = gfs_get_fileno(fileno); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(filehandle);
    if (!gfs->read) {
        error(75);
        return;
    } // Path/file access error

    if (gfs->type == 2) {
        file_line_input_string_binary(fileno, deststr);
    } else if (gfs->type == 3) {
        file_line_input_string_character(filehandle, deststr);
    } else {
        error(54); // Bad file mode
    }
    return;
}

int32 func_freefile() {
    return gfs_fileno_freefile();
}

// The CPU that CALL INTERRUPT below and the x86 emulator share, and its register tables (x86-emulator.h). They are
// here, and call_absolute is in x86-emulator.cpp, so that a program without CALL ABSOLUTE links without the emulator
// (DEP_CALL_ABSOLUTE).
cpu_struct cpu;
uint8 *reg8[8];
uint16 *reg16[8];
uint32 *reg32[8];
uint16 *segreg[8];

void call_int(int32 i) {

    if (i == 0x33) {

        if (cpu.ax == 0) {
            cpu.ax = 0xFFFF; // mouse installed
            cpu.bx = 3;      // three-button mouse (left, right, middle)
            return;
        }

        if (cpu.ax == 1) {
            sub__mouseshow(NULL, 0);
            return;
        }
        if (cpu.ax == 2) {
            sub__mousehide();
            return;
        }
        if (cpu.ax == 3) {
            // return the current mouse status
            uint16_t buttons;
            double mx, my;

            mouse_get_int33_status(&buttons, &mx, &my);

            // button bit layout: bit 0 = left, bit 1 = right, bit 2 = middle
            cpu.bx = buttons & 7;

            cpu.cx = (uint16_t)mx;
            cpu.dx = (uint16_t)my;

            // double x-axis value for modes 1, 7, 13
            if ((display_page->compatible_mode == 1) || (display_page->compatible_mode == 7) || (display_page->compatible_mode == 13))
                cpu.cx *= 2;
            if (display_page->text) {
                // note: a range from 0 to columns*8-1 is returned regardless of the number of actual pixels
                cpu.cx = (uint16_t)((mx - 0.5) * 8.0);
                if (cpu.cx >= (display_page->width * 8))
                    cpu.cx = (display_page->width * 8) - 1;
                // note: a range from 0 to rows*8-1 is returned regardless of the number of actual pixels
                cpu.dx = (uint16_t)((my - 0.5) * 8.0);
                if (cpu.dx >= (display_page->height * 8))
                    cpu.dx = (display_page->height * 8) - 1;
            }
            return;
        }

        if (cpu.ax == 7) { // horizontal min/max
            return;
        }
        if (cpu.ax == 8) { // vertical min/max
            return;
        }

        return;
    }
}

// 2D PROTOTYPE QB64<->C CALLS

// Creating/destroying an image surface:

// The image statements (libqb/src/image-api.cpp).
void freeallimages();
void sub__blend(int32 i, int32 passed);
void sub__dontblend(int32 i, int32 passed);
void sub__clearcolor(uint32 c, int32 i, int32 passed);
void sub__setalpha(int32 a, uint32 c, uint32 c2, int32 i, int32 passed);
int32 func__width(int32 i, int32 passed);
int32 func__height(int32 i, int32 passed);
int32 func__pixelsize(int32 i, int32 passed);
int32 func__clearcolor(int32 i, int32 passed);
int32 func__blend(int32 i, int32 passed);
uint32 func__defaultcolor(int32 i, int32 passed);
uint32 func__backgroundcolor(int32 i, int32 passed);
uint32 func__palettecolor(int32 n, int32 i, int32 passed);
void sub__palettecolor(int32 n, uint32 c, int32 i, int32 passed);
void sub__copypalette(int32 i, int32 i2, int32 passed);

// The font statements (libqb/src/fonts.cpp).
void sub__printstring(float x, float y, qbs *text, int32 i, int32 passed);
int32_t func__printwidth(qbs *text, int32_t screenhandle, int32_t passed);
int32_t func__loadfont(const qbs *qbsFileName, int32_t size, const qbs *qbsRequirements, int32_t font_index, int32_t passed);
int32 func__fontwidth(int32 f, int32 passed);
int32 func__fontheight(int32 f, int32 passed);
int32 func__font(int32 i, int32 passed);
void sub__freefont(int32 f);
void sub__printmode(int32 mode, int32 i, int32 passed);
int32 func__printmode(int32 i, int32 passed);

void sub_end() {

    if (sub_gl_called)
        error(271);

    dont_call_sub_gl = 1;

    sub_close(NULL, 0);
    exit_blocked = 0; // allow exit via X-box or CTRL+BREAK

#ifdef DEPENDENCY_CONSOLE_ONLY
    screen_hide = 1;
#endif

    if (!screen_hide) {
        // 1. set the display page as the destination page
        sub__dest(func__display());
        // 2. VIEW PRINT bottomline,bottomline
        static int32 y;
        if (write_page->text) {
            y = write_page->height;
        } else {
            y = write_page->height / fontheight[write_page->font];
        }
        qbg_sub_view_print(y, y, 1 | 2);
        // 3. PRINT 'clears the line without having to worry about its contents/size
        qbs_print(nothingstring, 1);
        // 4. PRINT "Press any key to continue"
        qbs_print(qbs_new_txt("Press any key to continue"), 0);
        // 5. Clear any buffered keypresses
        static uint32 qbs_tmp_base;
        qbs_tmp_base = qbs_tmp_list_nexti;
        while (qbs_cleanup(qbs_tmp_base, qbs_notequal(qbs_inkey(), qbs_new_txt("")))) {
            Sleep(0);
        }
        // 6. Enable autodisplay
        autodisplay = 1;
        // 7. Wait for a new keypress
        do {
            Sleep(100);
            if (stop_program)
                end();
        } while (qbs_cleanup(qbs_tmp_base, qbs_equal(qbs_inkey(), qbs_new_txt(""))));

    } else {
        if (console) {
// screen is hidden, console is visible
#ifdef QB64_WINDOWS
            std::cout << "\nPress any key to continue";
            int32 junk;
            DWORD input_mode;
            if (GetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), &input_mode)) { // a redirected input never sends a key
                FlushConsoleInputBuffer(GetStdHandle(STD_INPUT_HANDLE)); // clear any stray buffer events before we run END.
                do {                                                     // ignore all console input
                    junk = func__getconsoleinput();
                } while (junk != 1); // until we have a key down event
            }
#else
            std::cout << "\nPress enter to continue";
            static int32 ignore;
            ignore = fgetc(stdin);
#endif
        }
    }
    close_program = 1;
    end();
    exit(0); //<-- should never happen
}

void sub_run_init() {
    // Reset ON KEY trapping
    // note: KEY bar F-key bindings are not affected
    onkey_reset_runtime_state();
    // note: if already in screen 0:80x25, screen pages are left intact
    // set screen mode to 0 (80x25)
    qbg_screen(0, NULL, 0, 0, NULL, 1 | 4 | 8);
    // make sure WIDTH is 80x25
    qbsub_width(NULL, 80, 25, 0, 0, 1 | 2);
    // restore view print
    qbg_sub_view_print(NULL, NULL, 0);
    // restore palette
    restorepalette(write_page);
    // restore default colors
    write_page->background_color = 0;
    write_page->color = 7;
    // note: cursor state does not appear to be reset by the RUN command
    // im->cursor_show=0; im->cursor_firstvalue=4; im->cursor_lastvalue=4;
    // Reset RND & RANDOMIZE state
    rnd_seed = 327680;
    rnd_seed_first = 327680; // Note: must contain the same value as rnd_seed
    // clear keyboard buffers
    sub__keyclear(NULL, 0);
}

void sub_run(qbs *f) {
    if (is_error_pending())
        return;

    // run program
    static qbs *str = NULL;
    if (str == NULL)
        str = qbs_new(0, 0);
    static qbs *strz = NULL;
    if (!strz)
        strz = qbs_new(0, 0);

    qbs_set(str, f);
    filepath_fix_directory(str);

#ifdef QB64_WINDOWS

    qbs_set(strz, qbs_add(str, qbs_new_txt_len("\0", 1)));
    if (WinExec((char *)strz->chr, SW_SHOWDEFAULT) > 31) {
        goto run_exit;
    } else {
        // 0-out of resources/memory
        // ERROR_BAD_FORMAT
        // ERROR_FILE_NOT_FOUND
        // ERROR_PATH_NOT_FOUND
        error(53);
        return; // file not found
    }

#else
    qbs_set(strz, qbs_add(str, qbs_new_txt_len("\0", 1)));
    system((char *)strz->chr);
    // success?
    goto run_exit;

#endif

// exit this program
run_exit:
    close_program = 1;
    end();
    exit(99); //<--this line should never actually be executed
}

#ifdef DEPENDENCY_ICON
void sub__icon(int32 handle_icon, int32 handle_window_icon, int32 passed) {
    if (is_error_pending()) {
        return;
    }

#    ifndef DEPENDENCY_CONSOLE_ONLY
    if ((passed & 1) && (passed & 2)) {
        GLUTEmu_WindowSetIcon(handle_icon, handle_window_icon);
    } else if (passed & 1) {
        GLUTEmu_WindowSetIcon(handle_icon, 0);
    } else if (passed & 2) {
        GLUTEmu_WindowSetIcon(0, handle_window_icon);
    } else {
        GLUTEmu_WindowSetIcon(0, 0);
    }
#    endif // DEPENDENCY_CONSOLE_ONLY
} // sub__icon
#endif // DEPENDENCY_ICON

int32 func__autodisplay() {
    return QB_BOOL(autodisplay);
}

void sub__autodisplay() {
    autodisplay = 1;
}

void sub__display() {
    if (screen_hide)
        return;

    // disable autodisplay (if enabled)
    if (autodisplay) {
        autodisplay = -1; // toggle request
        while (autodisplay)
            Sleep(1);
        return; // note: autodisplay is set to 0 after display() has been called so a second call to display() is unnecessary
    }
    display();
}

int32 func__exit() {
    exit_blocked = 1;
    static int32 x;
    x = exit_value;
    if (x)
        exit_value = 0;
    return x;
}

std::atomic<int32> display_called = 0;

void display_now() {
    if (autodisplay) {
        display_called = 0;
        while (!display_called)
            Sleep(1);
    } else {
        display();
    }
}

void chain_restorescreenstate(int32 i) {
    static int32 i32, i32b, i32c, x, x2;
    generic_get(i, -1, (uint8 *)&i32, 4);

    if (i32 == 256) {
        generic_get(i, -1, (uint8 *)&i32, 4);
        if (i32 != 0)
            qbg_screen(i32, 0, 0, 0, 0, 1);
        generic_get(i, -1, (uint8 *)&i32, 4);
        if (i32 == 258) {
            generic_get(i, -1, (uint8 *)&i32, 4);
            i32b = i32;
            generic_get(i, -1, (uint8 *)&i32, 4);
            qbsub_width(0, i32b, i32, 0, 0, 1 + 2);
            generic_get(i, -1, (uint8 *)&i32, 4);
        }
    }

    if (i32 == 257) {
        generic_get(i, -1, (uint8 *)&i32, 4);
        i32c = i32;
        generic_get(i, -1, (uint8 *)&i32, 4);
        i32b = i32;
        generic_get(i, -1, (uint8 *)&i32, 4);
        qbg_screen(func__newimage(i32b, i32, i32c, 1), 0, 0, 0, 0, 1);
        generic_get(i, -1, (uint8 *)&i32, 4);
    }

    if (i32 == 259) {
        generic_get(i, -1, (uint8 *)&i32, 4);
        sub__font(i32, 0, 0);
        generic_get(i, -1, (uint8 *)&i32, 4);
    }

    static img_struct *ix;
    static img_struct imgs;

    while (i32 == 260) {
        generic_get(i, -1, (uint8 *)&i32, 4);
        x = i32;
        qbg_screen(0, 0, x, 0, 0, 4 + 8); // switch to page (allocates the page)
        ix = &img[page[x]];
        generic_get(i, -1, ix->offset, ix->width * ix->height * ix->bytes_per_pixel);
        imgs = *ix;
        generic_get(i, -1, (uint8 *)ix, sizeof(img_struct));
        // revert specific data
        if (ix->font >= 32)
            ix->font = imgs.font;
        ix->offset = imgs.offset;
        ix->pal = imgs.pal;
        generic_get(i, -1, (uint8 *)&i32, 4);
    }

    if (i32 == 261) {
        generic_get(i, -1, (uint8 *)&i32, 4);
        i32b = i32;
        generic_get(i, -1, (uint8 *)&i32, 4);
        qbg_screen(0, 0, i32b, i32, 0, 4 + 8); // switch to correct active & visual pages
        generic_get(i, -1, (uint8 *)&i32, 4);
    }

    if (i32 == 262) {
        for (x = 0; x <= 255; x++) {
            generic_get(i, -1, (uint8 *)&i32, 4);
            sub__palettecolor(x, i32, 0, 1);
        }
        generic_get(i, -1, (uint8 *)&i32, 4);
    }

    // assume command #511("finished screen state") in i32
}

void chain_savescreenstate(int32 i) { // adds the screen state to file #i
    static int32 i32, x, x2;
    static img_struct *i0, *ix;
    i0 = &img[page[0]];

    if ((i0->offset > cmem) && (i0->offset < (cmem + 1114099))) { // cmem?[need to maintain cmem state]
        //[256][mode]
        i32 = 256;
        generic_put(i, -1, (uint8 *)&i32, 4);
        i32 = i0->compatible_mode;
        generic_put(i, -1, (uint8 *)&i32, 4);
        if (i0->text) {
            //[258][WIDTH:X][Y]
            i32 = 258;
            generic_put(i, -1, (uint8 *)&i32, 4);
            i32 = i0->width;
            generic_put(i, -1, (uint8 *)&i32, 4);
            i32 = i0->height;
            generic_put(i, -1, (uint8 *)&i32, 4);
        }
    } else {
        //[257][mode][X][Y]
        i32 = 257;
        generic_put(i, -1, (uint8 *)&i32, 4);
        i32 = i0->compatible_mode;
        generic_put(i, -1, (uint8 *)&i32, 4);
        i32 = i0->width;
        generic_put(i, -1, (uint8 *)&i32, 4);
        i32 = i0->height;
        generic_put(i, -1, (uint8 *)&i32, 4);
    }
    //[259][font] (standard fonts only)
    if (i0->font < 32) {
        i32 = 259;
        generic_put(i, -1, (uint8 *)&i32, 4);
        i32 = i0->font;
        generic_put(i, -1, (uint8 *)&i32, 4);
    }

    //[260][page][rawdata]
    // note: write page is done last to avoid having its values undone by the later page switch
    x2 = -1;
    for (x = 0; x < pages; x++) {
        if (page[x]) {
            if (page[x] != write_page_index) {
            save_write_page:
                ix = &img[page[x]];
                i32 = 260;
                generic_put(i, -1, (uint8 *)&i32, 4);
                i32 = x;
                generic_put(i, -1, (uint8 *)&i32, 4);
                generic_put(i, -1, ix->offset, ix->width * ix->height * ix->bytes_per_pixel);
                // save structure (specific parts will be reincorporated)
                generic_put(i, -1, (uint8 *)ix, sizeof(img_struct));
                if (x == x2)
                    break;
            } else
                x2 = x;
        }
    }
    if ((x2 != -1) && (x != x2)) {
        x = x2;
        goto save_write_page;
    }

    //[261][activepage][visualpage]
    i32 = 261;
    generic_put(i, -1, (uint8 *)&i32, 4);
    i32 = 0; // note: activepage could be a non-screenpage
    for (x = 0; x < pages; x++) {
        if (page[x] == write_page_index) {
            i32 = x;
            break;
        }
    }
    generic_put(i, -1, (uint8 *)&i32, 4);
    i32 = 0;
    for (x = 0; x < pages; x++) {
        if (page[x] == display_page_index) {
            i32 = x;
            break;
        }
    }
    generic_put(i, -1, (uint8 *)&i32, 4);

    //[262][256x32-bit color palette]
    if (i0->bytes_per_pixel != 4) {
        i32 = 262;
        generic_put(i, -1, (uint8 *)&i32, 4);
        for (x = 0; x <= 255; x++) {
            i32 = func__palettecolor(x, 0, 1);
            generic_put(i, -1, (uint8 *)&i32, 4);
        }
    }

    //[511](screen state finished)
    i32 = 511;
    generic_put(i, -1, (uint8 *)&i32, 4);

} // chain_savescreenstate

void sub_lock(int32 i, int64 start, int64 end, int32 passed) {
    if (is_error_pending())
        return;
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);

    // If the file has been opened for sequential input or output, LOCK and UNLOCK affect the entire file, regardless of the range specified by start& and end&.
    if (gfs->type > 2)
        passed = 0;

    if (passed & 1) {
        start--;
        if (start < 0) {
            error(5);
            return;
        }
        if (gfs->type == 1)
            start *= gfs->record_length;
    } else {
        start = -1;
    }

    if (passed & 2) {
        end--;
        if (end < 0) {
            error(5);
            return;
        }
        if (gfs->type == 1)
            end = end * gfs->record_length + gfs->record_length - 1;
    } else {
        end = start;
        if (gfs->type == 1)
            end = start + gfs->record_length - 1;
        if (!(passed & 1))
            end = -1;
    }

    int32 e;
    e = gfs_lock(i, start, end);
    if (e) {
        if (e == -2) {
            error(258);
            return;
        } // invalid handle
        if (e == -4) {
            error(5);
            return;
        } // illegal function call
        if (e == -7) {
            error(70);
            return;
        } // permission denied
        error(75);
        return; // assume[-9]: path/file access error
    }
}

void sub_unlock(int32 i, int64 start, int64 end, int32 passed) {
    if (is_error_pending())
        return;
    if (gfs_fileno_valid(i) != 1) {
        error(52);
        return;
    } // Bad file name or number
    i = gfs_get_fileno(i); // convert fileno to gfs index
    static gfs_file_struct *gfs;
    gfs = gfs_get_file_struct(i);

    // If the file has been opened for sequential input or output, LOCK and UNLOCK affect the entire file, regardless of the range specified by start& and end&.
    if (gfs->type > 2)
        passed = 0;

    if (passed & 1) {
        start--;
        if (start < 0) {
            error(5);
            return;
        }
        if (gfs->type == 1)
            start *= gfs->record_length;
    } else {
        start = -1;
    }

    if (passed & 2) {
        end--;
        if (end < 0) {
            error(5);
            return;
        }
        if (gfs->type == 1)
            end = end * gfs->record_length + gfs->record_length - 1;
    } else {
        end = start;
        if (gfs->type == 1)
            end = start + gfs->record_length - 1;
        if (!(passed & 1))
            end = -1;
    }

    int32 e;
    e = gfs_unlock(i, start, end);
    if (e) {
        if (e == -2) {
            error(258);
            return;
        } // invalid handle
        if (e == -4) {
            error(5);
            return;
        } // illegal function call
        if (e == -7) {
            error(70);
            return;
        } // permission denied
        error(75);
        return; // assume[-9]: path/file access error
    }
}

#include "libqb-cpp/screen-capture.cpp"

void sub__mapunicode(int32 unicode_code, int32 ascii_code) {
    if (is_error_pending())
        return;
    if ((unicode_code < 0) || (unicode_code > 65535)) {
        error(5);
        return;
    }
    if ((ascii_code < 0) || (ascii_code > 255)) {
        error(5);
        return;
    }
    codepage437_to_unicode16[ascii_code] = unicode_code;
}

int32 func__mapunicode(int32 ascii_code) {
    if (is_error_pending())
        return NULL;
    if ((ascii_code < 0) || (ascii_code > 255)) {
        error(5);
        return NULL;
    }
    return (codepage437_to_unicode16[ascii_code]);
}

int32 addone(int32 x) {
    return x + 1;
} // for testing purposes only

qbs *func__os() {
#ifdef QB64_WINDOWS
#    define QB64_OS_SYSTEM_STR "[WINDOWS]"
#elif defined(QB64_LINUX)
#    define QB64_OS_SYSTEM_STR "[LINUX]"
#elif defined(QB64_MACOSX)
#    define QB64_OS_SYSTEM_STR "[MACOSX]"
#else
#    define QB64_OS_SYSTEM_STR "[WASM]" // QB64_EMSCRIPTEN: libqb-common.h lets no other system through
#endif

#ifdef QB64_MACOSX
#    define QB64_OS_SYSTEM_EXTRA_STR "[LINUX]"
#else
#    define QB64_OS_SYSTEM_EXTRA_STR ""
#endif

#ifdef QB64_32
#    define QB64_OS_BITS_STR "[32BIT]"
#else
#    define QB64_OS_BITS_STR "[64BIT]"
#endif

#ifdef QB64_ARM
#    define QB64_OS_ARCH_STR "[ARM]"
#else
#    define QB64_OS_ARCH_STR ""
#endif

    // Have the compiler combine all our selections into one string
    return qbs_new_txt(QB64_OS_SYSTEM_STR QB64_OS_SYSTEM_EXTRA_STR QB64_OS_BITS_STR QB64_OS_ARCH_STR);
}

void key_update() {

    if (key_display_redraw) {
        key_display_redraw = 0;
        if (!key_display)
            return;
    } else {
        if (key_display == key_display_state)
            return;
        key_display_state = key_display;
    }

    // use display page 0
    static int32 olddest;
    olddest = func__dest();
    sub__dest(0);
    static img_struct *i;
    i = write_page;

    static int32 f, z, c, x2;

    // locate bottom-left
    // get current status
    static int32 cx, cy, holding, col1, col2;
    cx = i->cursor_x;
    cy = i->cursor_y;
    holding = i->holding_cursor;
    col1 = i->color;
    col2 = i->background_color;
    static int32 h, w;
    // calculate height & width in characters
    if (i->compatible_mode) {
        h = i->height / fontheight[i->font];
        if (fontwidth[i->font]) {
            w = i->width / fontwidth[i->font];
        } else {
            w = write_page->width;
        }
    } else {
        h = i->height;
        w = i->width;
    }
    i->cursor_x = 1;
    i->cursor_y = h;
    i->holding_cursor = 0;

    static qbs *str = NULL;
    if (!str)
        str = qbs_new(0, 0);
    static qbs *str2 = NULL;
    if (!str2)
        str2 = qbs_new(1, 0);

    // clear bottom row using background color
    if (i->text) {
        for (x2 = 1; x2 <= i->width; x2++) {
            str2->chr[0] = 32;
            qbs_print(str2, 0);
        }
        i->cursor_x = 1;
        i->cursor_y = h;
        i->holding_cursor = 0;
    } else {
        fast_boxfill(0, (i->cursor_y - 1) * fontheight[i->font], i->width - 1, i->cursor_y * fontheight[i->font] - 1, col2 | 0xFF000000);
    }

    if (!key_display)
        goto no_key;

    static int32 item_x, limit_x, row_limit, leeway_x;
    leeway_x = 0;
    if (i->compatible_mode) {
        if (fontwidth[i->font]) {
            item_x = w / 12;
            row_limit = item_x * 12;
            if (item_x < 8) { // cannot fit min. width
                item_x = 8;
                row_limit = (w / 8) * 8;
                if (item_x > w) {
                    item_x = w;
                    row_limit = w;
                } // can't even fit 1!
            }
        } else {
            leeway_x = fontheight[i->font];
            item_x = w / 12;
            row_limit = item_x * 12 - leeway_x;
            x2 = ((float)fontheight[i->font]) * 0.5; // estimate the average character width (it's OK for this to be wrong)
            if (item_x < (x2 * 8 + leeway_x)) {      // cannot fit min. width
                item_x = (x2 * 8 + leeway_x);
                row_limit = (w / (x2 * 8 + leeway_x)) * (x2 * 8 + leeway_x) - leeway_x;
                if (item_x > w) {
                    item_x = w;
                    row_limit = w - leeway_x;
                } // can't even fit 1!
            }
        }
    } else {
        item_x = w / 12;
        row_limit = item_x * 12;
        if (item_x < 8) { // cannot fit min. width
            item_x = 8;
            row_limit = (w / 8) * 8;
            if (item_x > w) {
                item_x = w;
                row_limit = w;
            } // can't even fit 1!
        }
    }

    static int32 final_chr, row_final_chr;

    row_final_chr = 0;
    for (f = 1; f <= 12; f++) {
        final_chr = 0;
        limit_x = f * item_x - leeway_x; // set new limit

        // relocate
        x2 = ((f - 1) * item_x) + 1;
        if (x2 >= row_limit) {
            row_final_chr = 1;
            goto done_f;
        }
        i->cursor_x = x2;

        // number string
        if (fontwidth[i->font]) {
            qbs_set(str, qbs_ltrim(qbs_str(f)));
        } else {
            qbs_set(str, qbs_add(qbs_ltrim(qbs_str(f)), qbs_new_txt(")")));
        }
        for (z = 0; z < str->len; z++) {
            if (i->cursor_x >= row_limit)
                row_final_chr = 1;
            if (i->cursor_x > limit_x)
                goto done_f;
            if (i->cursor_x >= limit_x)
                final_chr = 1;
            str2->chr[0] = str->chr[z];
            qbs_print(str2, 0);
            if (final_chr)
                goto done_f;
        }

        // text
        static int32 fi;
        fi = f;
        if (f > 10)
            fi = f - 11 + 30;
        if (onkey[fi].text) {
            qbs_set(str, onkey[fi].text);
            if (i->text) {
                if (i->background_color) {
                    i->color = 7;
                    i->background_color = 0;
                } else {
                    i->color = 0;
                    i->background_color = 7;
                }
            }
        } else {
            str->len = 0;
        }
        z = 0;
        while (i->cursor_x < limit_x) {
            static int32 c;

            if (z >= str->len) {
                if (!onkey[fi].text)
                    goto done_f;
                c = 32;
            } else {
                c = str->chr[z++];
            }

            if (i->cursor_x >= row_limit)
                row_final_chr = 1;
            if (i->cursor_x > limit_x)
                goto done_f;
            if (i->cursor_x >= limit_x)
                final_chr = 1;
            /*
                7->14
                8->254
                9->26
                10->60
                11->127
                12->22
                13->27
                28->16
                29->17
                30->24
                31->25
                KEY LIST puts spaces instead of non-printables
                QBASIC's KEY LIST differs from QBX in this regard
                CHR$(13) is also turned into a space in KEY LIST, even if it is at the end
            */
            if (c == 7)
                c = 14;
            if (c == 8)
                c = 254;
            if (c == 9)
                c = 26;
            if (c == 10)
                c = 60;
            if (c == 11)
                c = 127;
            if (c == 12)
                c = 22;
            if (c == 13)
                c = 27;
            if (c == 28)
                c = 16;
            if (c == 29)
                c = 17;
            if (c == 30)
                c = 24;
            if (c == 31)
                c = 25;
            str2->chr[0] = c;
            no_control_characters = 1;
            qbs_print(str2, 0);
            no_control_characters = 0;
            if (final_chr)
                goto done_f;
        }

    done_f:;
        i->color = col1;
        i->background_color = col2;
        if (row_final_chr)
            goto done_row;
    }
done_row:;

// revert status
no_key:
    i->cursor_x = cx;
    i->cursor_y = cy;
    i->holding_cursor = holding;
    i->color = col1;
    i->background_color = col2;
    sub__dest(olddest);
}

void key_on() {
    key_display = 1;
    key_update();
}

void key_off() {
    key_display = 0;
    key_update();
}

void key_list() {
    static img_struct *i;
    i = write_page;
    static int32 mono;
    mono = 1;
    if (!fontwidth[i->font])
        if (func__printwidth(qbs_new_txt(" "), NULL, NULL) != func__printwidth(qbs_new_txt(")"), NULL, NULL))
            mono = 0;
    static int32 f, fi;
    static qbs *str = NULL;
    if (!str)
        str = qbs_new(0, 0);
    for (f = 1; f <= 12; f++) {

        // F-number & spacer
        if (fontwidth[i->font]) {
            if (f < 10) {
                qbs_set(str, qbs_add(qbs_ltrim(qbs_str(f)), qbs_new_txt("  ")));
            } else {
                qbs_set(str, qbs_add(qbs_ltrim(qbs_str(f)), qbs_new_txt(" ")));
            }
        } else {
            if ((f < 10) && (mono == 1)) {
                qbs_set(str, qbs_add(qbs_ltrim(qbs_str(f)), qbs_new_txt(")  ")));
            } else {
                qbs_set(str, qbs_add(qbs_ltrim(qbs_str(f)), qbs_new_txt(") ")));
            }
        }
        qbs_set(str, qbs_add(qbs_new_txt("F"), str));

        // text
        fi = f;
        if (f > 10)
            fi = f - 11 + 30;
        if (onkey[fi].text) {
            qbs_print(str, 0);
            /*
                7->14
                8->254
                9->26
                10->60
                11->127
                12->22
                13->27
                28->16
                29->17
                30->24
                31->25
                KEY LIST puts spaces instead of non-printables
                QBASIC's KEY LIST differs from QBX in this regard
                CHR$(13) is also turned into a space in KEY LIST, even if it is at the end
            */
            str->len = 1;
            static int32 x, c;
            for (x = 0; x < onkey[fi].text->len; x++) {
                c = onkey[fi].text->chr[x];
                if ((c >= 7) && (c <= 13))
                    c = 32;
                if ((c >= 28) && (c <= 31))
                    c = 32;
                str->chr[0] = c;
                qbs_print(str, 0);
            }
            str->len = 0;
            qbs_print(str, 1);
        } else {
            qbs_print(str, 1);
        }

    } // f
}

void key_assign(int32 i, qbs *str) {
    if (onkey_assign_binding(i, str)) {
        key_display_redraw = 1;
        key_update();
    }
}

void sub_paletteusing(void *element, int32 bits) {
    // note: bits is either 16(INTEGER) or 32(LONG)
    if (is_error_pending())
        return;
    static byte_element_struct *ele;
    ele = (byte_element_struct *)element;
    static int16 *i16;
    i16 = (int16 *)ele->offset;
    static int32 *i32;
    i32 = (int32 *)ele->offset;
    if (write_page->bits_per_pixel == 32)
        goto error;
    static int32 last_color, i, c;
    last_color = write_page->mask;
    if (ele->length < ((bits / 8) * (last_color + 1)))
        goto error;
    if ((write_page->compatible_mode == 11) || (write_page->compatible_mode == 12) || (write_page->compatible_mode == 13) ||
        (write_page->compatible_mode == 256)) {
        if (bits == 16)
            goto error; // must be an array of type LONG in these modes
    }
    for (i = 0; i <= last_color; i++) {
        if (bits == 16) {
            c = *i16;
            i16++;
        } else {
            c = *i32;
            i32++;
        }
        if (c < -1)
            goto error;
        if (c != -1) {
            qbg_palette(i, c, 1);
            if (is_error_pending())
                return;
        }
    }
    return;
error:

    error(5);
}

extern int32 func__devices();

int32 func_stick(int32 i, int32 axis_group, int32 passed) {
    // note: range: 1-254 (127=neutral), top-left to bottom-right positive
    //             128 returned for unattached devices
    // QB64 extension: 'i' allows for joystick selection 0,1->JoyA, 2,3->JoyB, 4,5->JoyC, etc
    //                'axis_group' selects the pair of axes to read from, 1 is the default
    if (device_last == 0)
        func__devices(); // init device interface (if not already setup)
    if (passed) {
        if (axis_group < 1 || axis_group > 65535) {
            error(5);
            return 0;
        }
    } else {
        axis_group = 1;
    }
    if (i < 0 || i > 65535) {
        error(5);
        return 0;
    }
    static int32 di, axis, i2, v;
    static device_struct *d;
    static double f;
    axis = (i & 1) + (axis_group - 1) * 2;
    i = i >> 1;
    i2 = 0;
    for (di = 1; di <= device_last; di++) {
        d = &devices[di];
        if (d->type == 1) {
            if (i == i2) {
                if (axis < d->lastaxis) {
                    f = getDeviceEventAxisValue(d, d->queued_events - 1, axis);
                    if (f > -0.01 && f <= 0.01)
                        f = 0;
                    v = qbr_double_to_long(f * 127.0) + 127;
                    if (v > 254)
                        v = 254;
                    if (v < 1)
                        v = 1;
                    return v;
                } // axis valid
            }
            i2++;
        } // type==1
    } // di
    return 128;
}

int32 func_strig(int32 i, int32 controller, int32 passed) {
    // note: returns 0 or -1(true)
    // QB64 extension: 'i' refers to a button (b1,b1,b1,b1,b2,b2,b2,b2,b3,b3,b3,b3,b4,...)
    //                'controller' overrides the controller implied by 'i', 1 is the default
    if (device_last == 0)
        func__devices(); // init device interface (if not already setup)
    if (i < 0 || i > 65535) {
        error(5);
        return 0;
    }
    if (passed) {
        if (controller < 1 || controller > 65535) {
            error(5);
            return 0;
        }
    } else {
        controller = 1;
        if (i & 2) {
            controller = 2;
            i -= 2;
        }
    }
    static int32 di, button, method, c, v;
    static device_struct *d;
    button = (i >> 2) + 1;
    method = (i & 1) + 1; // 1=if pressed since last call, 2=currently down
    c = 1;
    for (di = 1; di <= device_last; di++) {
        d = &devices[di];
        if (d->type == 1) {
            if (c == controller) {
                if (button <= d->lastbutton) { // button exists
                    if (method == 1) {
                        // method 1: pressed since last call
                        if (button > 0 && button <= 256) {
                            if (d->STRIG_button_pressed[button - 1]) {
                                d->STRIG_button_pressed[button - 1] = 0;
                                return -1;
                            }
                        }
                        return 0;
                    } else {
                        // method 2: currently down
                        v = getDeviceEventButtonValue(d, d->queued_events - 1, button - 1);
                        if (v)
                            return -1;
                        else
                            return 0;
                    }
                } // button exists
            } // c==controller
            c++;
        } // type==1
    } // di
    return 0;
}

mem_block func__memimage(int32 i, int32 passed) {

    static mem_block b;

    if (is_error_pending())
        goto error;

    static int image_handle;

    static img_struct *im;
    if (passed) {
        if (i >= 0) {
            validatepage(i);
            im = &img[image_handle = page[i]];
            image_handle = -image_handle;
        } else {
            image_handle = i;
            i = -i;
            if (i >= nextimg) {
                error(258);
                goto error;
            }
            im = &img[i];
            if (!im->valid) {
                error(258);
                goto error;
            }
        }
    } else {
        im = write_page;
    }

    if (im->lock_id) {
        b.lock_offset = (ptrszint)im->lock_offset;
        b.lock_id = im->lock_id; // get existing tag
    } else {
        new_mem_lock();
        mem_lock_tmp->type = 2; // image
        b.lock_offset = (ptrszint)mem_lock_tmp;
        b.lock_id = mem_lock_id;
        im->lock_offset = (void *)mem_lock_tmp;
        im->lock_id = mem_lock_id; // create tag
    }

    b.offset = (ptrszint)im->offset;
    b.size = im->bytes_per_pixel * im->width * im->height;
    b.type = im->bytes_per_pixel + 128 + 1024 + 2048; // integer+unsigned+pixeltype
    b.elementsize = im->bytes_per_pixel;
    b.image = image_handle;

    return b;
error:
    b.offset = 0;
    b.size = 0;
    b.lock_offset = (ptrszint)mem_lock_base;
    b.lock_id = 1073741821; // set invalid lock
    b.type = 0;
    b.elementsize = 0;
    b.image = -1;
    return b;
}

static int64_t lastTick = 0;
static double deltaTick = 0;

#include "libqb-cpp/hardware-rendering.cpp"

qbs *func__readfile(qbs *filespec) {
    FILE *file;
    int len; // file handle; file length;
    qbs *namez;
    qbs *cont; // 0-term file name; file contents;

    namez = qbs_add(filespec, func_chr(0)); // add terminator
    filepath_fix_directory(namez);          // fix separators
    file = fopen((const char *)namez->chr, "rb");

    if (file) {
#ifdef QB64_WINDOWS
        _fseeki64(file, 0, SEEK_END); // end pos
        int64_t flen = _ftelli64(file); // = file length, past 2 GB too
#else
        fseeko(file, 0, SEEK_END); // end pos
        int64_t flen = ftello(file); // = file length, past 2 GB too
#endif
        if (flen < 0 || flen > INT32_MAX) { // longer than a string can be
            fclose(file);
            error(QB_ERROR_PATH_FILE_ACCESS_ERROR);
            return qbs_new_txt("");
        }
        len = (int)flen;
        rewind(file);             // rewind to start
        cont = qbs_new(len, 1);   // get new string for file contents
        fread(cont->chr, 1, len, file);
        if (ferror(file)) {
            error(QB_ERROR_PATH_FILE_ACCESS_ERROR); // something went wrong
            cont = qbs_new_txt("");                 // return empty on error
        }
        fclose(file);
        return cont;
    } else {
        error(QB_ERROR_FILE_NOT_FOUND); // most common when trying to read
        return qbs_new_txt("");         // return empty on error
    }
}

void sub__writefile(qbs *filespec, qbs *contents) {
    FILE *file; // file handle;
    qbs *namez; // 0-term file name;

    namez = qbs_add(filespec, func_chr(0)); // add terminator
    filepath_fix_directory(namez);          // fix separators
    file = fopen((const char *)namez->chr, "wb");

    if (file) {
        fwrite(contents->chr, 1, contents->len, file);
        if (ferror(file))
            error(QB_ERROR_PATH_FILE_ACCESS_ERROR); // something went wrong
        fclose(file);
    } else {
        error(QB_ERROR_PATH_NOT_FOUND); // most common when making a new file
    }
}

int32 func__scaledwidth() {
    return environment_2d__screen_scaled_width;
}

int32 func__scaledheight() {
    return environment_2d__screen_scaled_height;
}

extern void set_dynamic_info();

#ifdef QB64_WINDOWS
static bool isValidCygwinPipe(int fd) {
    HANDLE h = (HANDLE)_get_osfhandle(fd);
    if (h == INVALID_HANDLE_VALUE) {
        return false;
    }

    if (GetFileType(h) != FILE_TYPE_PIPE) {
        return false;
    }

    size_t size = 4096;
    std::vector<char> nameinfoBuf(sizeof(FILE_NAME_INFO) + sizeof(WCHAR) * size);
    FILE_NAME_INFO *nameinfo = reinterpret_cast<FILE_NAME_INFO *>(nameinfoBuf.data());

    if (GetFileInformationByHandleEx(h, FileNameInfo, nameinfo, size)) {
        nameinfo->FileName[nameinfo->FileNameLength / sizeof(WCHAR)] = L'\0';

        // When a valid pipe is found, disable buffering so that results are seen immediately
        if (wcsncmp(nameinfo->FileName, L"\\msys-", 6) == 0) {
            setbuf(stdout, NULL);
            setbuf(stderr, NULL);
            return true;
        } else if (wcsncmp(nameinfo->FileName, L"\\cygwin-", 8) == 0) {
            setbuf(stdout, NULL);
            setbuf(stderr, NULL);
            return true;
        }
    }

    return false;
}
#endif

int main(int argc, char *argv[]) {
    clock_init();

#ifdef QB64_WINDOWS
    // `isValidCygwinPipe()` checks for Cygwin-based stdout, which is good
    // enough to use directly. Otherwise we try to connect to the console we
    // were started from (if there is one).
    //
    // If we're a console program and `AttachConsole()` did not work then we
    // will end up spawning our own console.
    if (!isValidCygwinPipe(STDOUT_FILENO) && AttachConsole(ATTACH_PARENT_PROCESS)) {
        freopen("CONOUT$", "w", stdout);
        freopen("CONOUT$", "w", stderr);
    }
    // QB64Rust: a UTF-8 program's console shows UTF-8, and gets its code page back at the end (utf8-input, design D4)
    static UINT qb64rust_console_cp;
    if (qb64rust_strings_utf8 && (qb64rust_console_cp = GetConsoleOutputCP()) != 0 && qb64rust_console_cp != CP_UTF8) {
        SetConsoleOutputCP(CP_UTF8);
        atexit([] { SetConsoleOutputCP(qb64rust_console_cp); });
    }
#endif

    libqb_log_init();
    libqb_log_info("Program starting.");

#if defined(QB64_LINUX) && defined(X11)
    XInitThreads();
#endif

    static int32 i, i2, i3, i4;
    static uint8 c, c2, c3, c4;
    static int32 x, x2, x3, x4;
    static int32 y, y2, y3, y4;
    static int32 z, z2, z3, z4;
    static float f, f2, f3, f4;
    static uint8 *cp, *cp2, *cp3, *cp4;

    /********** Render State **********/
    render_state.dest = NULL;
    render_state.source = NULL;
    render_state.dest_handle = INVALID_HARDWARE_HANDLE;
    render_state.source_handle = INVALID_HARDWARE_HANDLE;
    render_state.view_mode = VIEW_MODE__UNKNOWN;
    render_state.use_alpha = ALPHA_MODE__UNKNOWN;
    render_state.depthbuffer_mode = DEPTHBUFFER_MODE__UNKNOWN;
    render_state.cull_mode = CULL_MODE__UNKNOWN;
    /********** Render State **********/

    for (i = 0; i <= 2; i++) {
        display_frame[i].state = DISPLAY_FRAME_STATE__EMPTY;
        display_frame[i].order = 0;
        display_frame[i].bgra = NULL;
        display_frame[i].w = 0;
        display_frame[i].h = 0;
        display_frame[i].bytes = 0;
    }

    set_dynamic_info();
    if (ScreenResize) {
        resize_snapback = false;
    }
    if (ScreenResizeScale) {
        resize_auto = ScreenResizeScale;
    }

    // setup lists
    special_handles = list_new(sizeof(special_handle_struct));
    stream_handles = list_new(sizeof(stream_struct));
    connection_handles = list_new(sizeof(connection_struct));

    hardware_img_handles = list_new_threadsafe(sizeof(hardware_img_struct));
    hardware_graphics_command_handles = list_new(sizeof(hardware_graphics_command_struct));

    if (screen_hide_startup)
        screen_hide = 1;

#ifdef QB64_WINDOWS
    if (console) {
        LPDWORD plist = (LPDWORD)malloc(1000);
        if (GetConsoleProcessList(plist, 256) == 1) {
            console_child = 1; // only this program is using the console
        }
    }
#endif

    onkey_init_default_bindings();

    ontimer[0].allocated = 1;
    ontimer[0].id = 0;
    ontimer[0].state = 0;
    ontimer[0].active = 0;

    fontwidth[8] = 8;
    fontwidth[14] = 8;
    fontwidth[16] = 8;
    fontheight[8] = 8;
    fontheight[14] = 14;
    fontheight[16] = 16;
    fontflags[8] = FONT_LOAD_MONOSPACE;
    fontflags[14] = FONT_LOAD_MONOSPACE;
    fontflags[16] = FONT_LOAD_MONOSPACE; // monospace flag
    fontwidth[8 + 1] = 8 * 2;
    fontwidth[14 + 1] = 8 * 2;
    fontwidth[16 + 1] = 8 * 2;
    fontheight[8 + 1] = 8;
    fontheight[14 + 1] = 14;
    fontheight[16 + 1] = 16;
    fontflags[8 + 1] = FONT_LOAD_MONOSPACE;
    fontflags[14 + 1] = FONT_LOAD_MONOSPACE;
    fontflags[16 + 1] = FONT_LOAD_MONOSPACE; // monospace flag

    memset(img, 0, IMG_BUFFERSIZE * sizeof(img_struct));
    x = newimg(); // reserve index 0
    img[x].valid = 0;
    x = newimg(); // reserve index 1
    img[x].valid = 0;

    memset(&cpu, 0, sizeof(cpu_struct));

    reg8[0] = &cpu.al;
    reg8[1] = &cpu.cl;
    reg8[2] = &cpu.dl;
    reg8[3] = &cpu.bl;
    reg8[4] = &cpu.ah;
    reg8[5] = &cpu.ch;
    reg8[6] = &cpu.dh;
    reg8[7] = &cpu.bh;

    reg16[0] = &cpu.ax;
    reg16[1] = &cpu.cx;
    reg16[2] = &cpu.dx;
    reg16[3] = &cpu.bx;
    reg16[4] = &cpu.sp;
    reg16[5] = &cpu.bp;
    reg16[6] = &cpu.si;
    reg16[7] = &cpu.di;

    reg32[0] = &cpu.eax;
    reg32[1] = &cpu.ecx;
    reg32[2] = &cpu.edx;
    reg32[3] = &cpu.ebx;
    reg32[4] = &cpu.esp;
    reg32[5] = &cpu.ebp;
    reg32[6] = &cpu.esi;
    reg32[7] = &cpu.edi;

    segreg[0] = &cpu.es;
    segreg[1] = &cpu.cs;
    segreg[2] = &cpu.ss;
    segreg[3] = &cpu.ds;
    segreg[4] = &cpu.fs;
    segreg[5] = &cpu.gs;

    for (i = 0; i < 32; i++)
        sub_file_print_spaces[i] = 32;

    mem_static_size = 1048576; // 1MEG
    mem_static = (uint8 *)malloc(mem_static_size);
    mem_static_pointer = mem_static;
    mem_static_limit = mem_static + mem_static_size;

    memset(&cmem[0], 0, sizeof(cmem));

    memset(&keyon[0], 0, sizeof(keyon));

    dblock = (ptrszint)&cmem + 1280; // 0:500h

    // define "nothing"
    cmem_sp -= 8;
    nothingvalue = (uint64 *)(dblock + cmem_sp);
    *nothingvalue = 0;
    nothingstring = qbs_new_cmem(0, 0);
    singlespace = qbs_new_cmem(1, 0);
    singlespace->chr[0] = 32;

    // Store _CWD$ for recall using _STARTDIR$
    FS_SaveStartDirectory();

// switch to directory of this EXE file
// http://stackoverflow.com/questions/1023306/finding-current-executables-path-without-proc-self-exe
#if defined(QB64_WINDOWS)
    static char *exepath = (char *)malloc(65536);
    GetModuleFileNameA(NULL, exepath, 65536);
    i = strlen(exepath);
    for (i2 = i - 1; i2 >= 0; i2--) {
        x = exepath[i2];
        if ((x == 92) || (x == 47) || (x == 58)) {
            if (x == 58)
                exepath[i2 + 1] = 0;
            else
                exepath[i2] = 0;
            break;
        }
    }
    chdir(exepath);
#elif defined(QB64_LINUX)
    {
        char pathbuf[65536];
        memset(pathbuf, 0, sizeof(pathbuf));
        readlink("/proc/self/exe", pathbuf, 65535);
        chdir(dirname(pathbuf));
    }
#elif defined(QB64_MACOSX)
    {
        char pathbuf[65536];
        uint32_t pathbufsize = sizeof(pathbuf);
        _NSGetExecutablePath(pathbuf, &pathbufsize);
        chdir(dirname(pathbuf));
    }
#endif

    unknown_opcode_mess = qbs_new(0, 0);
    qbs_set(unknown_opcode_mess, qbs_new_txt_len("Unknown Opcode (  )\0", 20));

    command_initialize(argc, argv);

    // Note: This call also instantiates the GLUTEmu singleton on the main thread.
    keyboard_update_shift_state();
    keyboard_clear_keyhit_buffer();

    // init fake keyb. cyclic buffer
    cmem[0x41a] = 30;
    cmem[0x41b] = 0; // head
    cmem[0x41c] = 30;
    cmem[0x41d] = 0; // tail

    std::ifstream fh;

    // default 256 color palette
    memcpy(&palette_256, &file_qb64_pal[0], file_qb64_pal_len);
    for (i = 0; i < 256; i++)
        palette_256[i] |= 0xFF000000;

    // default EGA(64) color palette
    memcpy(&palette_64, &file_qb64ega_pal[0], file_qb64ega_pal_len);
    for (i = 0; i < 64; i++)
        palette_64[i] |= 0xFF000000;

    // manually set screen 10 palette
    pal_mode10[0][0] = 0;
    pal_mode10[0][1] = 0;
    pal_mode10[0][2] = 0;
    pal_mode10[0][3] = 0x808080;
    pal_mode10[0][4] = 0x808080;
    pal_mode10[0][5] = 0x808080;
    pal_mode10[0][6] = 0xFFFFFF;
    pal_mode10[0][7] = 0xFFFFFF;
    pal_mode10[0][8] = 0xFFFFFF;
    pal_mode10[1][0] = 0;
    pal_mode10[1][1] = 0x808080;
    pal_mode10[1][2] = 0xFFFFFF;

    pal_mode10[1][3] = 0;
    pal_mode10[1][4] = 0x808080;
    pal_mode10[1][5] = 0xFFFFFF;
    pal_mode10[1][6] = 0;
    pal_mode10[1][7] = 0x808080;
    pal_mode10[1][8] = 0xFFFFFF;

    // 8x8 character set
    memcpy(&charset8x8, &file_charset8_raw[0], file_charset8_raw_len);

    // 8x16 character set
    memcpy(&charset8x16, &file_chrset16_raw[0], file_chrset16_raw_len);

    qbg_screen(0, NULL, NULL, NULL, NULL, 1);
    width8050switch = 1; // reaffirm switch reset by above command

    if (console) {
        console_image = func__newimage(80, 25, 0, 0);
        i = -console_image;
        img[i].console = 1;
    }

    // setup default _DEVICE(s)
    i = 0;

    // keyboard
    i++;
    devices[i].type = DEVICETYPE_KEYBOARD;
    devices[i].name = strdup("[KEYBOARD][BUTTON]"); // TODO: when re-writing game_controller.cpp use std::string
    devices[i].lastbutton = 512;
    devices[i].description = "Keyboard";
    setupDevice(&devices[i]);

    // mouse
    i++;
    devices[i].type = DEVICETYPE_MOUSE;
    devices[i].name = strdup("[MOUSE][BUTTON][AXIS][WHEEL]"); // TODO: when re-writing game_controller.cpp use std::string
    devices[i].lastbutton = Mouse_MaxSupportedButtons;        // buttons 1-8 (left, middle, right, +5 extras)
    devices[i].lastaxis = 2;
    devices[i].lastwheel = 4; // wheels 0/1 = raw motion, 2/3 = vertical/horizontal scroll
    devices[i].description = "Mouse";
    setupDevice(&devices[i]);

    device_last = i;

#ifdef DEPENDENCY_DEVICEINPUT
    QB64_GAMEPAD_INIT();
#endif

    libqb_http_init();

    libqb_glut_presetup();

    struct libqb_thread *qbmain = libqb_thread_new();
    libqb_thread_start(qbmain, QBMAIN, NULL);

    struct libqb_thread *timer = libqb_thread_new();
    libqb_thread_start(timer, TIMERTHREAD, NULL);

    lock_display_required = 1;

    libqb_start_main_thread();

    libqb_log_trace("Main thread exited");

    return 0; // Should never get here
}

// ###################### Main Loop ####################
void MAIN_LOOP(void *unused) {

    int32 update = 0; // 0=update input,1=update display

main_loop:

#ifdef DEPENDENCY_DEVICEINPUT
#    ifndef QB64_MACOSX
    QB64_GAMEPAD_POLL();
#    endif
#endif

    if (lock_mainloop == 1) {
        lock_mainloop = 2;
        while (lock_mainloop == 2)
            Sleep(1);
    }

    if (exit_value) {
        if (!exit_blocked)
            goto end_program;
    }

    // update timer bytes in cmem
    uint64_t cmem_ticks;

    cmem_ticks = (uint64_t)(func_timer(0.001, 1) * 1000);

    // make timer value loop after midnight
    // note: there are 86400000 milliseconds in 24hrs(1 day)
    cmem_ticks %= 86400000;
    cmem_ticks = ((double)cmem_ticks) * 0.0182;
    cmem[0x46c] = cmem_ticks & 255;
    cmem[0x46d] = (cmem_ticks >> 8) & 255;
    cmem[0x46e] = (cmem_ticks >> 16) & 255;
    // note: a discrepancy exists of unknown cause

    if (shell_call_in_progress) {
        if (shell_call_in_progress != -1) {
            shell_call_in_progress = -1;
            goto update_display_only;
        }
        Sleep(64);
        goto main_loop;
    }

    Sleep(15);
    vertical_retrace_happened = 1;
    vertical_retrace_in_progress = 1;
    Sleep(1);

    if (close_program) {
        lock_mainloop = 2; // report mainloop as locked so that any process waiting for a successful lock can continue
        goto end_program;
    }

    snd_update();

    update ^= 1; // toggle update

    if (!lprint) { // not currently performing an LPRINT operation
        lprint_locked = 1;
        if (lprint_buffered) {
            if (std::fabs(func_timer(0.001, 1) - lprint_last) >= 10.0) { // 10 seconds elapsed since last LPRINT operation
                sub__printimage(lprint_image);
                lprint_buffered = 0;
                static int32 old_dest;
                old_dest = func__dest();
                sub__dest(lprint_image);
                sub_cls(NULL, 15, 2);
                sub__dest(old_dest);
            }
        }
        lprint_locked = 0;
    }

    // note: this mainloop loops with breaks of 16ms, display is toggled every 2nd loop
    // update display?
    if (update == 1) {
    update_display_only:
        if (autodisplay)
            display(); // occurs every 32ms or 31.25 times per second
        frame++;       //~32 fps
    } // update==1

    vertical_retrace_in_progress = 0;

    if (shell_call_in_progress)
        goto main_loop;

    if (update == 0) {

        static int32 scancode;
        static const uint8 QBVK_2_scancode[] = {
            0,  0,  0,  0,  0,   0,   0,  0,  14, 15, 0,  0,  0,  28, 0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  1,  0,  0,  0,   0,  57, 0,  0,  0,
            0,  0,  0,  40, 0,   0,   0,  0,  51, 12, 52, 53, 11, 2,  3,  4,  5,  6,  7,  8,  9,  10, 0,  39, 0,  13, 0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  26, 43, 27, 0,  0,  41, 30, 48, 46, 32, 18, 33,  34, 35, 23, 36, 37,
            38, 50, 49, 24, 25,  16,  19, 31, 20, 22, 47, 17, 45, 21, 44, 0,  0,  0,  0,  83, 0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  82,  79,  80, 81, 75, 76, 77, 71, 72, 73, 83, 53, 55, 74, 78, 28, 0,  72, 80, 77, 75, 82, 71, 79, 73, 81, 59,  60, 61, 62, 63, 64,
            65, 66, 67, 68, 133, 134, 0,  0,  0,  0,  0,  0,  69, 58, 70, 54, 42, 29, 29, 56, 56, 0,  0,  91, 92, 0,  0,  0,  0,  55, 197, 93, 0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,  0,   0,  0,  0,  0,  0,
            0,  0,  0,  0,  0,   0,   0,  0,  0,  0,  0,  0,  0,  0,  0,  0};

        if (shell_call_in_progress)
            goto main_loop;

    } // update==0

    goto main_loop;

end_program:
    stop_program = 1;
    qbevent = 1;
    while (exit_ok != 3)
        Sleep(16);

    if (lprint_buffered) {
        sub__printimage(lprint_image); // print any pending content
    }

    // close all open files
    sub_close(NULL, 0);

    libqb_http_stop();

// shutdown device interface
#ifdef DEPENDENCY_DEVICEINPUT
    QB64_GAMEPAD_SHUTDOWN();
#endif

    libqb_exit(exit_code);
}

// used to preserve the previous frame's content for comparison/reuse purposes
uint8 *pixeldata = (uint8 *)malloc(1);
int32 pixeldatasize = 1;
uint32 paldata[256];

// note: temporarily swapping a source palette is far more efficient than converting the resulting image pixels
void swap_paldata_BGRA_with_RGBA() {
    static uint32 col;
    static uint32 *pos;
    pos = (uint32 *)&paldata[0];
    static int32 pixels;
    pixels = 256;
    while (pixels--) {
        col = *pos;
        *pos++ = (col & 0xFF00FF00) | ((col & 0xFF0000) >> 16) | ((col & 0x0000FF) << 16);
    }
}


void GLUT_EXIT_FUNC() {
    GLUTEmu_WindowSetShouldClose(false);
    exit_value |= 1;
}
