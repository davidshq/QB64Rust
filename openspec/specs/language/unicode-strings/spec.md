# language/unicode-strings Specification

## Purpose
What a program's strings hold: code page 437 text or UTF-8 text, chosen once for the whole program. It covers
the choice, how string literals and `DATA` items are stored, what keeps counting bytes, a string's characters
in `FOR EACH`, and what the screen does with a UTF-8 program's text.

## Requirements

### Requirement: A program's strings hold one encoding
A program SHALL have one string encoding, code page 437 or UTF-8, for all of its files. It SHALL be found in
this order: the main file's `$STRINGS` line; the `strings` key of the `[project]` table of the program's
`qb64rust.toml`; the project's edition, where `next` gives UTF-8; code page 437. A program whose strings are
code page 437 SHALL be built as before this change.

#### Scenario: Nothing chosen
- **WHEN** a program of the corpus or the verification suite has no `$STRINGS` line and no `strings` key
- **THEN** the C++ written is the same as before this change

#### Scenario: The project's key
- **WHEN** `qb64rust.toml` holds `[project]` and `strings = "utf-8"`, and `main.bas` holds `PRINT LEN("é")` in
  a UTF-8 file
- **THEN** the program prints ` 2`

#### Scenario: The main file's line wins
- **WHEN** `qb64rust.toml` holds `strings = "utf-8"` and `main.bas` starts with `$STRINGS:CP437`
- **THEN** the program's strings are code page 437

#### Scenario: The next edition
- **WHEN** `qb64rust.toml` holds only `[project]` and `edition = "next"`, and a UTF-8 `main.bas` holds
  `PRINT LEN("é")`
- **THEN** the program prints ` 2`: its strings are UTF-8

#### Scenario: The next edition with code page 437 strings
- **WHEN** `qb64rust.toml` holds `[project]`, `edition = "next"` and `strings = "cp437"`, and a UTF-8
  `main.bas` holds `PRINT LEN("é")`
- **THEN** the program prints ` 1`

### Requirement: The $STRINGS line
`$STRINGS:UTF8` or `$STRINGS:CP437`, in any letter case, SHALL choose the program's string encoding. The
line SHALL stand in the main file, before its first statement, as a `$EXTENSIONS` line does. It SHALL
follow the rules of every metacommand line. A line that breaks one of these rules SHALL be a compile error
at that line.

#### Scenario: At the top of the main file
- **WHEN** a main file's lines are a comment, `$STRINGS:UTF8`, `$EXTENSIONS:QB64RUST` and `IMPORT Text`
- **THEN** the program's strings are UTF-8

#### Scenario: Another value
- **WHEN** a main file holds `$STRINGS:LATIN1`
- **THEN** the compile fails at that line with an error that names `UTF8` and `CP437`

#### Scenario: Below a statement
- **WHEN** line 1 is `PRINT 1` and line 2 is `$STRINGS:UTF8`
- **THEN** the compile fails at line 2 with an error that says the line stands before the first statement

#### Scenario: Below an include line
- **WHEN** line 1 is `'$INCLUDE:'box.bi'`, a code page 437 file that holds `CONST BAR$ = "─"`, line 2 is
  `$STRINGS:UTF8`, and line 3 is `PRINT LEN(BAR$)`
- **THEN** the program prints ` 3`: the line covers every file, whatever stands above it

#### Scenario: In an included file or a module
- **WHEN** `lib.bi`, which the main file includes, or a module file holds `$STRINGS:UTF8`
- **THEN** the compile fails at that line with an error that says the main file chooses the program's strings

#### Scenario: Two lines that disagree
- **WHEN** a main file's first two lines are `$STRINGS:UTF8` and `$STRINGS:CP437`
- **THEN** the compile fails at line 2 with an error that names line 1

### Requirement: The project's strings key
The `[project]` table of `qb64rust.toml` SHALL accept `strings = "utf-8"` or `strings = "cp437"`. Another
value SHALL be an error that names the file, the line and the two values, and the program SHALL NOT be built.
With `--no-settings` the key SHALL NOT be read.

#### Scenario: A bad value
- **WHEN** `qb64rust.toml` holds `[project]` and, on line 2, `strings = "utf8"`
- **THEN** the compile fails with an error naming `qb64rust.toml`, line 2, `"utf-8"` and `"cp437"`

