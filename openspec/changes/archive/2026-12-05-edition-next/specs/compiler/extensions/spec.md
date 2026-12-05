## MODIFIED Requirements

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
