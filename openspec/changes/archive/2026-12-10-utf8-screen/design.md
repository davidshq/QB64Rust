# Design

## Context

Motivation: `proposal.md`, "Why". The user's rulings that bound the design:

- `STRING` stays one type of bytes, and a program has one string encoding at run time (`DECISIONS.md`
  2026-12-06; spec `language/unicode-strings`).
- A byte that is no UTF-8 is one character, U+FFFD, and raises no error (2026-12-09, `utf8-strings`).
- The five answers of 2026-12-09 (`DECISIONS.md`, "Unicode strings are finished in two changes"), each put
  with the panel's view:
  1. the text screen stores a character's code page 437 byte, and `?` for a character without one;
  2. a built-in font draws the code page 437 glyph, and `?` for a character without one;
  3. the keyboard, the console's code page and the `next` edition belong to the work;
  4. stages 2 and 3 are this one change, and a second change takes the three items of 3.
- New functionality is not held to QB64pe compatibility (2026-12-08, `AGENTS.md` working rule 20).

**What libqb does today** (read 2026-12-09 in `libqb\internal\c\libqb.cpp` and
`libqb\internal\c\parts\video\font\font.cpp`):

- `qbs_print` (line 10608) walks the string byte by byte. For each byte it acts on a control character, or
  calls `printchr` and moves the cursor one position (a fixed-width font) or the glyph's width (another
  font).
- `printchr` (10142) on a text page writes the byte and the attribute into a two-byte cell. On a graphics
  page with a built-in font it copies the glyph `charset8x8[byte]` or `charset8x16[byte]`: 256 glyphs. With
  a loaded font it calls `FontRenderTextASCII`, which turns the byte into a code point through the table
  `codepage437_to_unicode16` (the one `_MAPUNICODE` changes) and calls `FontRenderTextUTF32`.
- `sub__printstring` (18378) on a text page calls `qbs_print`. On a graphics page it renders the whole
  string with `FontRenderTextASCII`, or loops over the bytes for a built-in font.
- `func__printwidth` (18652) gives the byte count on a text page, the byte count times the font's width for
  a fixed-width font, and `FontPrintWidthASCII` otherwise. `makefit` (10440) uses the byte count on a text
  page and `func__printwidth` on a graphics page.
- `sub__UPrintString`, `func__UPrintWidth` and `func__UCharPos` (`font.cpp`) take encoding 0 when none is
  passed. Encoding 8 is decoded by `Unicode::ConvertUTF8`, which gives an empty string for invalid UTF-8,
  so nothing is drawn.
- `LPRINT`, `PRINT USING`, `WRITE` and the prompt of `INPUT` all reach the screen through `qbs_print`.
- A console page (`write_page->console`) is written as bytes to standard output and is left alone here.

**Not read:** the keyboard's path into `qbs_input`, and `func_screen` on a graphics page, which compares
pixels with the built-in glyphs. Neither is changed.

**The panel's view** (role-played, `docs\rules\panel.md`), on the design below:

- **Pragmatic engineer:** one flag and one decoder in libqb, and every drawing path asks the same two
  helpers. Agrees that `PRINT USING` fields stay bytes for now; no program is known to need them.
- **QB64 engineer:** the text screen as a code page 437 device is what old libraries assume. Asks that
  `_MAPUNICODE` be named on its page as not applying to a UTF-8 program's `PRINT`.
- **Compiler and languages engineer:** the flag is set by the generated C++, not by a libqb build option,
  so one set of libqb objects serves both kinds of program. Wants `_UPRINTSTRING`'s encoding 8 to use the
  same decoder in a UTF-8 program (D6), so that one rule covers invalid bytes.
- **Rust engineer:** one decoder, in a libqb file of our own that `text_rt.h` calls too (D2), so the
  screen and the module `Text` cannot disagree.
- **Test engineer:** twins give an oracle for every character in code page 437, on both kinds of screen.
  Characters outside it have only reviewed outputs. Font programs need Windows' fonts, so they carry the
  `.external` sidecar that `tests\corpus\screen\f02_loaded_fonts` carries.
