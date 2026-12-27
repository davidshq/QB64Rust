// QB64Rust's own file, not QB64pe's.
// The characters of a program's strings, in code page 437 or UTF-8: one decoder and one code page 437 table for
// libqb's screen (OpenSpec change utf8-screen, design D2) and for the generated C++'s text_rt.h (crates/codegen-cpp).
// Defined in src/qb64rust-utf8.cpp.
#pragma once

#include <cstdint>
#include <string>

// 1 when the program's strings hold UTF-8 ($STRINGS:UTF8). The generated C++ of such a program sets it before main;
// it is then only read. Every libqb path that reads it keeps QB64pe's code for a code page 437 program.
extern int32_t qb64rust_strings_utf8;

// The code point of the character at byte i (from 0) of the len bytes at s, and in *step the bytes it takes. A byte
// that starts no sequence, a sequence cut short, an encoding longer than needed, a surrogate and a number above
// 1114111 each give 65533 and a step of 1.
uint32_t qb64rust_utf8_next(const uint8_t *s, int32_t len, int32_t i, int32_t *step);

// The code point of the code page 437 byte b (0 to 255). The bytes 0 to 31 and 127 give themselves.
int32_t qb64rust_cp437_code(int32_t b);

// The code page 437 byte of the code point cp, or -1 for one that has none. The symbols the screen draws for the
// bytes 1 to 31 and 127 give those bytes.
int32_t qb64rust_cp437_byte(uint32_t cp);

// The code page 437 byte of the code point cp, or 63 ('?') for one that has none.
int32_t qb64rust_cp437_of(uint32_t cp);

// The code point a loaded font draws for the code point cp: for 1 to 31 and 127 the symbol code page 437 shows
// for that byte (U+263A for 1), as a built-in font draws it; any other cp itself.
uint32_t qb64rust_font_code(uint32_t cp);

// The code points of the len bytes at s, read as UTF-8 by qb64rust_utf8_next, into out.
void qb64rust_utf8_to_utf32(const uint8_t *s, int32_t len, std::u32string &out);

// Writes the UTF-8 bytes of the code point cp to out (room for 4) and gives their number, 1 to 4. A surrogate and
// a number above 1114111 are written as 65533 (OpenSpec change utf8-input, design D1).
int32_t qb64rust_utf8_put(uint32_t cp, uint8_t *out);

// The UTF-8 of the len UTF-16 units at s, appended to out, with each "\r\n" as "\n". A surrogate pair is one code
// point; a surrogate alone is 65533 (utf8-input, design D4).
void qb64rust_utf16_to_utf8(const uint16_t *s, int32_t len, std::string &out);

// The next byte of standard input, or EOF. In a UTF-8 program on Windows whose standard input is a console, the
// typed text is read as UTF-16 with ReadConsoleW and given as UTF-8; otherwise it is fgetc(stdin)
// (utf8-input, design D4). What the program printed so far is written out first.
int qb64rust_stdin_getc();
