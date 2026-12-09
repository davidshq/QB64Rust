# Spec Delta

## MODIFIED Requirements

### Requirement: A file's encoding
Each source file of a program SHALL have one encoding, UTF-8 or code page 437, found in this order:

1. the file's own `'$ENCODING` line;
2. the `encoding` key of the `[project]` table of the program's `qb64rust.toml`, when the file is in the
   settings file's folder or a folder below it;
3. UTF-8 when that table holds `edition = "next"`, or the command line gives `--edition next` (spec
   `compiler/editions`), for a file in the same folders;
4. UTF-8 when the program's strings are UTF-8 (spec `language/unicode-strings`), for a file in the settings
   file's folder or below it, or, with no settings file, in the main file's folder or below it;
5. code page 437.

A file's encoding SHALL NOT pass to the files it includes: each included file is decided by the same five
steps.

#### Scenario: Nothing declared
- **WHEN** `p.bas` has no `'$ENCODING` line and no `qb64rust.toml` is found
- **THEN** `p.bas` is read as code page 437, and its C++ is the same as before this change

#### Scenario: The project's key
- **WHEN** `qb64rust.toml` holds `[project]` and `encoding = "utf-8"`, beside `main.bas`, which includes
  `ui\menu.bm`
- **THEN** both files are UTF-8

#### Scenario: A file's line wins
- **WHEN** the project's key is `"utf-8"` and `old.bi` holds the line `'$ENCODING:CP437`
- **THEN** `old.bi` is read as code page 437 and the project's other files as UTF-8

#### Scenario: A file outside the project's folder
- **WHEN** the project's key is `"utf-8"` and `main.bas` includes a library's file from the compiler's folder
- **THEN** that file is read as code page 437 unless it has its own line

#### Scenario: The next edition
- **WHEN** `qb64rust.toml` holds `[project]` and `edition = "next"`, and no `encoding` key
- **THEN** the project's files are UTF-8

#### Scenario: The next edition with the old encoding
- **WHEN** `qb64rust.toml` holds `edition = "next"` and `encoding = "cp437"` under `[project]`
- **THEN** the project's files are code page 437

#### Scenario: A UTF-8 program with no settings file
- **WHEN** no `qb64rust.toml` is found, `main.bas` starts with `$STRINGS:UTF8`, declares no encoding, and
  holds `PRINT LEN("日")`
- **THEN** `main.bas` is UTF-8, and the program prints ` 3`

#### Scenario: A UTF-8 program and a file outside its folder
- **WHEN** a UTF-8 program with no settings file includes `..\lib\box.bi`, which declares no encoding
- **THEN** `box.bi` is read as code page 437

#### Scenario: A UTF-8 program that keeps the old encoding
- **WHEN** `qb64rust.toml` holds `strings = "utf-8"` and `encoding = "cp437"` under `[project]`
- **THEN** the project's files are code page 437

### Requirement: A UTF-8 file must be valid
A file whose encoding is UTF-8 and whose bytes are not valid UTF-8 SHALL be a compile error at the first byte
that is not. The message SHALL name the byte and say how the file was declared: by its line, or by
`qb64rust.toml`. In a program whose strings are UTF-8 it SHALL also name the program's strings and the line
`'$ENCODING:CP437`. The program SHALL NOT be built.

#### Scenario: A code page 437 file in a UTF-8 project
- **WHEN** the project's key is `"utf-8"` and line 12 of `map.bm` holds the single byte 0xC4 in a string
- **THEN** the compile fails at line 12 of `map.bm`, and the message names the byte `0xC4` and `qb64rust.toml`

#### Scenario: A code page 437 file in a UTF-8 program
- **WHEN** a UTF-8 program with no settings file includes `box.bi` from the main file's folder, and `box.bi`
  declares nothing and holds the single byte 0xC4 in a string
- **THEN** the compile fails at that byte, and the message names `0xC4`, the program's UTF-8 strings and
  `'$ENCODING:CP437`

### Requirement: Text of a UTF-8 file
In a UTF-8 file of a program whose strings are code page 437, each character of a string literal and of a
`DATA` item SHALL be stored as its code page 437 byte. A character below 128 is its own byte. The program SHALL
be the one that the same text saved as code page 437 gives: the C++ written SHALL be the same. In a program
whose strings are UTF-8, spec `language/unicode-strings` says how the text is stored.

#### Scenario: A box-drawing character
- **WHEN** a UTF-8 file holds `PRINT LEN("─"); ASC("─")`
- **THEN** the program prints ` 1  196`

#### Scenario: The same C++ as the code page 437 file
- **WHEN** one program is saved once as code page 437 with the first line `'$ENCODING:CP437` and once as UTF-8
  with the first line `'$ENCODING:UTF8`, and both hold `╔══╗`, `é` and `√` in string literals and `DATA` items
- **THEN** the two builds write the same C++

#### Scenario: A DATA item without quotes
- **WHEN** a UTF-8 file holds `DATA café, "naïve"` and reads both items into strings
- **THEN** the strings are 4 and 5 bytes long

### Requirement: The characters of bytes 1 to 31 and 127
In a UTF-8 file of a program whose strings are code page 437, a string literal or `DATA` item SHALL also
accept the 32 symbols that code page 437 draws for the bytes 1 to 31 and 127 (`☺` to `▼`, and `⌂`), each stored
as its byte. A control character written as itself (such as a tab) SHALL be stored as its own byte.

#### Scenario: A heart
- **WHEN** a UTF-8 file holds `PRINT ASC("♥")`
- **THEN** the program prints ` 3`

#### Scenario: A heart in a UTF-8 program
- **WHEN** a UTF-8 file of a program whose strings are UTF-8 holds `PRINT LEN("♥")`
- **THEN** the program prints ` 3`: the string holds the character's UTF-8 bytes

### Requirement: A character outside code page 437
In a UTF-8 file of a program whose strings are code page 437, a character in a string literal or a `DATA`
item that has no code page 437 byte SHALL be a compile error at the character. The message SHALL show the
character and its code point, say that the program's strings hold code page 437 characters, and name
`$STRINGS:UTF8`. The program SHALL NOT be built.

#### Scenario: A Japanese character
- **WHEN** line 3 of a UTF-8 file is `PRINT "日本"`
- **THEN** the compile fails at line 3, column 8, and the message names `日`, `U+65E5` and `$STRINGS:UTF8`
