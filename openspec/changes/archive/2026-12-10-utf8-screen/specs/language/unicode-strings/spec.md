# Spec Delta

## REMOVED Requirements

### Requirement: The screen draws bytes
**Reason**: In a UTF-8 program the screen now draws characters. The requirements added below say what each
kind of screen draws; a code page 437 program draws each byte as before.
**Migration**: None for a code page 437 program. A UTF-8 program that printed code page 437 bytes on purpose,
such as `PRINT CHR$(196)` for a box line, prints `Text.Char$(9472)` or the character `─` itself; the lint
`chr-above-127` names each place.

## MODIFIED Requirements

### Requirement: What keeps counting bytes
A string SHALL stay a length and a run of bytes in every program. Every built-in function and statement of
QB64pe SHALL treat a string in a UTF-8 program as it does in a code page 437 program: `LEN`, `MID$`,
`LEFT$`, `RIGHT$`, `ASC`, `CHR$`, `INSTR`, `UCASE$`, `LCASE$`, comparison, `GET`, `PUT` and `_MEM` among
them. The exceptions are the statements and functions that draw text or measure it on a screen: they read
characters, as the requirements below say. These are `PRINT`, `PRINT USING`, `WRITE`, `LPRINT`,
`_PRINTSTRING`, the prompt of `INPUT`, `_PRINTWIDTH`, `_UPRINTSTRING`, `_UPRINTWIDTH` and `_UCHARPOS`, and
`POS` and `CSRLIN` after them.

#### Scenario: A slice through a character
- **WHEN** a UTF-8 program holds `s$ = "é": PRINT LEN(LEFT$(s$, 1)); ASC(s$)`
- **THEN** it prints ` 1  195`

#### Scenario: Upper case
- **WHEN** a UTF-8 program holds `PRINT UCASE$("aé") = "Aé"`
- **THEN** it prints `-1`: only the letters `a` to `z` change

#### Scenario: A byte above 127
- **WHEN** a UTF-8 program holds `PRINT LEN(CHR$(196))`
- **THEN** it prints ` 1`

#### Scenario: Length and width differ
- **WHEN** a UTF-8 program holds `PRINT LEN("é"); _PRINTWIDTH("é")` in `SCREEN 0`
- **THEN** it prints ` 2  1`

## ADDED Requirements

### Requirement: Text on a screen is read as characters
In a program whose strings are UTF-8, every statement that writes text at the text cursor of a screen page or
an image SHALL read the string as its characters: `PRINT`, `PRINT USING`, `WRITE`, `LPRINT`, `_PRINTSTRING`
and the prompt of `INPUT`. Each character SHALL take one cursor position. In a program whose strings are code
page 437, each byte SHALL be drawn as its code page 437 character, as before this change.

#### Scenario: The cursor moves one position a character
- **WHEN** a UTF-8 program holds `PRINT "é─";` and `PRINT POS(0)` in `SCREEN 0`
- **THEN** the second statement prints ` 3`

#### Scenario: A code page 437 program
- **WHEN** a program that chooses nothing holds `PRINT CHR$(195) + CHR$(169);` and `PRINT POS(0)`
- **THEN** it prints ` 3`, and the cells hold the bytes 195 and 169

#### Scenario: Nothing chosen
- **WHEN** a program of the corpus or the verification suite has no `$STRINGS` line and no `strings` key
- **THEN** the C++ written is the same as before this change, and the state of its screen is its recorded one

#### Scenario: Control characters still act
- **WHEN** a UTF-8 program holds `PRINT "é" + CHR$(13) + "b";` and `PRINT CSRLIN; POS(0)` in `SCREEN 0`
- **THEN** it prints ` 2  2`

### Requirement: The text screen stores code page 437 bytes
On a text screen, a UTF-8 program's character SHALL be stored in its cell as the byte the function
`Text.Utf8ToCp437$` gives for it: its code page 437 byte, or 63 (`?`) for a character that has none and for a
byte that is no character. A cell SHALL stay one character byte and one attribute byte.

#### Scenario: An accent
- **WHEN** a UTF-8 program holds `PRINT "é"` and `PRINT SCREEN(1, 1)` in `SCREEN 0`
- **THEN** the second statement prints ` 130`

#### Scenario: A box line
- **WHEN** a UTF-8 program holds `PRINT "─"` and `PRINT SCREEN(1, 1)` in `SCREEN 0`
- **THEN** the second statement prints ` 196`

#### Scenario: A character outside code page 437
- **WHEN** a UTF-8 program holds `PRINT "日本"` and `PRINT SCREEN(1, 1); SCREEN(1, 2); SCREEN(1, 3)` in
  `SCREEN 0`
- **THEN** the second statement prints ` 63  63  32`

#### Scenario: Half a character
- **WHEN** a UTF-8 program holds `PRINT "a" + CHR$(195) + "b"` and `PRINT SCREEN(1, 2); SCREEN(1, 3)` in
  `SCREEN 0`
- **THEN** the second statement prints ` 63  98`

#### Scenario: The same screen as a code page 437 program
- **WHEN** a UTF-8 file holds `PRINT "é─ñ"`, built once as a UTF-8 program and once as a code page 437
  program
- **THEN** the cells of both screens hold the same bytes