- **A teacher of beginners** (added because readers outside the United States are the reason for Unicode):
  `??` for `日本` on the default screen must be explained where a beginner looks first, with the three
  lines that load a font.

## Goals / Non-Goals

**Goals:**

- A program whose strings are code page 437 runs the same libqb code paths and gets the same C++ as before.
  No existing recording or snapshot changes.
- One rule for a byte that is no character, on every path that draws text.
- One lookup from a code point to a code page 437 byte, the same one `Text.Utf8ToCp437$` uses.
- Every libqb change is made in place and named in `DIVERGENCES-QB64PE.md` D-094, function by function (D8).

**Non-Goals:**

- The keyboard, the console's code page and the edition (the next change).
- A change to a text cell, to `SCREEN()` or to the screen-state file's format.
- Characters two cells wide, combining marks, and right-to-left text.
- `PRINT USING` fields that count characters.

## Decisions

### D1. libqb learns the program's encoding from one flag

- **The flag:** `int32_t qb64rust_strings_utf8 = 0;` in `qb64rust-utf8.cpp` (D2), declared `extern` in
  its header, which `libqb\include\libqb-common.h` includes so that `font.cpp` sees it. It is written once and then only read.
- **Who sets it:** the generated C++ of a UTF-8 program, in `global.txt`, as a static initializer that runs
  before `main`: `extern int32 qb64rust_strings_utf8; static const int32 qbr_strings_set = (qb64rust_strings_utf8 = 1);`.
  It is written by `crates\codegen-cpp\src\text.rs`, in a new function beside `runtime`, called from
  `lib.rs` where `text::runtime` is called. A code page 437 program gets no line, so its C++ is unchanged.
- **Every new libqb path starts with `if (qb64rust_strings_utf8)`**, and the code after it is today's.

*Alternative: a build option of libqb.* It would double libqb's objects in the build cache and in the
toolchain download.

### D2. One decoder and one lookup in a libqb file of our own

The flag, the decoder and the code page 437 table are in a file of this project, not in QB64pe's
`libqb.cpp`: `libqb\internal\c\libqb\src\qb64rust-utf8.cpp` with its header
`libqb\internal\c\libqb\include\qb64rust-utf8.h` (user, 2026-12-09: code of ours that patches no QB64pe
function goes in files of our own). `libqb\build.mk` builds the object, and `libqb-common.h` includes the
header:

- `uint32_t qb64rust_utf8_next(const uint8_t *s, int32_t len, int32_t i, int32_t *step)`: the code point at
  byte `i` and the bytes it takes. A byte that starts no sequence, a sequence cut short, an encoding longer
  than needed, a surrogate and a number above 1114111 each give 65533 and a step of 1.
- `int32_t qb64rust_cp437_code(int32_t b)`: the code point of a code page 437 byte.
- `int32_t qb64rust_cp437_byte(uint32_t cp)`: the code page 437 byte of a code point, or -1. Below 128 it
  is the code point. Above, it reads the table, written from `crates\base\src\cp437.rs`, with the symbols
  of the bytes 1 to 31 and 127. It does not read `codepage437_to_unicode16`, which `_MAPUNICODE` changes.
- `int32_t qb64rust_cp437_of(uint32_t cp)`: the same, or 63 (`?`) for -1. The screen draws with it.

**`text_rt.h` calls the same functions**, so the module `Text`, `FOR EACH` over a string and the screen
read characters with one decoder and one table. `text_rt.h` keeps no table of its own. A unit test in
`crates\codegen-cpp` compares the table in `qb64rust-utf8.cpp` with `cp437.rs`.

*Alternative: the code in `libqb.cpp`, with a second decoder in `text_rt.h`.* It was built first. It put
90 lines of our own code into QB64pe's 27,000-line file, and two copies of the decoder and the table had
to be held equal by tests.

### D3. `qbs_print` walks characters

