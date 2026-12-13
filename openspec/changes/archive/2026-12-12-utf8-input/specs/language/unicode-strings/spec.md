## MODIFIED Requirements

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

## ADDED Requirements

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