### Requirement: A built-in font draws code page 437's glyphs
On a graphics screen or an image whose font is a built-in one (8, 14 or 16 pixels high), a UTF-8 program's
character SHALL be drawn with the glyph of the byte the text screen would store for it. So a character with
no code page 437 byte is drawn as `?`.

#### Scenario: An accent in SCREEN 12
- **WHEN** a UTF-8 program prints `"é"` at row 1, column 1 of `SCREEN 12`, and a code page 437 program
  prints `CHR$(130)` there
- **THEN** the 8 by 16 pixels of the cell are the same in both

#### Scenario: A character outside code page 437
- **WHEN** a UTF-8 program prints `"日"` at column 1 and `"?"` at column 2 of row 1 in `SCREEN 12`
- **THEN** the pixels of the two cells are the same, and `POS(0)` is 3

### Requirement: A loaded font draws the character's own glyph
On a graphics screen or an image whose font was loaded with `_LOADFONT`, a UTF-8 program's character SHALL be
drawn with the font's glyph for its code point. The table that `_MAPUNICODE` changes SHALL NOT be used. A
byte that is no character SHALL be drawn as the code point 65533. The bytes 1 to 31 and 127 that reach the
screen SHALL be drawn and measured as the symbols code page 437 shows for them, as a built-in font draws them.

#### Scenario: A character outside code page 437
- **WHEN** a UTF-8 program loads `arial.ttf`, chooses it with `_FONT`, and holds `PRINT "Ž";` and
  `PRINT POS(0) - 1 = _UPRINTWIDTH("Ž", 8)`
- **THEN** it prints `-1`, and the pixels drawn are not those of `?`

#### Scenario: The same pixels as a code page 437 program
- **WHEN** a UTF-8 program prints `"é"` with `cour.ttf` at size 16, and a code page 437 program prints
  `CHR$(130)` with the same font at the same place
- **THEN** the pixels are the same in both

#### Scenario: The symbols of the bytes 1 to 31 and 127
- **WHEN** a UTF-8 program prints `CHR$(1) + CHR$(3) + CHR$(127)` with `cour.ttf` at size 16, by `PRINT` and by
  `_PRINTSTRING`, and a code page 437 program prints the same bytes with the same font at the same places
- **THEN** the pixels, `POS(0)` and `_PRINTWIDTH` are the same in both

#### Scenario: _PRINTSTRING
- **WHEN** a UTF-8 program with `arial.ttf` chosen holds `_PRINTSTRING (0, 0), "Žé"`
- **THEN** the text drawn is `_PRINTWIDTH("Žé")` pixels wide, the sum of the two glyphs' widths

### Requirement: Widths count characters
In a UTF-8 program, `_PRINTWIDTH` SHALL measure the text's characters: their number on a text screen, their
number times the font's width with a fixed-width font, and the sum of their glyphs' widths with another
font. The wrap at the right edge of a screen, and the move to the next line of an item that does not fit,
SHALL count characters in the same way.

#### Scenario: A text screen
- **WHEN** a UTF-8 program holds `PRINT _PRINTWIDTH("日本é")` in `SCREEN 0`
- **THEN** it prints ` 3`

#### Scenario: A fixed-width font
- **WHEN** a UTF-8 program holds `PRINT _PRINTWIDTH("éé")` in `SCREEN 12`
- **THEN** it prints ` 16`

#### Scenario: A full row
- **WHEN** a UTF-8 program holds `PRINT STRING$(79, "a"); "é";` and `PRINT SCREEN(1, 80)` in `SCREEN 0` at 80
  columns
- **THEN** the second statement prints ` 130`: 80 characters fill row 1, and the accent is not moved to row 2

### Requirement: _UPRINTSTRING reads UTF-8 when no encoding is given
In a UTF-8 program, `_UPRINTSTRING`, `_UPRINTWIDTH` and `_UCHARPOS` called with no encoding SHALL read the
text as UTF-8. With encoding 8, given or not, a byte that is no character SHALL count as the code point
65533 there. An encoding of 0, 16 or 32 that is given SHALL be followed as in a code page 437 program.

#### Scenario: No encoding given
- **WHEN** a UTF-8 program in `SCREEN 12` holds `PRINT _UPRINTWIDTH("é"); _UPRINTWIDTH("é", 8); _UPRINTWIDTH("é", 0)`
- **THEN** it prints ` 8  8  16`

#### Scenario: A code page 437 program
- **WHEN** a code page 437 program in `SCREEN 12` holds `PRINT _UPRINTWIDTH(CHR$(195) + CHR$(169))`
- **THEN** it prints ` 16`

#### Scenario: Half a character
- **WHEN** a UTF-8 program in `SCREEN 12` holds `PRINT _UPRINTWIDTH("a" + CHR$(195))`
- **THEN** it prints ` 16`: two characters, the second the code point 65533

### Requirement: The reference says what a screen draws
The reference page of `$STRINGS` and the chapter on Unicode strings SHALL say in their first lines that a
text screen and a built-in font hold code page 437's characters and show `?` for any other, and SHALL name
a graphics screen with a font loaded by `_LOADFONT` as the way to draw every character.

#### Scenario: The page of $STRINGS
- **WHEN** the reference page of `$STRINGS` is rendered
- **THEN** its first paragraph names `?`, the text screen, the built-in fonts and `_LOADFONT`
