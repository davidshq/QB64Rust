# Unicode strings

`LEN` counts bytes, in every program: `LEN("é")` is 2 when the program's strings are UTF-8. A screen draws bytes:
`PRINT "é"` on a `SCREEN` shows the two code page 437 characters of its two bytes, `├⌐`. Within those two limits a
program may hold, read and write text in any language.

A string is a length and a run of bytes. A program chooses, once, what those bytes are: code page 437 text, the
default and what QB64pe's strings hold, or UTF-8 text. The pages of this area:
[$STRINGS](../entries/meta-strings.md), [$ENCODING](../entries/meta-encoding.md).

## Choosing UTF-8 strings

`$STRINGS:UTF8` in the main file, before its first statement, makes the program's strings UTF-8. Without it, the
`strings` key of the `[project]` table of `qb64rust.toml` decides, as `strings = "utf-8"`. With neither, the
strings are code page 437, and the program is built exactly as before. No edition chooses UTF-8 strings yet,
`next` included, since a screen still draws bytes.
<!-- src: language/unicode-strings "A program's strings hold one encoding"; language/unicode-strings "The $STRINGS line"; language/unicode-strings "The project's strings key" -->

The choice covers every file of the program. A `$STRINGS` line in an included file or a module is an error: the
main file chooses.
<!-- src: language/unicode-strings "The $STRINGS line" -->

## The program's text

In a UTF-8 program a string literal or a `DATA` item of a UTF-8 file holds the bytes the file holds, and any
character is accepted: `LEN("日本")` is 6. A source file that declares no encoding is UTF-8 when it is in the
project's folder: the settings file's folder, or the main file's folder when there is no settings file.
<!-- src: language/unicode-strings "Text of a UTF-8 file in a UTF-8 program"; compiler/source-encoding "A file's encoding"; verification\v88_b1_utf8_literals -->

An old include file saved as code page 437 joins a UTF-8 program without being rewritten. When it is outside the
project's folder, or declares `'$ENCODING:CP437`, each byte above 127 of its strings becomes the UTF-8 of its
code page 437 character: a box line `CHR$(196)` written as the byte 196 is the 3 bytes of `─`. A code page 437
file inside the project's folder that declares nothing is read as UTF-8, and its bytes above 127 are an error that
names `'$ENCODING:CP437`.
<!-- src: language/unicode-strings "Text of a code page 437 file in a UTF-8 program"; compiler/source-encoding "A UTF-8 file must be valid"; verification\v88_b3_cp437_include -->

## What counts bytes

Every function and statement of QB64pe treats a UTF-8 program's string as bytes, as before: `LEN`, `MID$`,
`LEFT$`, `RIGHT$`, `ASC`, `CHR$`, `INSTR`, `UCASE$`, `LCASE$`, comparison, `GET`, `PUT` and `_MEM`. `LEFT$("é",
1)` is one byte, half of the character, and `UCASE$` changes only the letters `a` to `z`.
<!-- src: language/unicode-strings "What keeps counting bytes"; verification\v88_b1_utf8_literals; verification\v88_b2_utf8_literals_twin -->

## Characters

A character is a Unicode code point, a number from 0 to 1114111. With the language extension `COLLECTIONS` on,
`FOR EACH c IN s$` runs its body once for each character of `s$`, with `c` holding its code point:

```basic
$STRINGS:UTF8
$EXTENSIONS:COLLECTIONS
DIM c AS LONG
FOR EACH c IN "Zü日": PRINT c;: NEXT   ' 90  252  26085
```

The string after `IN` is evaluated once, and the loop reads that copy, so a body that changes `s$` does not
change the loop. The variable is a `LONG`, `_UNSIGNED LONG`, `_INTEGER64`, `_UNSIGNED _INTEGER64`, `SINGLE`,
`DOUBLE` or `_FLOAT`: an `INTEGER` cannot hold every code point. `COLLECTIONS` does not choose the program's
strings.
<!-- src: language/unicode-strings "FOR EACH over a string's characters"; language/unicode-strings "The variable of a loop over a string"; language/unicode-strings "FOR EACH over a string where the feature is off"; verification\v88_c1_for_each_chars; verification\v88_c6_feature_not_strings -->

The same loop works in a code page 437 program, where each byte is one character with the code point of its
code page 437 character: `"é─"` gives 233 and 9472 in both kinds of program. A byte below 32 and the byte 127
give their own number.
<!-- src: language/unicode-strings "A character is a code point"; verification\v88_c2_same_text; verification\v88_c3_same_text_twin -->

In a UTF-8 program a byte that is part of no valid UTF-8 sequence is one character, 65533 (U+FFFD), and the
next character starts at the next byte. No error is raised. A sequence cut short, an encoding longer than it
needs, a surrogate and a number above 1114111 are invalid: `"a" + CHR$(195) + "b"` gives 97, 65533 and 98.
<!-- src: language/unicode-strings "Bytes that are no character"; verification\v88_c4_invalid_bytes -->

The standard module `Text` counts, cuts and converts by characters: `Text.Count("é")` is 1 where `LEN` gives 2
([The Text module](text-module.md)). `CHR$` gives one byte, so in a UTF-8 program `CHR$(196)` is no character.
The lint `chr-above-127` warns of it and names `Text.Char$(9472)`, the `─` that byte is in code page 437
([Lints](lints.md)).
<!-- src: library/text "The Text module"; compiler/lints "CHR$ of a byte above 127 in a UTF-8 program"; verification\v88_d1_text_utf8 -->

## Files, the console and the screen

A string written to a file and a string read from one hold the file's bytes, unchanged. So a UTF-8 program reads
and writes UTF-8 text files with `OPEN`, `PRINT #` and `LINE INPUT #`, and what a `$CONSOLE` program prints to a
redirected output is the string's bytes.
<!-- src: language/unicode-strings "A text file holds the string's bytes"; language/unicode-strings "A program's output holds the string's bytes"; verification\v88_b4_text_file; verification\v88_b6_console_output -->

A console window shows the bytes in its own code page. On a Windows whose console code page is 437, a UTF-8
program's `é` shows as `├⌐` there, as it does on a screen.
<!-- src: verification\v88_a5_console_bytes; verification\v88_b5_screen_bytes -->
