# Proposal

## Why

A program may choose UTF-8 strings since the OpenSpec change `utf8-strings` (`$STRINGS:UTF8`, or
`strings = "utf-8"` in `qb64rust.toml`). Its literals, its text files and the module `Text` then hold UTF-8.
The screen does not: `PRINT "é"` draws the two code page 437 characters of the bytes 195 and 169, on a text
screen and on a graphics screen alike. So a UTF-8 program cannot show the text it holds, and for that reason
the `next` edition does not choose UTF-8 strings (`utf8-strings`, design, open point 3).

This change is stages 2 and 3 of `studies\62` §7: `PRINT` on a graphics screen and on the text screen. The
user chose on 2026-12-09 to build both as one change, and chose what each screen does with a character it
cannot hold (`DECISIONS.md`).

## What Changes

- **In a UTF-8 program, text written to a screen is read as characters, not bytes.** This holds for `PRINT`,
  `PRINT USING`, `WRITE`, `LPRINT`, `_PRINTSTRING` and the prompt of `INPUT`, on a screen page and on an
  image. Each character takes one cursor position.

  ```basic
  $STRINGS:UTF8
  PRINT "é─";          ' two characters
  PRINT POS(0)         ' 3: the cursor moved two positions
  PRINT SCREEN(1, 1)   ' 130, the code page 437 byte of é
  ```

- **The text screen stores code page 437 bytes** (user, 2026-12-09). A character with a code page 437 byte is
  stored as that byte. Any other character, and a byte that is no character, is stored as `?`. A cell stays
  two bytes, so `SCREEN()`, `PEEK` and `POKE` at segment `&HB800`, and `_MEMIMAGE(0)` work as before.
- **On a graphics screen, a built-in font draws code page 437's glyphs** (user, 2026-12-09). The fonts 8, 14
  and 16 pixels high have 256 glyphs. A character with a code page 437 byte draws as that glyph, and any
  other as `?`.
- **On a graphics screen, a font loaded with `_LOADFONT` draws the character's own glyph**, whatever the
  character is. `PRINT "日本"` draws those two characters with a font that has them.
- **Widths count characters.** `_PRINTWIDTH`, the wrap at the right edge and the check that an item fits on
  the line count characters in a UTF-8 program.
- **`_UPRINTSTRING`, `_UPRINTWIDTH` and `_UCHARPOS` read UTF-8 when no encoding is given** in a UTF-8
  program. An encoding given is followed, as before.
- **A program whose strings are code page 437 is not affected.** Its C++ is the same, and libqb's new code
  runs only when the program says its strings are UTF-8.
- **Not in this change.** Each is the next change or a `SOMEDAY.md` row:
  - the keyboard: `INKEY$`, `INPUT` and `LINE INPUT` still give a typed `é` as its code page 437 byte, and
    `INPUT` then echoes it as `?` in a UTF-8 program (the next change);
  - a Windows console's code page for a `$CONSOLE` program (the next change);
  - UTF-8 strings in the `next` edition (the next change, as its last step);
  - text screen cells that hold any character (user, 2026-12-09: a `SOMEDAY.md` row);
  - a Unicode bitmap font shipped with the compiler (user, 2026-12-09: not chosen);
  - characters two cells wide (Chinese, Japanese and Korean in a fixed-width font) and combining marks:
    every character takes one position;
  - `PRINT USING` fields (`\  \`, `!`) that count characters: they count bytes, as `LEFT$` does;
  - `_TITLE`, message boxes and file names.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `language/unicode-strings`: the requirement "The screen draws bytes" is replaced by requirements for
  what a text screen and a graphics screen draw in a UTF-8 program, how widths are counted, and what
  `_UPRINTSTRING` reads when no encoding is given.

## Impact

- libqb: six places of `internal\c\libqb.cpp` (`qbs_print`, `printchr`, `chrwidth`, `sub__printstring`,
  `func__printwidth`, `makefit`) and three of `internal\c\parts\video\font\font.cpp`, each through an edit
  file under `tools\libqb\edits\`. The flag, the decoder of UTF-8 and the code page 437 table are in a
  libqb file of this project's own, `src\qb64rust-utf8.cpp`, copied from `tools\libqb\own\`, which
  `copy_libqb.py` learns to copy. libqb's objects are built again once on each machine.
- `crates\codegen-cpp`: a UTF-8 program sets libqb's flag before its first statement. `text_rt.h` calls
  the same decoder and table and drops its own.
- No change to `crates\syntax`, `crates\sema` or `crates\ir`.
- Documents: `DIVERGENCES-QB64PE.md` (the row of `$STRINGS`), the reference pages of `PRINT`,
  `_PRINTSTRING`, `_FONTWIDTH`, `_MAPUNICODE`, `_UPRINTSTRING`, `_UCHARPOS`, `SCREEN` (the function) and
  `$STRINGS`, the chapters `unicode-strings.md` and `fonts.md`, `docs\MANUAL.md`, `studies\62`, `STATUS.md`
  and `SOMEDAY.md` rows.
- Tests: no `qb64pe.exe` recording exists for a UTF-8 program. Each program prints numbers (`SCREEN()`,
  `POS`, `POINT`, `_PRINTWIDTH`) and is judged by a reviewed output. Where the text is all in code page 437,
  a twin built as a code page 437 program with `CHR$` must print the same numbers, and QB64pe records the
  twin.
