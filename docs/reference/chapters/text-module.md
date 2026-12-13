# The Text module

`Text` is a standard module: a program gets it with `IMPORT Text`, and no file is needed on the machine. Its
functions count, cut, make and convert a string's characters, where a character is a code point and the functions
of QB64pe count bytes. In a UTF-8 program a character is one to four bytes; in a code page 437 program each byte
is one character ([Unicode strings](unicode-strings.md), [Modules](modules.md)).

## Using the module

`IMPORT Text` needs the language extension `MODULES` in the importing file. The module turns on what it uses in
its own lines, and exports only the functions of this chapter. Each function reads its argument and never changes
it. An error it raises, such as error 5 for a count below zero, is raised at the line that called it, as a
built-in's error is.
<!-- src: library/text "The Text module"; language/modules "A standard module"; language/modules "An error in a standard module"; verification\v88_d1_text_utf8 -->

The same call gives the answer of the program's strings: `Text.Count("é─")` is 2 in a UTF-8 program, and 2 in a
code page 437 program whose file is UTF-8, where each character is stored as one byte.
<!-- src: library/text "The Text module"; verification\v88_d2_text_cp437 -->

## Counting characters

`Text.Count(s$)` is the number of characters of `s$`, a `LONG`. A byte that is part of no character counts as
one.
<!-- src: library/text "Counting characters"; verification\v88_d1_text_utf8 -->

<!-- begin generated: example:text-module_1 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
DIM city AS STRING
city = "Zürich"
PRINT LEN(city); Text.Count(city)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

## Cutting by characters

`Text.Left$(s$, n)`, `Text.Right$(s$, n)` and `Text.Mid$(s$, start, n)` give the first `n` characters, the last
`n`, and `n` characters from character `start`, the first being 1. They cut between whole characters and keep
their bytes, and give fewer characters when the string has no more. An `n` below 0, or a `start` below 1, raises
error 5, as `LEFT$` and `MID$` do. Inside the module, and anywhere without `Text.`, `LEFT$`, `RIGHT$` and `MID$`
are the built-ins, which count bytes.
<!-- src: library/text "Cutting by characters"; language/modules "A module's procedure with a built-in's name"; verification\v88_d1_text_utf8 -->

<!-- begin generated: example:text-module_2 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
DIM word AS STRING
word = "日本語"
PRINT Text.Left$(word, 2); "|"; LEFT$(word, 3)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

<!-- begin generated: example:text-module_3 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
PRINT Text.Right$("café", 2)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

<!-- begin generated: example:text-module_4 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
PRINT Text.Mid$("naïve", 3, 2)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

## Characters and code points

`Text.Char$(code)` gives the bytes of the character `code` in the program's strings: 2 bytes for 233 in a UTF-8
program, the byte 130 in a code page 437 program. A code below 0 or above 1114111, a surrogate (55296 to 57343),
and in a code page 437 program a character with no code page 437 byte, raise error 5. `Text.Code(s$)` gives
the code point of the first character, and raises error 5 for an empty string, as `ASC` does.
<!-- src: library/text "A character from its code point"; library/text "The code point of a character"; verification\v88_d1_text_utf8; verification\v88_d2_text_cp437 -->

<!-- begin generated: example:text-module_5 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
PRINT Text.Char$(26085); LEN(Text.Char$(26085))
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

<!-- begin generated: example:text-module_6 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
PRINT Text.Code("é"); ASC("é")
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

`Text.Codes(s$)` gives the code points of all the characters as a `LIST OF LONG`, and `Text.FromCodes$(list)`
makes the string back, with the error of `Text.Char$` for a number that names no character. Both need
`COLLECTIONS` in the file that declares the list.
<!-- src: library/text "Characters as a list"; verification\v88_d1_text_utf8 -->

<!-- begin generated: example:text-module_7 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES, COLLECTIONS
IMPORT Text
DIM points AS LIST OF LONG
points = Text.Codes("aé")
PRINT points.Count; points[0]; points[1]
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

<!-- begin generated: example:text-module_8 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES, COLLECTIONS
IMPORT Text
DIM points AS LIST OF LONG
points = Text.Codes("日本")
points.Reverse
PRINT Text.FromCodes$(points)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

## Checking and converting

`Text.Valid(s$)` is -1 when every byte of `s$` is part of a character, and 0 otherwise; in a code page 437 program
it is always -1.
<!-- src: library/text "Checking a string"; verification\v88_d1_text_utf8 -->

<!-- begin generated: example:text-module_9 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
PRINT Text.Valid("日"); Text.Valid(LEFT$("日", 2))
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

`Text.Cp437ToUtf8$(s$)` turns code page 437 text, such as an old data file, into UTF-8: each byte above 127
becomes its character's bytes. `Text.Utf8ToCp437$(s$)` goes the other way, with `?` for a character code page
437 does not have and for a byte that is no character. Both do the same in every program.
<!-- src: library/text "Converting between the two encodings"; verification\v88_d3_text_data_file; verification\v88_d1_text_utf8 -->

<!-- begin generated: example:text-module_10 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
DIM old AS STRING
old = CHR$(130) + "t" + CHR$(130)
PRINT Text.Cp437ToUtf8$(old)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->

<!-- begin generated: example:text-module_11 -->
```qb64
$STRINGS:UTF8
$CONSOLE:ONLY
$EXTENSIONS:MODULES
IMPORT Text
DIM saved AS STRING
saved = Text.Utf8ToCp437$("été 日")
PRINT LEN(saved); ASC(saved, 1); RIGHT$(saved, 1)
END
```

Not run: QB64pe rejects a file with a `$STRINGS` line (DIVERGENCES-QB64PE.md D-094), so this example has no recording; it is built, not run. The module Text is run in verification\v88_d1_text_utf8 and v88_d2_text_cp437.
<!-- end generated -->
