# library/text Specification

## Purpose
The standard module `Text`: functions that count, cut, make and convert a string's characters, where a
character is a code point (spec `language/unicode-strings`). A program gets them with `IMPORT Text`.

## Requirements

### Requirement: The Text module
`Text` SHALL be a standard module (spec `language/modules`, "A standard module"). It SHALL export the
functions of this spec and nothing else. Each function SHALL read a string's characters by the program's
string encoding, as spec `language/unicode-strings`, "A character is a code point" and "Bytes that are no
character", says. No function SHALL change its argument.

#### Scenario: Imported
- **WHEN** a UTF-8 program with `MODULES` on holds `IMPORT Text` and `PRINT Text.Count("東京")`, and no
  `text.bas` stands in its folders
- **THEN** it prints ` 2`

#### Scenario: A hidden helper
- **WHEN** a program holds `IMPORT Text` and names a procedure of the module that this spec does not list
- **THEN** the compile fails with the error that the module does not export the name

#### Scenario: The same answer in a code page 437 program
- **WHEN** a code page 437 program's UTF-8 file holds `IMPORT Text` and `PRINT Text.Count("é─"); LEN("é─")`
- **THEN** it prints ` 2  2`

### Requirement: Counting characters
`Text.Count(s$)` SHALL give the number of characters of `s$`, a `LONG`.

#### Scenario: Bytes and characters
- **WHEN** a UTF-8 program holds `s$ = "Zürich": PRINT LEN(s$); Text.Count(s$)`
- **THEN** it prints ` 7  6`

#### Scenario: An empty string
- **WHEN** a program holds `PRINT Text.Count("")`
- **THEN** it prints ` 0`

#### Scenario: A byte that is no character
- **WHEN** a UTF-8 program holds `PRINT Text.Count("a" + CHR$(195))`
- **THEN** it prints ` 2`

### Requirement: Cutting by characters
`Text.Left$(s$, n)`, `Text.Right$(s$, n)` and `Text.Mid$(s$, start, n)` SHALL give the first `n`
characters, the last `n` characters, and `n` characters from character `start`, where the first character
is 1. Each SHALL give whole characters with their bytes unchanged, and fewer characters when the string
has no more. `n` below 0, and `start` below 1, SHALL raise error 5, as `LEFT$` and `MID$` do.

#### Scenario: Whole characters
- **WHEN** a UTF-8 program holds `s$ = "日本語"` and
  `PRINT Text.Left$(s$, 1); "|"; Text.Mid$(s$, 2, 1); "|"; Text.Right$(s$, 1)`
- **THEN** its output is the bytes of `日|本|語`

#### Scenario: More than the string has
- **WHEN** a program holds `PRINT Text.Left$("ab", 5); Text.Mid$("ab", 3, 1); "."`
- **THEN** it prints `ab.`

#### Scenario: A count below zero
- **WHEN** a program holds `PRINT Text.Left$("ab", -1)`
- **THEN** error 5 is raised at that line

#### Scenario: Bytes that are no character are kept
- **WHEN** a UTF-8 program holds `s$ = CHR$(195) + "b": PRINT ASC(Text.Left$(s$, 1))`
- **THEN** it prints ` 195`

### Requirement: A character from its code point
`Text.Char$(code)` SHALL give the bytes of the character `code` in the program's string encoding. It SHALL
raise error 5 when `code` is below 0, above 1114111, or a surrogate (55296 to 57343), and in a code page
437 program when the character has no code page 437 byte.

#### Scenario: In a UTF-8 program
- **WHEN** a UTF-8 program holds `PRINT LEN(Text.Char$(233)); LEN(Text.Char$(26085)); Text.Char$(65)`
- **THEN** it prints ` 2  3 A`

#### Scenario: In a code page 437 program
- **WHEN** a code page 437 program holds `PRINT ASC(Text.Char$(233)); ASC(Text.Char$(9472))`
- **THEN** it prints ` 130  196`

#### Scenario: No code page 437 byte
- **WHEN** a code page 437 program holds `PRINT Text.Char$(26085)`
- **THEN** error 5 is raised at that line

#### Scenario: No code point
- **WHEN** a UTF-8 program holds `PRINT Text.Char$(55296)`
- **THEN** error 5 is raised at that line

### Requirement: The code point of a character
`Text.Code(s$)` SHALL give the code point of the first character of `s$`, a `LONG`. An empty string SHALL
raise error 5, as `ASC` does.

#### Scenario: The first character
- **WHEN** a UTF-8 program holds `PRINT Text.Code("日本"); ASC("日本")`
- **THEN** it prints ` 26085  230`

#### Scenario: An empty string
- **WHEN** a program holds `PRINT Text.Code("")`
- **THEN** error 5 is raised at that line

### Requirement: Characters as a list
`Text.Codes(s$)` SHALL give the code points of the characters of `s$`, in order, as a `LIST OF LONG`.
`Text.FromCodes$(codes)` SHALL give the string of the characters a `LIST OF LONG` names, and SHALL raise
the error of `Text.Char$` for a number that names no character.

#### Scenario: There and back
- **WHEN** a UTF-8 program with `COLLECTIONS` on holds `DIM c AS LIST OF LONG`, `c = Text.Codes("aé")`,
  `PRINT c.Count; c[1]` and `PRINT Text.FromCodes$(c) = "aé"`
- **THEN** it prints ` 2  233` and `-1`

#### Scenario: Reversed
- **WHEN** a UTF-8 program holds `c = Text.Codes("日本")`, `c.Reverse` and `PRINT Text.FromCodes$(c) = "本日"`
- **THEN** it prints `-1`

### Requirement: Checking a string
`Text.Valid(s$)` SHALL give -1 when every byte of `s$` is part of a character, and 0 otherwise. In a code
page 437 program it SHALL give -1 for every string.

#### Scenario: A cut character
- **WHEN** a UTF-8 program holds `PRINT Text.Valid("日"); Text.Valid(LEFT$("日", 2)); Text.Valid("")`
- **THEN** it prints `-1  0 -1`

### Requirement: Converting between the two encodings
`Text.Cp437ToUtf8$(s$)` SHALL give the UTF-8 bytes of the code page 437 text `s$`: a byte above 127 becomes
its character's UTF-8 bytes and a byte below 128 stays. `Text.Utf8ToCp437$(s$)` SHALL give the code page
437 bytes of the UTF-8 text `s$`, with the byte 63 (`?`) for a character that has no code page 437 byte and
for a byte that is no character. Both SHALL do the same in every program.

#### Scenario: An old data file in a UTF-8 program
- **WHEN** a UTF-8 program reads the single byte 0x82 from a file into `s$` and holds
  `PRINT Text.Cp437ToUtf8$(s$) = "é"`
- **THEN** it prints `-1`

#### Scenario: There and back
- **WHEN** a program holds a string `s$` of the bytes 128 to 255 and
  `PRINT Text.Utf8ToCp437$(Text.Cp437ToUtf8$(s$)) = s$`
- **THEN** it prints `-1`

#### Scenario: No code page 437 byte
- **WHEN** a UTF-8 program holds `PRINT Text.Utf8ToCp437$("a日")`
- **THEN** it prints `a?`
