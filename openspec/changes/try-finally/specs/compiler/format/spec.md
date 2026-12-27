# Spec Delta

## MODIFIED Requirements

### Requirement: Layout of a TRY block
In a file with `TRYCATCH` or `_TRYCATCH` on (spec `compiler/extensions`), the formatter SHALL indent the statements of
each part of a `TRY` block one level under the `TRY` line, and SHALL write `CATCH`, `FINALLY` and `END TRY` at the `TRY` line's
level.
The words `TRY`, `CATCH`, `FINALLY` and `END TRY` SHALL follow the keyword settings, written `Try`, `Catch`, `Finally`
and `End Try` in CamelCase.
Where `format.oneStatementPerLine` is on, a block written on one line SHALL be cut into its lines.

#### Scenario: A block in a SUB
- **WHEN** a SUB with no indentation holds a `TRY` block with another one in its `TRY` part, and is formatted with no setting
- **THEN** each part stands one level under its `Try`, and each `Catch` and `End Try` stands under its `Try`

#### Scenario: The underscore spelling
- **WHEN** a file with `$EXTENSIONS:_TRYCATCH` holds `_try`, `error 100`, `_catch` and `end _try`
- **THEN** the lines are `_Try`, `    Error 100`, `_Catch` and `End _Try`

#### Scenario: A block on one line
- **WHEN** a line is `try: error 100: catch: print err: end try`, and `format.oneStatementPerLine` is on
- **THEN** it becomes `Try`, `    Error 100`, `Catch`, `    Print Err` and `End Try`

#### Scenario: A FINALLY part
- **WHEN** a file with `$EXTENSIONS:TRYCATCH` holds the lines `try`, `x = 1`, `finally`, `close` and `end try`
- **THEN** they become `Try`, `    x = 1`, `Finally`, `    Close` and `End Try`
