# $STRINGS

`$STRINGS:UTF8` makes every string of the program hold UTF-8 text; `$STRINGS:CP437`, the default, keeps code page
437 text. A UTF-8 program's screen reads its strings as characters. A text screen and a built-in font draw each
one as its code page 437 character, or `?` for one that code page 437 lacks. A font loaded with `_LOADFONT`
draws every character it has.

## Syntax

```text
$STRINGS:UTF8
$STRINGS:CP437
```

## Behavior

In a UTF-8 program, `PRINT` on a text screen stores each character as its code page 437 byte, or 63 (`?`) for a
character code page 437 lacks and for a byte that is no character. Each character takes one column:
`PRINT "é─";` stores 130 and 196 and leaves the cursor at column 3. A built-in font on a graphics screen draws the
glyph of that same byte, and a font loaded with `_LOADFONT` the character's own glyph. In a code page 437
program each byte is one character, as before.
<!-- src: verification\v89_b1_text_cells; verification\v89_a1_text_screen; verification\v89_a3_graphics_screen; verification\v89_b2_cp437_bytes; verification\v89_b5_invalid_bytes_screen; verification\v89_c1_loaded_font_outside -->

What a `$CONSOLE` program prints to a redirected output, and what a program writes to a file, are the string's
bytes.
<!-- src: language/unicode-strings "A program's output holds the string's bytes"; language/unicode-strings "A text file holds the string's bytes" -->

The line chooses for the whole program, once. It stands in the main file, before its first statement: only blank
lines, comments and other metacommands may stand above it, an `$INCLUDE` line among them. It covers every file of
the program, whatever stands above it. Letter case is ignored.
<!-- src: language/unicode-strings "The $STRINGS line" -->

Without the line, the `strings` key of the `[project]` table of `qb64rust.toml` chooses, as `strings = "utf-8"` or
`strings = "cp437"`; the line goes over the key. With neither, the edition `next` chooses UTF-8, and any other
project gets code page 437. `--no-settings` leaves the key unread.
<!-- src: language/unicode-strings "A program's strings hold one encoding"; language/unicode-strings "The project's strings key"; crates\driver\tests\it\editions.rs -->

In a UTF-8 program, a source file that declares no encoding is UTF-8 when it is in the project's folder: the
settings file's folder, or the main file's when there is no settings file. A file outside it, such as an old
library's, is code page 437.
<!-- src: compiler/source-encoding "A file's encoding" -->

In a UTF-8 program a string literal or `DATA` item of a UTF-8 file holds the bytes the file holds, any character
accepted. One of a code page 437 file holds the UTF-8 bytes of each code page 437 character above 127.
<!-- src: language/unicode-strings "Text of a UTF-8 file in a UTF-8 program"; language/unicode-strings "Text of a code page 437 file in a UTF-8 program" -->

A string is still a length and a run of bytes. `LEN`, `MID$`, `ASC`, `INSTR` and every other function of QB64pe
count bytes: `LEN("é")` is 2 in a UTF-8 program. The functions of the standard module `Text` count characters.
<!-- src: language/unicode-strings "What keeps counting bytes" -->

## Errors

These are compile errors at the line:

- Another value, such as `$STRINGS:LATIN1`: "`$STRINGS` takes `UTF8` or `CP437`, not `LATIN1`".
  <!-- src: language/unicode-strings "The $STRINGS line"; tests\frontend\strings_bad_value_errors.bas -->
- A line below a statement: "a `$STRINGS` line must stand before the file's first statement".
  <!-- src: language/unicode-strings "The $STRINGS line"; tests\frontend\strings_below_statement_errors.bas -->
- A line between `$IF` and `$END IF`: the program's strings are chosen before the precompiler runs.
  <!-- src: tests\frontend\strings_in_if_errors.bas -->
- A line in an included file or a module: "the main file chooses what the program's strings hold".
  <!-- src: language/unicode-strings "The $STRINGS line"; tests\frontend\strings_included_errors.bas -->
- A second line that names the other encoding: "this `$STRINGS` line names another encoding than the one on line
  1".
  <!-- src: language/unicode-strings "The $STRINGS line"; tests\frontend\strings_two_lines_errors.bas -->

A `strings` key with another value is an error that names `qb64rust.toml` and its line.
<!-- src: language/unicode-strings "The project's strings key" -->

## Differences

From QB64pe: QB64pe rejects the line, "Syntax error" at it (`DIVERGENCES-QB64PE.md` D-094). Its strings are always
code page 437 bytes.
<!-- src: D-094; verification\v88_a1_strings_line -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:meta-strings_1 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
DIM city AS STRING
city = "Zürich"
PRINT LEN(city)
PRINT ASC(city, 2); ASC(city, 3)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. A UTF-8 program is run in verification\v88_b1_utf8_literals and the other programs of the v88 family.
<!-- end generated -->

## See also

[`$ENCODING`](meta-encoding.md), [`$EXTENSIONS`](meta-extensions.md), [`LEN`](len.md), [`CHR$`](chr-str.md)