#### Scenario: No settings file wanted
- **WHEN** `qb64rust.toml` holds `strings = "utf-8"`, a UTF-8 `p.bas` holds `PRINT LEN("é")`, and
  `qb64rust --no-settings p.bas` is run
- **THEN** the program prints ` 1`

### Requirement: Text of a UTF-8 file in a UTF-8 program
In a program whose strings are UTF-8, a string literal and a `DATA` item of a UTF-8 file SHALL be stored
with the bytes the file holds. Any character SHALL be accepted.

#### Scenario: A character outside code page 437
- **WHEN** a UTF-8 program's UTF-8 file holds `PRINT LEN("日本")`
- **THEN** it compiles and prints ` 6`

#### Scenario: A box-drawing character
- **WHEN** a UTF-8 program's UTF-8 file holds `PRINT LEN("─"); ASC("─")`
- **THEN** the program prints ` 3  226`

#### Scenario: A DATA item without quotes
- **WHEN** a UTF-8 program's UTF-8 file holds `DATA café, "naïve"` and reads both items into strings
- **THEN** the strings are 5 and 6 bytes long

### Requirement: Text of a code page 437 file in a UTF-8 program
In a program whose strings are UTF-8, each byte above 127 of a string literal or a `DATA` item of a code
page 437 file SHALL be stored as the UTF-8 bytes of its code page 437 character. A byte below 128 SHALL be
stored as it is.

#### Scenario: An old include file
- **WHEN** a UTF-8 program includes `box.bi`, a code page 437 file that holds `CONST BAR$ = "─"` with the
  single byte 0xC4, and the main file holds `PRINT LEN(BAR$); BAR$ = "─"`
- **THEN** the program prints ` 3 -1`

#### Scenario: A control byte
- **WHEN** a UTF-8 program's code page 437 file holds a string literal with the single byte 0x03
- **THEN** the string holds the byte 0x03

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

### Requirement: A character is a code point
A character of a string SHALL be a Unicode code point, a number from 0 to 1114111. In a UTF-8 program the
characters SHALL be those the string's bytes encode. In a code page 437 program each byte SHALL be one
character, whose code point is that of the byte's code page 437 character; a byte below 32 and the byte
127 SHALL be the code point of the same number.

#### Scenario: The same text in both programs
- **WHEN** a UTF-8 file holds `DIM c AS LONG: FOR EACH c IN "é─": PRINT c;: NEXT`, built once as a UTF-8
  program and once as a code page 437 program
- **THEN** both print ` 233  9472`

#### Scenario: A control byte in a code page 437 program
- **WHEN** a code page 437 program holds `FOR EACH c IN CHR$(3): PRINT c: NEXT`
- **THEN** it prints ` 3`

### Requirement: Bytes that are no character
In a UTF-8 program, a byte that is part of no valid UTF-8 sequence SHALL count as one character, the code
point 65533 (U+FFFD), and the next character SHALL start at the next byte. No error SHALL be raised. A
sequence that encodes a number above 1114111, a surrogate (55296 to 57343) or a code point in more bytes than
it needs SHALL be invalid.

#### Scenario: Half a character
- **WHEN** a UTF-8 program holds `FOR EACH c IN "a" + CHR$(195) + "b": PRINT c;: NEXT`
- **THEN** it prints ` 97  65533  98`

#### Scenario: A sequence cut short
- **WHEN** a UTF-8 program holds `FOR EACH c IN LEFT$("日", 2): PRINT c;: NEXT`
- **THEN** it prints ` 65533  65533`

### Requirement: FOR EACH over a string's characters
In a file with `COLLECTIONS` on, `FOR EACH variable IN text` SHALL run its body once for each character of the
string `text`, in order, with the variable holding the character's code point. `text` SHALL be any string
expression, evaluated once before the first pass. The loop SHALL be closed and left as the `FOR EACH` of
spec `language/enums` is.

#### Scenario: Characters in order
- **WHEN** a UTF-8 program holds `DIM c AS LONG`, `s$ = "Zü"` and `FOR EACH c IN s$: PRINT c;: NEXT`
- **THEN** it prints ` 90  252`

