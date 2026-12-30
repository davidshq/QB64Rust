# Spec Delta

## MODIFIED Requirements

### Requirement: The call stack of a runtime error
A call-trace build SHALL add a block that starts with the line `Call stack:` to the message of an untrapped
runtime error. The block SHALL follow the error's text and come before `Continue?`, which the edition `next` does not ask (spec
`compiler/editions`). Where `FINALLY` parts ran
before the report (spec `language/try-blocks`), the rows SHALL be those of the moment the error was raised. The lines before it SHALL be
those of a build without the call trace. Each row SHALL be indented by two spaces, the innermost first.

#### Scenario: An error in a SUB
- **WHEN** `main.bas` calls `outer` on line 3, `outer` calls `inner` on line 8, and line 12 in `inner` runs
  `ERROR 5`, with `QB64PE_NOPROMPT=y`
- **THEN** stderr holds `Runtime error: Line: 12 (in main module)`, `Illegal function call`, `Call stack:`,
  and the rows `SUB inner (main.bas:12)`, `SUB outer (main.bas:8)`, `Main module (main.bas:3)`

#### Scenario: An error in the main module
- **WHEN** line 4 of the main module runs `ERROR 5` with no procedure running
- **THEN** the block has the one row `Main module (main.bas:4)`

#### Scenario: The dialog
- **WHEN** the same program, of the edition `qb64pe`, runs without `QB64PE_NOPROMPT`
- **THEN** the dialog's text holds the same block, and `Continue?` after it

#### Scenario: After a FINALLY part
- **WHEN** in a program of `next` `inner` runs `ERROR 5` in a block with a `FINALLY` part that calls a SUB `tidy`, `outer`
  called `inner`, and there is no `CATCH`
- **THEN** the rows name `inner` at the line of the `ERROR`, `outer` and the main module, and not `tidy`
