// QB64Rust's own file, not QB64pe's. See qb64rust-utf8.h.
#include "libqb-common.h"

#include "qb64rust-utf8.h"
#include <cstdio>

#ifdef QB64_WINDOWS
#    include <windows.h>
#endif

int32_t qb64rust_strings_utf8 = 0;

// The code point of each byte 128 to 255 of code page 437. A unit test of crates/codegen-cpp compares it with
// cp437.rs. Not codepage437_to_unicode16, which _MAPUNICODE changes.
static const uint16_t qb64rust_cp437_high[128] = {
    199, 252, 233, 226, 228, 224, 229, 231, 234, 235, 232, 239, 238, 236, 196, 197,
    201, 230, 198, 244, 246, 242, 251, 249, 255, 214, 220, 162, 163, 165, 8359, 402,
    225, 237, 243, 250, 241, 209, 170, 186, 191, 8976, 172, 189, 188, 161, 171, 187,
    9617, 9618, 9619, 9474, 9508, 9569, 9570, 9558, 9557, 9571, 9553, 9559, 9565, 9564, 9563, 9488,
    9492, 9524, 9516, 9500, 9472, 9532, 9566, 9567, 9562, 9556, 9577, 9574, 9568, 9552, 9580, 9575,
    9576, 9572, 9573, 9561, 9560, 9554, 9555, 9579, 9578, 9496, 9484, 9608, 9604, 9612, 9616, 9600,
    945, 223, 915, 960, 931, 963, 181, 964, 934, 920, 937, 948, 8734, 966, 949, 8745,
    8801, 177, 8805, 8804, 8992, 8993, 247, 8776, 176, 8729, 183, 8730, 8319, 178, 9632, 160,
};

// The symbols the screen draws for the bytes 1 to 31 and 127: code point, byte.
static const uint16_t qb64rust_cp437_symbols[32][2] = {
    {9786, 1}, {9787, 2}, {9829, 3}, {9830, 4}, {9827, 5}, {9824, 6}, {8226, 7}, {9688, 8},
    {9675, 9}, {9689, 10}, {9794, 11}, {9792, 12}, {9834, 13}, {9835, 14}, {9788, 15}, {9658, 16},
    {9668, 17}, {8597, 18}, {8252, 19}, {182, 20}, {167, 21}, {9644, 22}, {8616, 23}, {8593, 24},
    {8595, 25}, {8594, 26}, {8592, 27}, {8735, 28}, {8596, 29}, {9650, 30}, {9660, 31}, {8962, 127},
};

uint32_t qb64rust_utf8_next(const uint8_t *s, int32_t len, int32_t i, int32_t *step) {
    *step = 1;
    uint32_t b = s[i];
    if (b < 0x80)
        return b;
    int32_t n;
    uint32_t lo = 0x80, hi = 0xBF, cp;
    if (b >= 0xC2 && b <= 0xDF) {
        n = 2;
        cp = b & 0x1F;
    } else if (b >= 0xE0 && b <= 0xEF) {
        n = 3;
        cp = b & 0x0F;
        if (b == 0xE0)
            lo = 0xA0; // longer than needed
        if (b == 0xED)
            hi = 0x9F; // a surrogate
    } else if (b >= 0xF0 && b <= 0xF4) {
        n = 4;
        cp = b & 0x07;
        if (b == 0xF0)
            lo = 0x90; // longer than needed
        if (b == 0xF4)
            hi = 0x8F; // above 1114111
    } else {
        return 65533;
    }
    if (len - i < n)
        return 65533;
    for (int32_t k = 1; k < n; k++) {
        uint32_t c = s[i + k];
        if (c < lo || c > hi)
            return 65533;
        lo = 0x80;
        hi = 0xBF;
        cp = (cp << 6) | (c & 0x3F);
    }
    *step = n;
    return cp;
}

int32_t qb64rust_cp437_code(int32_t b) {
    b &= 255;
    return b < 128 ? b : qb64rust_cp437_high[b - 128];
}

