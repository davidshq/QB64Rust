// Header of verification\v79_b1_library_param_proc_name.bas, which names it in two blocks.
#pragma once
#include <stdint.h>
static int32_t v79_saved = 0;
static float Wrap(float v) { return v * 2; }
static void SetWrap(int32_t w) { v79_saved = w; }
static int32_t GetWrap(int32_t twice) { return twice ? v79_saved * 2 : v79_saved; }
