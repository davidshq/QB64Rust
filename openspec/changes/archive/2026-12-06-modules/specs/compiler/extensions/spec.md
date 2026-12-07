# Spec Delta

## MODIFIED Requirements

### Requirement: Named features and groups
Each language extension SHALL be a feature with a fixed name. A group SHALL be a fixed name for several
features. The features in this release SHALL be `ENUM` and `MODULES`; the one group SHALL be `QB64RUST`,
which holds both. A feature that is off SHALL change nothing: the file SHALL compile as with no switch at
all.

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

### Requirement: Listing the extensions
`qb64rust --list-extensions` SHALL print one line per feature, its name, what it adds and whether it has an
underscore spelling, then one line per group, its name and the features it holds, and exit with status 0.

#### Scenario: The list
- **WHEN** `qb64rust --list-extensions` is run
- **THEN** it prints three lines, beginning `ENUM`, `MODULES` and `QB64RUST`, the first naming `_ENUM` and the
  second `_MODULES`, and exits with status 0

## ADDED Requirements

### Requirement: Imported module files in the build cache
A build reused from the build cache SHALL have been made from the same text of every module file the
program imports, directly or through other modules.

#### Scenario: A module changed
- **WHEN** a program that imports `words.bas` is built, then `words.bas` is edited, and the program is built
  again with the build cache set
- **THEN** the second build is not the first one's executable
