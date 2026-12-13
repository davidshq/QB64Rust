// QB64Rust: the attribute byte of a SCREEN 0 character, which COLOR (screen.cpp) and PRINT (text-output.cpp) write.

#pragma once

#include <cstdint>

extern int32_t H3C0_blink_enable; // libqb.cpp: _BLINK ON or OFF

// SCREEN 0 attribute byte: bit 7 is blink with _BLINK ON, but the fourth
// background-color bit with _BLINK OFF. Preserve the QB45-style COLOR
// foreground bit 4 in either mode; when blinking is off, also accept
// background bit 3 directly (the two encodings are combined with OR).
static inline uint8_t screen0_color_attribute(uint32_t foreground, uint32_t background) {
    uint32_t attribute = (foreground & 0x0F) | ((background & 0x07) << 4);
    attribute |= (foreground & 0x10) << 3; // Legacy blink / bright background.
    if (!H3C0_blink_enable)
        attribute |= (background & 0x08) << 4; // New direct bright background.
    return (uint8_t)attribute;
}
