# compiler/extensions Specification

## Purpose
The extensions switch: named language extensions that QB64pe 4.7.0 does not accept, turned on for a source
file by a line in the file or by the project's settings file. With none turned on, the compiler accepts what
QB64pe accepts.

## Requirements

### Requirement: Named features and groups
Each language extension SHALL be a feature with a fixed name. A group SHALL be a fixed name for several
features. The features in this release SHALL be `ENUM`, `MODULES`, `COLLECTIONS`, `CALLPARENS`, `DIMINIT`,
`OPASSIGN`, `INTERPOLATION`, `RETURNVALUE`, `PARAMS`, `REFTYPES` and `TRYCATCH`; the one group SHALL be
`QB64RUST`, which holds all eleven. `REFTYPES` SHALL add the words `REF`, `NEW` and `NOTHING`, so it has an underscore spelling
(`_REFTYPES`: `_REF TYPE`, `_NEW` and `_NOTHING`). `TRYCATCH` SHALL add the words `TRY`, `CATCH` and `FINALLY`, so
it has one too (`_TRYCATCH`: `_TRY`, `_CATCH`, `_FINALLY` and `END _TRY`). A feature that is off SHALL change nothing: the file SHALL
compile as with no switch at all.

#### Scenario: Off is QB64pe's
- **WHEN** a program of the corpus or the verification suite that has no `$EXTENSIONS` line is built with no
  `[extensions]` table
- **THEN** the C++ written is the same as before this change

#### Scenario: A name the program already uses
- **WHEN** a program with no `$EXTENSIONS` line holds `enum = 3: PRINT enum`
- **THEN** it compiles and prints ` 3`

#### Scenario: The group turns modules on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then `IMPORT Words`, and `words.bas` beside it is a
  module that turns `MODULES` on
- **THEN** the file compiles

#### Scenario: The group turns collections on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then `DIM names AS LIST OF STRING`
- **THEN** the file compiles

#### Scenario: The group turns calls with parentheses on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST`, a `SUB Show` with two parameters, and the line `Show(3, 4)`
- **THEN** the file compiles

#### Scenario: The group turns declarations with a value on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then `DIM n AS LONG = 5`
- **THEN** the file compiles

#### Scenario: The group turns compound assignment on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then `n = 1: n += 1`
- **THEN** the file compiles

#### Scenario: The group turns interpolated strings on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then `n = 5: PRINT $"n is {n}"`
- **THEN** the file compiles

#### Scenario: The group turns RETURN with a value on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then a FUNCTION `Two%` whose body is
  `RETURN 2`
- **THEN** the file compiles

#### Scenario: The group turns copied arguments and BYREF on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then a SUB that begins
  `SUB Bump (BYREF n AS LONG)`
- **THEN** the file compiles

#### Scenario: The group turns shared records on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then a block `REF TYPE Side` with a field
  `name AS STRING`, closed by `END TYPE`
- **THEN** the file compiles

#### Scenario: The underscore spelling of REFTYPES
- **WHEN** a file holds `$EXTENSIONS:_REFTYPES`, then `nothing = 3`, then a block `_REF TYPE Side` closed by
  `END TYPE`, and `DIM s AS Side = _NEW Side`
- **THEN** the file compiles: `nothing` is a variable

#### Scenario: The group turns TRY blocks on
- **WHEN** a file holds `$EXTENSIONS:QB64RUST` and then a block `TRY`, `ERROR 100`, `CATCH`, `PRINT ERR`, `END TRY`
- **THEN** the file compiles

#### Scenario: The underscore spelling of TRYCATCH
- **WHEN** a file holds `$EXTENSIONS:_TRYCATCH`, then `try = 3`, then a block `_TRY`, `ERROR 100`, `_CATCH`,
  `PRINT ERR`, `_FINALLY`, `CLOSE`, `END _TRY`
- **THEN** the file compiles: `try` is a variable

#### Scenario: The group without one feature
- **WHEN** a file holds `$EXTENSIONS:QB64RUST, !CALLPARENS` and the line `Show 3, 4`
- **THEN** the file compiles