In the loop of `qbs_print`, when the flag is set and the page is no console: `character` is
`qb64rust_utf8_next(...)`, and `i` moves on by the step less one. The test for the last character
(`i == str->len - 1`, which holds the cursor at the right edge) then compares the position after the
character. Everything below works on `character` as before: the control characters are below 32, and the
cursor moves one position.

The tab (`character == 9`) with a fixed-width font repeats the byte by `i--`. It is one byte, so the step
is 1 there.

### D4. `printchr` and `chrwidth` take a code point

- **A text page:** the cell gets `qb64rust_cp437_of(character)`.
- **A built-in font:** `character = qb64rust_cp437_of(character)` before the glyph is looked up.
- **A loaded font:** `FontRenderTextUTF32` of `qb64rust_font_code(character)` in place of
  `FontRenderTextASCII`, in both of its calls. The mask `character &= 255` for a font without the `UNICODE`
  option is skipped. `qb64rust_font_code` (in `qb64rust-utf8.cpp`) gives the code page 437 symbol for 1 to 31
  and 127, such as U+263A for 1, and any other code point itself. `FontRenderTextASCII` turned those bytes
  into their symbols, so without it a UTF-8 program's `CHR$(1)` drew the font's glyph for U+0001 where a
  built-in font draws `☺` (`verification\v89_c7_loaded_font_symbols` and its twin `v89_c8`).
- **`chrwidth`:** `FontPrintWidthUTF32` for one code point, through `qb64rust_font_code` too.

`printchr` is also declared in `qbx.cpp` for generated code; no generated code calls it with a byte above
127 in a UTF-8 program, since the compiler writes no call of it.

### D5. `_PRINTSTRING`, `_PRINTWIDTH` and `makefit`

- **A helper in `qb64rust-utf8.cpp`,** `qb64rust_utf8_to_utf32(const uint8_t *s, int32_t len,
  std::u32string &out)`, fills a buffer with the code points through D2's decoder.
- **`sub__printstring`** on a graphics page: with a loaded font it calls `FontRenderTextUTF32` on the
  buffer in place of `FontRenderTextASCII` on the bytes. The buffer goes through `qb64rust_font_code`
  first (D4), and so does `func__printwidth`'s. With a built-in font its loop runs over the buffer
  and takes `qb64rust_cp437_of` of each. On a text page it already calls `qbs_print`.
- **`func__printwidth`:** the buffer's length on a text page; the length times the width for a fixed-width
  font; `FontPrintWidthUTF32` on the buffer otherwise.
- **`makefit`** on a text page takes the character count in place of `text->len`. On a graphics page it
  already calls `func__printwidth`.

### D6. `_UPRINTSTRING`, `_UPRINTWIDTH` and `_UCHARPOS`

In `font.cpp`, in each of the three functions:

- where no encoding is passed, `utf_encoding` is 8 when the flag is set, and 0 otherwise;
- for encoding 8 with the flag set, the code points come from `qb64rust_utf8_to_utf32`, into a buffer of the
  function's own, not from `Unicode::ConvertUTF8`. So invalid bytes draw as U+FFFD, where a code page
  437 program's encoding 8 still draws nothing for a string with one invalid byte, as QB64pe's does.

With a built-in font, `_UPRINTSTRING` draws a code point by its number, as QB64pe does: one above 255 as a
blank cell, and one from 128 to 255 with the glyph of that code page 437 byte, so `é` (233) draws as `Θ`. It
is not changed here (`verification\v89_d1_uprintstring_utf8`).

### D7. What is left as bytes

