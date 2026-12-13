// The characters of a string (OpenSpec change utf8-strings, designs D4 and D5): `FOR EACH` over a string and the
// standard module Text. The code generator writes `qbr_text_utf8` before this header: 1 when the program's strings
// hold UTF-8, 0 when they hold code page 437. In a code page 437 program a character is one byte, and its code point
// is the one of the code page 437 character. In a UTF-8 program a byte that starts no valid sequence is one character,
// U+FFFD, as in Go's loop over a string: a byte that starts no sequence, a sequence cut short, an encoding longer than
// needed, a surrogate and a number above 1114111. The decoder and the code page 437 table are libqb's, in this
// project's own file qb64rust-utf8.cpp (libqb/internal/c/libqb/src), which the screen reads too.

#include "qb64rust-utf8.h"

// The code point of the character at the byte position `pos` (from 1) of the `n` bytes at `s`, and in `*step` the
// number of bytes it takes. A position outside the bytes gives 0 and a step of 1. The module Text calls it through a
// DECLARE LIBRARY block with no library name, which passes a STRING as `(char*)(s)->chr`, its bytes with no length,
// zero bytes included: so each helper the module calls takes the length too. `utf8` is 1 to read UTF-8, 0 to read
// code page 437; qbr_text_next reads the program's strings.
static int32 qbr_text_next_in(const char *s, int32 n, int32 pos, int32 *step, int32 utf8) {
    *step = 1;
    if (pos < 1 || pos > n)
        return 0;
    if (!utf8)
        return qb64rust_cp437_code(((const uint8 *)s)[pos - 1]);
    return (int32)qb64rust_utf8_next((const uint8 *)s, n, pos - 1, step);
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
        int32 b = qb64rust_cp437_byte((uint32)cp);
        if (b < 0)
            return 0;
        *count = 1;
        return b;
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
    return qb64rust_cp437_code(b);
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