### Requirement: The $EXTENSIONS line
A line `$EXTENSIONS:` followed by one or more items separated by commas SHALL turn features on or off for the
file it stands in. An item SHALL be a feature's name or a group's name, with `!` before it to turn it off.
Names SHALL be read without regard to letter case, and blanks around an item SHALL be ignored. A file MAY
have several such lines; items SHALL be applied in order.

#### Scenario: One feature
- **WHEN** a file's first line is `$EXTENSIONS:ENUM`
- **THEN** `ENUM` is on in that file

#### Scenario: Several items on one line
- **WHEN** a file holds `$EXTENSIONS: qb64rust, !enum`
- **THEN** every feature of the group `QB64RUST` is on in that file except `ENUM`

#### Scenario: Several lines
- **WHEN** a file's first two lines are `$EXTENSIONS:!ENUM` and `$EXTENSIONS:ENUM`
- **THEN** `ENUM` is on in that file

### Requirement: Where the line stands
A `$EXTENSIONS` line SHALL stand before the first statement of its file: only blank lines, comments and
other metacommand lines MAY stand above it. A `$EXTENSIONS` line below a statement SHALL be a compile error
at that line, and SHALL change nothing. The lines of a file SHALL cover the whole file. A line SHALL follow
the rules of every metacommand line: it SHALL be the first thing on its line, and a line in a `$IF` branch
that is not taken SHALL have no effect.

#### Scenario: Below comments and another metacommand
- **WHEN** a file's lines are a comment, a blank line, `$CONSOLE`, `$EXTENSIONS:ENUM` and then an `ENUM`
  block
- **THEN** the file compiles

#### Scenario: Below a statement
- **WHEN** line 1 is `PRINT 1` and line 2 is `$EXTENSIONS:ENUM`
- **THEN** the compile fails at line 2 with an error that says the line must stand before the first
  statement

#### Scenario: In a branch that is not taken
- **WHEN** a file holds `$IF 0 THEN`, `$EXTENSIONS:ENUM`, `$END IF`, and then `enum = 3`
- **THEN** `ENUM` is off and the assignment compiles

### Requirement: A bad $EXTENSIONS line
A `$EXTENSIONS` line with no item, with an empty item, or with a name that is no feature and no group SHALL
be a compile error at that line. For an unknown name the error SHALL list the known features and groups.

#### Scenario: A misspelled name
- **WHEN** a file holds `$EXTENSIONS:ENUMS`
- **THEN** the compile fails at that line with an error that names `ENUMS` and lists `ENUM` and `QB64RUST`

#### Scenario: No item
- **WHEN** a file holds `$EXTENSIONS:` and nothing after the colon
- **THEN** the compile fails at that line

### Requirement: The setting is per file
A file's `$EXTENSIONS` lines SHALL cover that file only. A file included with `$INCLUDE` SHALL NOT get the
features of the file that includes it, and SHALL NOT give its own to that file. What a file declares with a
feature on (an enum and its members) SHALL be usable in every file of the program. A new form SHALL need
the feature in the file that writes it; spec `language/enums`, "An enum belongs to the whole program", names
the forms of `ENUM`.

#### Scenario: An included file with the feature off
- **WHEN** `main.bas` holds `$EXTENSIONS:ENUM` and includes `old.bi`, which has no such line and holds
  `enum = 3`
- **THEN** the program compiles, and `enum` in `old.bi` is a variable

#### Scenario: An enum from an included file
- **WHEN** `colors.bi` holds `$EXTENSIONS:ENUM` and an `ENUM Hue` block with a member `Red`, and
  `main.bas` has no `$EXTENSIONS` line, includes `colors.bi` and then holds `DIM c AS Hue: c = Hue.Red`
- **THEN** the program compiles

