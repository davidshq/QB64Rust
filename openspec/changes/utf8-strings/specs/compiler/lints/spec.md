# Spec Delta

## MODIFIED Requirements

### Requirement: Only the file being compiled
A warning of `used-once`, `unused-procedure`, `unused-label`, `hides-shared` or `unreachable` SHALL be given
only when the place it points to is in the file being compiled, not in a file that file includes with
`$INCLUDE`. The place of each lint is named in its own requirement. QB64pe's warnings SHALL be given wherever
QB64pe gives them, included files too. `undeclared-utf8`, `pds-function`, `never-set`, `single-fraction`, `sets-clock`, `chr-above-127`
and `hides-standard-module` SHALL be given for any file of the program.

#### Scenario: A toolbox include
- **WHEN** `main.bas` includes `mouse.bi`, which defines five SUBs, and calls one of them
- **THEN** no `unused-procedure` warning is given

#### Scenario: An unused SUB of the main file
- **WHEN** `main.bas` includes `mouse.bi` and defines a SUB of its own that nothing calls
- **THEN** one `unused-procedure` warning is given, at that SUB's name

### Requirement: Codes
Each lint warning SHALL carry a code: `used-once`, `unused-procedure`, `unused-label`, `hides-shared`,
`unreachable`, `undeclared-utf8`, `pds-function`, `never-set`, `single-fraction`, `sets-clock`, `chr-above-127` or `hides-standard-module` for ours, and `unused-variable`, `empty-select`, `duplicate-const` or
`debug-incompatible` for QB64pe's. No other warning SHALL carry a code.

#### Scenario: The code of a lint
- **WHEN** a program's only lint warning is for an unused label
- **THEN** that warning's code is `unused-label`

## ADDED Requirements

### Requirement: CHR$ of a byte above 127 in a UTF-8 program
In a program whose strings are UTF-8, each `CHR$` whose argument is a constant from 128 to 255 SHALL get
the warning `chr-above-127`. It SHALL say that the byte is no character by itself in a UTF-8 string, give
the code page 437 character of that byte with its code point, and name `Text.Char$` with that code point.
A program whose strings are code page 437 SHALL get no such warning.

#### Scenario: A box line from an old include file
- **WHEN** a UTF-8 program includes `box.bi`, whose line 4 holds `bar$ = STRING$(10, CHR$(196))`
- **THEN** `qb64rust -w` gives one `chr-above-127` warning at line 4 of `box.bi`, which names `─`, `U+2500`
  and `Text.Char$(9472)`

#### Scenario: A constant by name
- **WHEN** a UTF-8 program holds `CONST BLOCK = 219` and `PRINT CHR$(BLOCK)`
- **THEN** one `chr-above-127` warning is given at that `CHR$`

#### Scenario: A value known only at run time
- **WHEN** a UTF-8 program holds `PRINT CHR$(n)`
- **THEN** no `chr-above-127` warning is given

#### Scenario: A code page 437 program
- **WHEN** a program whose strings are code page 437 holds `PRINT CHR$(196)`
- **THEN** no `chr-above-127` warning is given

### Requirement: A file that hides a standard module
An `IMPORT` with no file named that finds a file of the user's with the name of a standard module SHALL get
the warning `hides-standard-module` at the imported name. It SHALL name the file found and say that the
standard module of that name is not used.

#### Scenario: A project's own text.bas
- **WHEN** `main.bas` holds `IMPORT Text`, and `text.bas` stands beside it
- **THEN** `qb64rust -w main.bas` gives one `hides-standard-module` warning at `Text`, which names `text.bas`

#### Scenario: In a module
- **WHEN** `main.bas` holds `IMPORT Words`, `words.bas` holds `IMPORT Text`, and `text.bas` stands beside them
- **THEN** `qb64rust -w main.bas` gives one `hides-standard-module` warning, at `Text` in `words.bas`

#### Scenario: A named file
- **WHEN** `main.bas` holds `IMPORT Text FROM "lib/text.bas"`
- **THEN** no `hides-standard-module` warning is given
