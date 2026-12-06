# Spec Delta

## ADDED Requirements

### Requirement: Extensions of a new project
`init` SHALL take `--extensions on|off`, an option only and never a question. Its default SHALL be on for a
new project and off in a folder with a `.bas` file. With it on, the file written SHALL hold `qb64rust =
true` under `[extensions]` (spec `compiler/extensions`). With it off, the file SHALL hold that line as a
comment and say that `qb64rust --list-extensions` names the extensions. The line of `--plan` SHALL hold
`extensions`, the default of the option.

#### Scenario: An empty folder
- **WHEN** `qb64rust init --yes` runs in an empty folder
- **THEN** `qb64rust.toml` has `qb64rust = true` under `[extensions]`, and an `ENUM` block typed into
  `main.bas` compiles with no `$EXTENSIONS` line

#### Scenario: An existing program
- **WHEN** `qb64rust init --yes` runs in a folder with `game.bas`, which holds `enum = 3`
- **THEN** the file turns no extension on, and `game.bas` builds to the same program as before

#### Scenario: Turned off for a new project
- **WHEN** `qb64rust init --yes --extensions off` runs in an empty folder
- **THEN** the file has the `[extensions]` line only as a comment

#### Scenario: A bad value
- **WHEN** `qb64rust init --yes --extensions yes` runs
- **THEN** the exit status is 1, the message says the value is `on` or `off`, and no file is written