### Requirement: Extensions table of the settings file
The `[extensions]` table of the program's `qb64rust.toml` (the file of spec `compiler/fixes`) SHALL hold
`<name> = true|false` for a feature or a group, with the name in lower case, and MAY hold `<name> =
"underscore"` for a feature that adds words. It SHALL set the default for every source file in the settings
file's folder or below it. Groups SHALL be applied before single features. A file outside that folder SHALL
get no default. Before the table is applied, the default SHALL be the one the project's edition sets (spec
`compiler/editions`): nothing on for the edition `qb64pe`, and the group `QB64RUST` on for the edition `next`.

#### Scenario: A project default
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[extensions]` and `enum = true`, and `p.bas` has no
  `$EXTENSIONS` line
- **THEN** `ENUM` is on in `p.bas`

#### Scenario: A group with one feature off
- **WHEN** the table holds `enum = false` and `qb64rust = true`, in that order
- **THEN** every feature of `QB64RUST` is on except `ENUM`

#### Scenario: A file outside the project's folder
- **WHEN** the table turns `ENUM` on and `p.bas` includes a file from the compiler's own folder
- **THEN** `ENUM` is off in that included file

#### Scenario: The next edition without a table
- **WHEN** `qb64rust.toml` holds `[project]` and `edition = "next"`, no `[extensions]` table, and `p.bas` has no
  `$EXTENSIONS` line
- **THEN** every feature of `QB64RUST` is on in `p.bas`

#### Scenario: The next edition with one feature off
- **WHEN** `qb64rust.toml` holds `edition = "next"` under `[project]`, and `enum = false` under `[extensions]`
- **THEN** `ENUM` is off, and every other feature of `QB64RUST` is on

### Requirement: A file's lines go over the project's default
For each feature a file's `$EXTENSIONS` lines name, by itself or through a group, the file's setting SHALL
replace the project's default. Every feature the lines do not name SHALL keep the project's default.

#### Scenario: Turned off for one file
- **WHEN** `qb64rust.toml` holds `[extensions]` and `enum = true`, and `old.bas` in its folder holds
  `$EXTENSIONS:!ENUM` on line 1 and `enum = 3` on line 2
- **THEN** `old.bas` compiles

### Requirement: A bad extensions table
An unknown name in `[extensions]`, or a value that is not `true`, `false` or, for a feature that adds words,
`"underscore"`, SHALL be an error that names the file, the line and, for a name, the known names. The
program SHALL NOT be built.

#### Scenario: A misspelled name
- **WHEN** `qb64rust.toml` holds `[extensions]` and `enums = true`
- **THEN** the compile fails with an error naming `qb64rust.toml`, its line 2 and the known names, and exit
  status 1

### Requirement: No settings file wanted
With `--no-settings` (spec `compiler/cli`) the `[extensions]` table SHALL NOT be read. A file's own
`$EXTENSIONS` lines SHALL still count.

#### Scenario: The table is not read
- **WHEN** `qb64rust.toml` turns `ENUM` on, `p.bas` holds `enum = 3` and no `$EXTENSIONS` line, and
  `qb64rust --no-settings p.bas` is run
- **THEN** `p.bas` compiles

### Requirement: The plain spelling and the underscore spelling
A feature that adds words SHALL have two spellings and SHALL be on with one of them at a time. Its name
turns it on with the plain words; its name with an underscore before it (`_ENUM`) turns it on with each
word spelled with an underscore, and leaves the plain words ordinary names. The last item that names the
feature SHALL decide. `!` before either name SHALL turn the feature off. A group SHALL turn a feature on
with the plain words.

#### Scenario: Only the underscore words
- **WHEN** a file holds `$EXTENSIONS:_ENUM`, then `enum = 3`, then an `_ENUM Hue` block closed by
  `END _ENUM`
- **THEN** the file compiles: `enum` is a variable and the block is an enum

#### Scenario: In a project that has the group on
- **WHEN** `qb64rust.toml` holds `qb64rust = true` under `[extensions]`, and a file in its folder holds
  `$EXTENSIONS:_ENUM` and then `enum = 3`
- **THEN** the file compiles: its line changed the feature's spelling, and `enum` is a variable

#### Scenario: The last item decides
- **WHEN** a file holds `$EXTENSIONS:_ENUM, ENUM` and then `enum = 3`
- **THEN** the compile fails at `enum`, which is a reserved word there

#### Scenario: A project default with underscores
- **WHEN** the table holds `enum = "underscore"` and a file in the folder holds `enum = 3` and an `_ENUM`
  block
- **THEN** the file compiles

### Requirement: A feature that reserves no word has one spelling
A feature that reserves no word SHALL have no underscore spelling. `COLLECTIONS`, `CALLPARENS`, `DIMINIT`,
`OPASSIGN`, `INTERPOLATION`, `RETURNVALUE` and `PARAMS` are such features: the name of any of them with an
underscore before it SHALL be the error of an unknown name.

#### Scenario: The underscore name
- **WHEN** a file holds `$EXTENSIONS:_COLLECTIONS`
- **THEN** the compile fails at that line with the error of "A bad $EXTENSIONS line" for an unknown name

#### Scenario: The underscore name of CALLPARENS
- **WHEN** a file holds `$EXTENSIONS:_CALLPARENS`
- **THEN** the compile fails at that line with the error of "A bad $EXTENSIONS line" for an unknown name

#### Scenario: The underscore name of DIMINIT
- **WHEN** a file holds `$EXTENSIONS:_DIMINIT`
- **THEN** the compile fails at that line with the error of "A bad $EXTENSIONS line" for an unknown name

#### Scenario: The underscore name of OPASSIGN
- **WHEN** a file holds `$EXTENSIONS:_OPASSIGN`
- **THEN** the compile fails at that line with the error of "A bad $EXTENSIONS line" for an unknown name

#### Scenario: The underscore name of INTERPOLATION
- **WHEN** a file holds `$EXTENSIONS:_INTERPOLATION`
- **THEN** the compile fails at that line with the error of "A bad $EXTENSIONS line" for an unknown name

#### Scenario: The underscore name of RETURNVALUE
- **WHEN** a file holds `$EXTENSIONS:_RETURNVALUE`
- **THEN** the compile fails at that line with the error of "A bad $EXTENSIONS line" for an unknown name

#### Scenario: The underscore name of PARAMS
- **WHEN** a file holds `$EXTENSIONS:_PARAMS`
- **THEN** the compile fails at that line with the error of "A bad $EXTENSIONS line" for an unknown name

#### Scenario: Beside a feature with the underscore spelling
- **WHEN** a file holds `$EXTENSIONS:_ENUM, COLLECTIONS`, then `enum = 3`, then
  `DIM names AS LIST OF STRING`
- **THEN** the file compiles

### Requirement: Listing the extensions
`qb64rust --list-extensions` SHALL print one line per feature, its name, what it adds and whether it has an
underscore spelling, then one line per group, its name and the features it holds, and exit with status 0.

#### Scenario: The list
- **WHEN** `qb64rust --list-extensions` is run
- **THEN** it prints ten lines, beginning `ENUM`, `MODULES`, `COLLECTIONS`, `CALLPARENS`, `DIMINIT`,
  `OPASSIGN`, `INTERPOLATION`, `RETURNVALUE`, `PARAMS` and `QB64RUST`, the first naming `_ENUM` and the
  second `_MODULES`, and exits with status 0

### Requirement: Extensions and the build cache
A build reused from the build cache SHALL have been made with the same `[extensions]` defaults.

#### Scenario: Built again with a feature turned on
- **WHEN** a program is built, then `enum = true` is added to its settings file's `[extensions]` table, and
  it is built again with the build cache set
- **THEN** the second build is not the first one's executable

### Requirement: Imported module files in the build cache
A build reused from the build cache SHALL have been made from the same text of every module file the
program imports, directly or through other modules.

#### Scenario: A module changed
- **WHEN** a program that imports `words.bas` is built, then `words.bas` is edited, and the program is built
  again with the build cache set
- **THEN** the second build is not the first one's executable
