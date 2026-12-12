## MODIFIED Requirements

### Requirement: What the next edition turns on
`edition = "next"` SHALL set these defaults: every fix of spec `compiler/fixes` on, the extensions group
`QB64RUST` on, the encoding `"utf-8"`, UTF-8 strings (spec `language/unicode-strings`), and declared variables
on. With declared variables on, the whole program SHALL be checked as if its main file began with
`OPTION _EXPLICIT`, as `qb64pe -e` checks it.

#### Scenario: A fix and an extension
- **WHEN** `qb64rust.toml` holds only `[project]` and `edition = "next"`, and `p.bas` uses an `ENUM` with no
  `$EXTENSIONS` line
- **THEN** `p.bas` builds, with every fix on

#### Scenario: An undeclared variable
- **WHEN** the project's edition is `"next"` and `p.bas` holds `x = 1` with no `DIM x`
- **THEN** the compile fails with the error `OPTION _EXPLICIT` gives for `x`, at that line

#### Scenario: An undeclared variable in an included file
- **WHEN** the project's edition is `"next"` and `p.bas` includes `lib.bm`, which holds `y = 2` with no `DIM y`
- **THEN** the compile fails at that line of `lib.bm`

#### Scenario: UTF-8 strings
- **WHEN** `qb64rust --edition next p.bas` runs with no settings file, and the UTF-8 `p.bas` holds
  `DIM s AS STRING: s = "é": PRINT LEN(s)`
- **THEN** the program prints ` 2`

### Requirement: Settings go over the edition
The edition SHALL only set defaults. A key of `[fixes]`, `[extensions]`, `encoding` or `strings` in the same
file SHALL go over the edition for what it names, as each one's own spec says, and so SHALL a file's
`$EXTENSIONS` and `'$ENCODING` lines and the main file's `$STRINGS` line. `explicit = true|false` under
`[project]` SHALL set declared variables on or off.

#### Scenario: The next edition without one fix
- **WHEN** the file holds `edition = "next"` under `[project]`, and `[fixes]` with `resume-after-block = false`
- **THEN** the program is built with every fix on except `resume-after-block`

#### Scenario: The next edition without declared variables
- **WHEN** the file holds `edition = "next"` and `explicit = false` under `[project]`, and `p.bas` holds `x = 1`
- **THEN** `p.bas` builds

#### Scenario: Declared variables without the next edition
- **WHEN** the file holds only `explicit = true` under `[project]`, and `p.bas` holds `x = 1`
- **THEN** the compile fails with the error `OPTION _EXPLICIT` gives for `x`

#### Scenario: A file of an old encoding in a next project
- **WHEN** the project's edition is `"next"` and `old.bi` holds the line `'$ENCODING:CP437`
- **THEN** `old.bi` is read as code page 437

#### Scenario: The next edition with code page 437 strings
- **WHEN** the file holds `edition = "next"` and `strings = "cp437"` under `[project]`
- **THEN** the program's strings are code page 437

### Requirement: Listing the editions
`qb64rust --list-editions` SHALL print one line per edition, its name first, followed by what it turns on, and
exit with status 0.

#### Scenario: The list
- **WHEN** `qb64rust --list-editions` runs
- **THEN** it prints two lines, beginning `next` and `qb64pe`, and the `next` line names the fixes, `QB64RUST`,
  UTF-8 source, UTF-8 strings and declared variables
