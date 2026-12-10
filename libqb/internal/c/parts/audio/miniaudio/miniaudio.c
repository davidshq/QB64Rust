#include "../extras/stb/stb_vorbis.h"

// Due to the way miniaudio links to macOS frameworks at runtime, the application may not pass Apple's notarization process. :(
// So, we will avoid runtime linking on macOS. See this discussion for more info: https://github.com/mackron/miniaudio/issues/203
#ifdef __APPLE__
#    define MA_NO_RUNTIME_LINKING
#endif
// QB64Rust: the wasm target (wasm-window): Web Audio's objects exist only on the page's main thread, and libqb starts sound
// from a worker, so each EM_ASM block of the Web Audio backend runs on the main thread (MAIN_THREAD_EM_ASM).
#if defined(__EMSCRIPTEN__) && defined(__EMSCRIPTEN_PTHREADS__)
#    include <emscripten/emscripten.h>
#    undef EM_ASM
#    define EM_ASM MAIN_THREAD_EM_ASM
#    undef EM_ASM_INT
#    define EM_ASM_INT MAIN_THREAD_EM_ASM_INT
#endif
#define MINIAUDIO_IMPLEMENTATION
#include "miniaudio.h"