- **`PRINT USING`:** `\  \` and `!` cut the string by bytes before it reaches `qbs_print`. A cut through a
  character leaves bytes that are no character, drawn as `?`. A `SOMEDAY.md` row.
- **`INPUT`'s echo:** the keyboard gives a typed `é` as the byte 130, which is no character in a UTF-8
  program, so the echo shows `?` until the next change. Before this change it showed `é`, and the variable
  got the same wrong byte either way.
- **`func_screen` on a graphics page** matches pixels against the 256 glyphs and gives a byte. Unchanged.
- **The console:** bytes to standard output, as spec `language/unicode-strings`, "A program's output holds
  the string's bytes", says.

### D8. The places changed in libqb

Each place is changed in `libqb\` directly (OpenSpec change `own-libqb`), and `DIVERGENCES-QB64PE.md` D-094
names each function and its file: `build.mk`'s line for `qb64rust-utf8.o`; the include in `libqb-common.h`;
`qbs_print`; `printchr` (text cell, built-in font, the two calls for a loaded font); `chrwidth`;
`sub__printstring`; `func__printwidth`; `makefit`; the three functions of `font.cpp`. A check of these
changes is narrowed with `check quick --builtins "PRINT _PRINTSTRING _PRINTWIDTH _UPRINTSTRING"`, in place of
the edit files' `builtins:` lines. The copy the extension bundles
(`vscode\bundle\libqb`) is not edited by hand: `vscode\scripts\stage_bundle.py` copies libqb's tracked files
(`git ls-files libqb`) into it when a package is made, and writes `bundle\libqb.id`, a hash of them, so the
extension prepares a fresh copy of the edited files.

### D9. Tests without a QB64pe recording

As D9 of `utf8-strings`:

- **A new verification family** with the next free number (`v89` if free). Each UTF-8 program has a
  `diverged\` output and the D-094 sidecar, as `inputs::extension_programs_are_judged_by_their_diverged_output`
  asks.
- **Numbers, not pictures.** A program prints `SCREEN(row, column)`, `POS(0)`, `CSRLIN`, `_PRINTWIDTH`,
  and for a graphics cell a sum over `POINT(x, y)` of its pixels.
- **Twins.** For text in code page 437, the UTF-8 program and a code page 437 program that prints the same
  characters with `CHR$` must print the same numbers. QB64pe records the code page 437 twin.
- **Loaded fonts** need `cour.ttf` and `arial.ttf` from Windows, so those programs carry the `.external`
  sidecar of `f02_loaded_fonts` and are skipped where the fonts are missing.
- **The decoder** is `text_rt.h`'s too (D2); a program over the invalid sequences of
  `v88_c4_invalid_bytes` shows the screen and `Text` agree on them.
- **Nothing chosen:** the corpus's screen programs and `f02_loaded_fonts` pass with their recordings
  unchanged, which shows the flag's other branch is today's code.
- **The other builds:** one family program built for the wasm target and run under Node, and one built
  with `--coverage`.

## Risks / Trade-offs

- **A UTF-8 program that drew boxes with `CHR$(196)` now shows `?`** where it showed a line → the lint
  `chr-above-127` already warns at each place and names `Text.Char$`. Before this change such a program's
  literals were wrong on the screen instead.
- **`INPUT` echoes `?` for a typed accent in a UTF-8 program** → D7; the next change ends it, and no
  edition chooses UTF-8 strings before then.
- **Two code page 437 tables** (`cp437.rs` and `qb64rust-utf8.cpp`) → the unit test of D2.
- **A static initializer sets the flag** → it runs before `main`, and libqb reads the flag only when a
  statement prints. Task 2.1 checks it on Windows, Linux and the wasm target.
- **Wide characters overlap or are squeezed in a fixed-width font** → every character takes one position.
  A `SOMEDAY.md` row; a font that is not fixed-width draws them at their own width.
- **libqb's objects are rebuilt on every machine** → once, a few minutes; the suites VM and the CI caches
  rebuild at their next run.
- **Edits to hot paths of libqb** → each new branch is behind the flag, and the screen corpus runs with
  the flag unset.

## Migration Plan

Nothing migrates for a code page 437 program. A UTF-8 program's screen output changes on the day it is built
with this release: characters draw as themselves. `qb64rust -w` lists each `CHR$` above 127 to look at.

## Open Questions

Answerable while building, without changing the spec:

- Whether a loaded font's missing glyph or its U+FFFD glyph is drawn for a byte that is no character
  depends on the font. The spec says the code point 65533 is drawn; what Arial shows for it is recorded in
  the family's output.
