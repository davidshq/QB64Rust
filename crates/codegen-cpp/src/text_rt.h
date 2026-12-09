// The characters of a string (OpenSpec change utf8-strings, designs D4 and D5): `FOR EACH` over a string and the
// standard module Text. The code generator writes `qbr_text_utf8` before this header: 1 when the program's strings
// hold UTF-8, 0 when they hold code page 437. In a code page 437 program a character is one byte, and its code point
// is the one of the code page 437 character (qbr_cp437). In a UTF-8 program a byte that starts no valid sequence is
// one character, U+FFFD, as in Go's loop over a string: a byte that starts no sequence, a sequence cut short, an
// encoding longer than needed, a surrogate and a number above 1114111.

// The code point of each byte of code page 437. A unit test of crates/codegen-cpp compares it with cp437.rs.
static const int32 qbr_cp437[256] = {
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    199, 252, 233, 226, 228, 224, 229, 231, 234, 235, 232, 239, 238, 236, 196, 197,
    201, 230, 198, 244, 246, 242, 251, 249, 255, 214, 220, 162, 163, 165, 8359, 402,
    225, 237, 243, 250, 241, 209, 170, 186, 191, 8976, 172, 189, 188, 161, 171, 187,
    9617, 9618, 9619, 9474, 9508, 9569, 9570, 9558, 9557, 9571, 9553, 9559, 9565, 9564, 9563, 9488,
    9492, 9524, 9516, 9500, 9472, 9532, 9566, 9567, 9562, 9556, 9577, 9574, 9568, 9552, 9580, 9575,
    9576, 9572, 9573, 9561, 9560, 9554, 9555, 9579, 9578, 9496, 9484, 9608, 9604, 9612, 9616, 9600,
    945, 223, 915, 960, 931, 963, 181, 964, 934, 920, 937, 948, 8734, 966, 949, 8745,
    8801, 177, 8805, 8804, 8992, 8993, 247, 8776, 176, 8729, 183, 8730, 8319, 178, 9632, 160,
};

// The symbols the screen draws for the bytes 1 to 31 and 127, which the way back also takes: code point, byte.
static const int32 qbr_cp437_symbols[32][2] = {
    {9786, 1}, {9787, 2}, {9829, 3}, {9830, 4}, {9827, 5}, {9824, 6}, {8226, 7}, {9688, 8},
    {9675, 9}, {9689, 10}, {9794, 11}, {9792, 12}, {9834, 13}, {9835, 14}, {9788, 15}, {9658, 16},
    {9668, 17}, {8597, 18}, {8252, 19}, {182, 20}, {167, 21}, {9644, 22}, {8616, 23}, {8593, 24},
    {8595, 25}, {8594, 26}, {8592, 27}, {8735, 28}, {8596, 29}, {9650, 30}, {9660, 31}, {8962, 127},
};

// The code point of the character at the byte position `pos` (from 1) of the `n` bytes at `s`, and in `*step` the
// number of bytes it takes. A position outside the bytes gives 0 and a step of 1. The module Text calls it through a
// DECLARE LIBRARY block with no library name, which passes a STRING as `(char*)(s)->chr`, its bytes with no length,
// zero bytes included: so each helper the module calls takes the length too. `utf8` is 1 to read UTF-8, 0 to read
// code page 437; qbr_text_next reads the program's strings.
static int32 qbr_text_next_in(const char *s, int32 n, int32 pos, int32 *step, int32 utf8) {
    *step = 1;
    if (pos < 1 || pos > n)
        return 0;
    const uint8 *p = (const uint8 *)s + (pos - 1);
    int32 left = n - (pos - 1);
    uint32 b = p[0];
    if (!utf8)
        return qbr_cp437[b];
    if (b < 0x80)
        return (int32)b;
    int32 len;
    uint32 lo = 0x80, hi = 0xBF, cp;
    if (b >= 0xC2 && b <= 0xDF) {
        len = 2;
        cp = b & 0x1F;
    } else if (b >= 0xE0 && b <= 0xEF) {
        len = 3;
        cp = b & 0x0F;
        if (b == 0xE0)
            lo = 0xA0; // longer than needed
        if (b == 0xED)
            hi = 0x9F; // a surrogate
    } else if (b >= 0xF0 && b <= 0xF4) {
        len = 4;
        cp = b & 0x07;
        if (b == 0xF0)
            lo = 0x90; // longer than needed
        if (b == 0xF4)
            hi = 0x8F; // above 1114111
    } else {
        return 65533;
    }
    if (left < len)
        return 65533;
    for (int32 i = 1; i < len; i++) {
        uint32 c = p[i];
        if (c < lo || c > hi)
            return 65533;
        lo = 0x80;
        hi = 0xBF;
        cp = (cp << 6) | (c & 0x3F);
    }
    *step = len;
    return (int32)cp;
}