int32_t qb64rust_cp437_byte(uint32_t cp) {
    if (cp < 128)
        return (int32_t)cp;
    for (int32_t b = 0; b < 128; b++)
        if (qb64rust_cp437_high[b] == cp)
            return b + 128;
    for (int32_t k = 0; k < 32; k++)
        if (qb64rust_cp437_symbols[k][0] == cp)
            return qb64rust_cp437_symbols[k][1];
    return -1;
}

int32_t qb64rust_cp437_of(uint32_t cp) {
    int32_t b = qb64rust_cp437_byte(cp);
    return b < 0 ? 63 : b;
}

uint32_t qb64rust_font_code(uint32_t cp) {
    if (cp >= 32 && cp != 127)
        return cp;
    for (int32_t k = 0; k < 32; k++)
        if (qb64rust_cp437_symbols[k][1] == cp)
            return qb64rust_cp437_symbols[k][0];
    return cp;
}

void qb64rust_utf8_to_utf32(const uint8_t *s, int32_t len, std::u32string &out) {
    out.clear();
    int32_t step;
    for (int32_t i = 0; i < len; i += step)
        out.push_back((char32_t)qb64rust_utf8_next(s, len, i, &step));
}

int32_t qb64rust_utf8_put(uint32_t cp, uint8_t *out) {
    if ((cp >= 0xD800 && cp <= 0xDFFF) || cp > 0x10FFFF)
        cp = 65533;
    if (cp < 0x80) {
        out[0] = (uint8_t)cp;
        return 1;
    }
    if (cp < 0x800) {
        out[0] = (uint8_t)(0xC0 | (cp >> 6));
        out[1] = (uint8_t)(0x80 | (cp & 0x3F));
        return 2;
    }
    if (cp < 0x10000) {
        out[0] = (uint8_t)(0xE0 | (cp >> 12));
        out[1] = (uint8_t)(0x80 | ((cp >> 6) & 0x3F));
        out[2] = (uint8_t)(0x80 | (cp & 0x3F));
        return 3;
    }
    out[0] = (uint8_t)(0xF0 | (cp >> 18));
    out[1] = (uint8_t)(0x80 | ((cp >> 12) & 0x3F));
    out[2] = (uint8_t)(0x80 | ((cp >> 6) & 0x3F));
    out[3] = (uint8_t)(0x80 | (cp & 0x3F));
    return 4;
}

void qb64rust_utf16_to_utf8(const uint16_t *s, int32_t len, std::string &out) {
    uint8_t bytes[4];
    for (int32_t i = 0; i < len; i++) {
        uint32_t cp = s[i];
        if (cp == 13 && i + 1 < len && s[i + 1] == 10)
            continue; // "\r\n" is "\n"
        if (cp >= 0xD800 && cp <= 0xDBFF && i + 1 < len && s[i + 1] >= 0xDC00 && s[i + 1] <= 0xDFFF) {
            cp = 0x10000 + ((cp - 0xD800) << 10) + (s[i + 1] - 0xDC00);
            i++;
        }
        int32_t n = qb64rust_utf8_put(cp, bytes); // a surrogate alone is 65533
        out.append((const char *)bytes, n);
    }
}

int qb64rust_stdin_getc() {
#ifdef QB64_WINDOWS
    fflush(stdout); // a prompt in a pipe is there before its answer is waited for (D-132)
    static std::string pending; // the bytes of the line read last, not yet given
    static size_t next = 0;
    static bool ended = false; // once the input has ended, it stays ended, as fgetc's end-of-file flag does
    DWORD mode;
    HANDLE in = GetStdHandle(STD_INPUT_HANDLE);
    if (qb64rust_strings_utf8 && GetConsoleMode(in, &mode)) {
        while (next >= pending.size()) {
            pending.clear();
            next = 0;
            if (ended)
                return EOF;
            uint16_t units[1024];
            DWORD got = 0;
            if (!ReadConsoleW(in, units, 1024, &got, NULL) || got == 0) {
                ended = true;
                return EOF;
            }
            qb64rust_utf16_to_utf8(units, (int32_t)got, pending);
            if (!pending.empty() && pending[0] == 26) {
                // Ctrl+Z alone ends the input, as fgetc's text mode does; the rest of its line is not given
                pending.clear();
                ended = true;
                return EOF;
            }
        }
        return (uint8_t)pending[next++];
    }
#endif
    return fgetc(stdin);
}