#### Scenario: The string changed in the body
- **WHEN** `s$` holds `"ab"` and a program holds `FOR EACH c IN s$: s$ = s$ + "x": NEXT` and `PRINT LEN(s$)`
- **THEN** the body runs twice, and it prints ` 4`

#### Scenario: An empty string
- **WHEN** `c` holds 9 and a program holds `FOR EACH c IN "": PRINT "in": NEXT` and `PRINT c`
- **THEN** it prints only ` 9`

#### Scenario: A FUNCTION's result
- **WHEN** a program holds `FOR EACH c IN Greeting$: PRINT c;: NEXT`, where `Greeting$` returns `"hi"`
- **THEN** it prints ` 104  105`, and the FUNCTION is called once

#### Scenario: A list of strings is still a list
- **WHEN** `names` is a `LIST OF STRING`, `n` is a `STRING`, and a file with `COLLECTIONS` on holds
  `FOR EACH n IN names`
- **THEN** it loops over the list's items, as before this change

### Requirement: The variable of a loop over a string
The variable of a `FOR EACH` over a string SHALL be a numeric variable that holds every code point: `LONG`,
`_UNSIGNED LONG`, `_INTEGER64`, `_UNSIGNED _INTEGER64`, `SINGLE`, `DOUBLE` or `_FLOAT`. Another variable
SHALL be a compile error at the variable.

#### Scenario: A LONG
- **WHEN** `c` is a `LONG` and a UTF-8 program holds `FOR EACH c IN "日": PRINT c: NEXT`
- **THEN** it prints ` 26085`

#### Scenario: A variable too small
- **WHEN** `i` is an `INTEGER` and a line is `FOR EACH i IN s$`
- **THEN** the compile fails at `i` with an error that says a character needs a `LONG`

#### Scenario: A string variable
- **WHEN** `ch$` is a `STRING` and a line is `FOR EACH ch$ IN s$`
- **THEN** the compile fails at `ch$` with an error that says the variable holds a code point, and names
  `Text.Char$`

### Requirement: FOR EACH over a string where the feature is off
In a file with `COLLECTIONS` off, a `FOR EACH` whose source names a string variable SHALL be a compile
error at the source that says the loop over a string is a language extension and names
`$EXTENSIONS:COLLECTIONS`. The feature SHALL NOT choose the program's strings.

#### Scenario: Only ENUM on
- **WHEN** a file holds `$EXTENSIONS:ENUM` and `FOR EACH c IN s$`, with `s$` a `STRING`
- **THEN** the compile fails at `s$` with an error that names `$EXTENSIONS:COLLECTIONS`

#### Scenario: The group turns the loop on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST`, `DIM c AS LONG` and `FOR EACH c IN "ab": PRINT c;: NEXT`
- **THEN** the file compiles and prints ` 97  98`

#### Scenario: The feature does not choose the program's strings
- **WHEN** a UTF-8 file holds `$EXTENSIONS:COLLECTIONS` and `PRINT LEN("é")`, and nothing chooses the
  program's strings
- **THEN** it prints ` 1`: the strings are code page 437

### Requirement: A text file holds the string's bytes
A string written to a file and a string read from one SHALL hold the file's bytes, unchanged, in every
program. So a UTF-8 program reads and writes UTF-8 text files with the statements QB64pe has.

#### Scenario: Written and read back
- **WHEN** a UTF-8 program writes `"東京"` with `PRINT #1,`, closes the file, and reads the line back with
  `LINE INPUT #1, s$`
- **THEN** the file holds the 6 bytes of the text and a line end, and `s$` equals `"東京"`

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

### Requirement: A program's output holds the string's bytes
What a `$CONSOLE` program prints to a redirected standard output SHALL be the bytes of its strings, in
every program.

#### Scenario: Redirected output
- **WHEN** a UTF-8 `$CONSOLE:ONLY` program holds `PRINT "é"` and its output is redirected to a file
- **THEN** the file holds the bytes 0xC3 0xA9 and a line end

### Requirement: The string encoding in the editor and the build cache
The language server SHALL check a document with its program's string encoding, the same as a build. A build
reused from the build cache SHALL have been made with the same string encoding.

#### Scenario: A character outside code page 437 in the editor
- **WHEN** a document in a folder whose `qb64rust.toml` holds `strings = "utf-8"` holds `PRINT "日"`
- **THEN** the language server reports no error