static int32 qbr_text_next(const char *s, int32 n, int32 pos, int32 *step) {
    return qbr_text_next_in(s, n, pos, step, qbr_text_utf8);
}

// The bytes of the code point `cp` in UTF-8 (`utf8` 1) or code page 437 (0), the first in the lowest 8 bits, and
// in `*count` how many there are. A code point the encoding cannot hold gives a count of 0: in code page 437 one no
// byte stands for, in UTF-8 a surrogate or a number outside 0 to 1114111. qbr_text_encode is for the program's
// strings.
static int32 qbr_text_encode_in(int32 cp, int32 *count, int32 utf8) {
    *count = 0;
    if (cp < 0)
        return 0;
    if (!utf8) {
        if (cp < 128) {
            *count = 1;
            return cp;
        }
        for (int32 b = 128; b < 256; b++)
            if (qbr_cp437[b] == cp) {
                *count = 1;
                return b;
            }
        for (int32 i = 0; i < 32; i++)
            if (qbr_cp437_symbols[i][0] == cp) {
                *count = 1;
                return qbr_cp437_symbols[i][1];
            }
        return 0;
    }
    if (cp < 0x80) {
        *count = 1;
        return cp;
    }
    if (cp < 0x800) {
        *count = 2;
        return (0xC0 | (cp >> 6)) | ((0x80 | (cp & 0x3F)) << 8);
    }
    if (cp >= 0xD800 && cp <= 0xDFFF)
        return 0;
    if (cp < 0x10000) {
        *count = 3;
        return (0xE0 | (cp >> 12)) | ((0x80 | ((cp >> 6) & 0x3F)) << 8) | ((0x80 | (cp & 0x3F)) << 16);
    }
    if (cp > 0x10FFFF)
        return 0;
    *count = 4;
    return (int32)((uint32)(0xF0 | (cp >> 18)) | ((uint32)(0x80 | ((cp >> 12) & 0x3F)) << 8) |
                   ((uint32)(0x80 | ((cp >> 6) & 0x3F)) << 16) | ((uint32)(0x80 | (cp & 0x3F)) << 24));
}

static int32 qbr_text_encode(int32 cp, int32 *count) {
    return qbr_text_encode_in(cp, count, qbr_text_utf8);
}

// The code point of the code page 437 byte `b`.
static int32 qbr_text_cp437_code(int32 b) {
    return qbr_cp437[b & 255];
}

// The number of characters of the `n` bytes at `s`, and the number of bytes of its first `chars` characters (all of
// them when it has fewer).
static int32 qbr_text_chars(const char *s, int32 n) {
    if (!qbr_text_utf8)
        return n;
    int32 count = 0, pos = 1, step;
    while (pos <= n) {
        qbr_text_next(s, n, pos, &step);
        pos += step;
        count++;
    }
    return count;
}

static int32 qbr_text_offset(const char *s, int32 n, int32 chars) {
    int32 pos = 1, step;
    while (chars > 0 && pos <= n) {
        qbr_text_next(s, n, pos, &step);
        pos += step;
        chars--;
    }
    return pos - 1;
}

// Whether the `n` bytes at `s` are all characters: -1 or 0. Every byte is one in a code page 437 program.
static int32 qbr_text_valid(const char *s, int32 n) {
    int32 pos = 1, step;
    while (pos <= n) {
        if (qbr_text_next(s, n, pos, &step) == 65533 && step == 1)
            return 0;
        pos += step;
    }
    return -1;
}

// The three operations of a loop over a string (the IR's Text): the number of characters, and the code point and
// byte count of the character at a position.
static int32 qbr_text_count(qbs *s) {
    return qbr_text_chars((const char *)s->chr, s->len);
}

static int32 qbr_text_code(qbs *s, int32 pos) {
    int32 step;
    return qbr_text_next((const char *)s->chr, s->len, pos, &step);
}

static int32 qbr_text_len(qbs *s, int32 pos) {
    int32 step;
    qbr_text_next((const char *)s->chr, s->len, pos, &step);
    return step;
}
