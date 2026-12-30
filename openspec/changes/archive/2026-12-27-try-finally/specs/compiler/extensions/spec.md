# Spec Delta

## MODIFIED Requirements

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