#### Scenario: The key changed
- **WHEN** a program is built, then `strings = "utf-8"` is added to its settings file, and it is built again
  with the build cache set
- **THEN** the second build is not the first one's executable

### Requirement: INKEY$ gives a typed character's bytes
In a program whose strings are UTF-8, a character typed into the program's window SHALL be given by one call
of `INKEY$` as its UTF-8 bytes, whatever the character, whether or not code page 437 has it. A key without a
character SHALL be given as before: `CHR$(0)` and its scancode, or a control byte. In a program whose strings
are code page 437, `INKEY$` SHALL give what it gave before this change. `_KEYHIT` and `_KEYDOWN` SHALL NOT
change.

#### Scenario: An accent
- **WHEN** a UTF-8 program reads `INKEY$` after `é` is typed
- **THEN** the string is the 2 bytes 195 169

#### Scenario: A character outside code page 437
- **WHEN** a UTF-8 program reads `INKEY$` after `東` is typed, and again after `€`
- **THEN** the strings are the 3 bytes 230 157 177, and the 3 bytes 226 130 172

#### Scenario: An arrow key
- **WHEN** a UTF-8 program reads `INKEY$` after the left arrow is pressed
- **THEN** the string is `CHR$(0) + CHR$(75)`

#### Scenario: A code page 437 program
- **WHEN** a program that chooses nothing reads `INKEY$` after `a` is typed
- **THEN** the string is `a`, as before this change

### Requirement: INPUT and LINE INPUT take typed characters
In a program whose strings are UTF-8, `INPUT` and `LINE INPUT` reading from the program's window SHALL take
each typed character, store its UTF-8 bytes, and echo it as `PRINT` would draw it. Backspace SHALL remove the
last character, all of its bytes.

#### Scenario: A name with an accent
- **WHEN** a UTF-8 program runs `LINE INPUT n$` in `SCREEN 0` and `José` and Enter are typed
- **THEN** `n$` is 5 bytes long, equals `"José"`, and the cell of the echo's fourth character holds 130

#### Scenario: Backspace over a character
- **WHEN** a UTF-8 program runs `LINE INPUT n$` and `aé`, a backspace, `b` and Enter are typed
- **THEN** `n$` equals `"ab"`

### Requirement: INPUT$ from the keyboard counts keys
In a program whose strings are UTF-8, `INPUT$(n)` reading the keyboard SHALL wait for `n` keys and give each
typed character's bytes whole, so its result may be longer than `n` bytes. From a file or from redirected
standard input, `INPUT$(n)` SHALL give `n` bytes, in every program.

#### Scenario: One key
- **WHEN** a UTF-8 program runs `k$ = INPUT$(1)` and `é` is typed
- **THEN** `k$` is the 2 bytes 195 169

#### Scenario: A file
- **WHEN** a UTF-8 program opens a file that holds `é` for `BINARY` and reads `INPUT$(1, #1)`
- **THEN** the result is the 1 byte 195

### Requirement: A Windows console shows and reads UTF-8
On Windows, a program whose strings are UTF-8 and that has a console SHALL set the console's output code page
to UTF-8 (65001) before its first statement, and SHALL put the old code page back when it ends. `INPUT` and
`LINE INPUT` reading a console SHALL give the typed text as UTF-8, on every version of Windows. A program
whose strings are code page 437 SHALL leave the console's code pages alone.

#### Scenario: The output code page
- **WHEN** a UTF-8 `$CONSOLE:ONLY` program reads the console's output code page with `GetConsoleOutputCP`
- **THEN** it is 65001

#### Scenario: A code page 437 program
- **WHEN** a `$CONSOLE:ONLY` program that chooses nothing reads `GetConsoleOutputCP`
- **THEN** it is the console's code page from before the program started

### Requirement: _SCREENPRINT types any character
On Windows, in a program whose strings are UTF-8, `_SCREENPRINT` SHALL type each character of its text,
including one above 127, so that the window in front receives that character.

#### Scenario: Typed into the program's own window
- **WHEN** a UTF-8 program clicks its own window, runs `_SCREENPRINT "é東"`, and reads `INKEY$` until empty
- **THEN** it reads `"é"` and then `"東"`
