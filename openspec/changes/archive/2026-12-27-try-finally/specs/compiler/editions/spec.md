# Spec Delta

## ADDED Requirements

### Requirement: An error that nothing takes in the next edition
In the edition `next`, an error that no `TRY` block takes SHALL end the program with the exit code 1, after the open `FINALLY`
parts have run (spec `language/try-blocks`). The program SHALL show its report and SHALL NOT ask whether to go on (user,
2026-12-26): a message box SHALL have only an "OK", and `QB64PE_NOPROMPT=continue` SHALL work as `QB64PE_NOPROMPT=y`. No setting
SHALL change this. The edition `qb64pe` SHALL keep the question.

#### Scenario: The setting that goes on
- **WHEN** a program of `next` stores into `a(9)` of an array of 3 on line 5, a `PRINT` stands on line 6, and it runs with
  `QB64PE_NOPROMPT=continue`
- **THEN** the `PRINT` does not run, and the exit code is 1

#### Scenario: The message box
- **WHEN** the same program has a window and runs without `QB64PE_NOPROMPT`
- **THEN** its message box has an "OK" and no "Continue?", and the program ends after it

#### Scenario: The edition qb64pe goes on
- **WHEN** the program of the first scenario is built in the edition `qb64pe` and runs with `QB64PE_NOPROMPT=continue`
- **THEN** the `PRINT` runs

### Requirement: The number in the next edition's report
In the edition `next`, the report of an error that nothing takes SHALL give the error's text followed by its number, as
`Subscript out of range (error 9)`. A program of the edition `qb64pe` SHALL keep QB64pe's text.

#### Scenario: The text on stderr
- **WHEN** a program of `next` stores into `a(9)` of an array of 3 on line 5, with `QB64PE_NOPROMPT=y`
- **THEN** stderr holds `Runtime error: Line: 5 (in main module)` and `Subscript out of range (error 9)`, and the exit code
  is 1

#### Scenario: A message of the program's own
- **WHEN** a program of `next` runs `ERROR 100, "No level file"` with no `TRY`
- **THEN** its report shows `No level file (error 100)`

#### Scenario: The edition qb64pe
- **WHEN** the program of "The text on stderr" is built in the edition `qb64pe`
- **THEN** its report shows `Subscript out of range` with no number
