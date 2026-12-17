# Spec Delta: compiler/extensions

## MODIFIED Requirements

### Requirement: Named features and groups
Each language extension SHALL be a feature with a fixed name. A group SHALL be a fixed name for several
features. The features in this release SHALL be `ENUM`, `MODULES`, `COLLECTIONS`, `CALLPARENS`, `DIMINIT`,
`OPASSIGN`, `INTERPOLATION`, `RETURNVALUE` and `PARAMS`; the one group SHALL be `QB64RUST`, which holds all
nine. A feature that is off SHALL change nothing: the file SHALL compile as with no switch at all.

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

#### Scenario: The group without one feature
- **WHEN** a file holds `$EXTENSIONS:QB64RUST, !CALLPARENS` and the line `Show 3, 4`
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
