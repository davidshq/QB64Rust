# Spec Delta: language/error-handling

## ADDED Requirements

### Requirement: ERROR with a message
Where `TRYCATCH` is on, `ERROR n, message$` SHALL raise error `n` as `ERROR n` does, with `message$` as its message.
`_ERRORMESSAGE$` without a code SHALL then give that text, in a `CATCH` part and in a handler of `ON ERROR GOTO`, until the
next error, also one that a called procedure takes itself. `_ERRORMESSAGE$(code)` SHALL NOT change. Where `TRYCATCH` is
off, the second part SHALL be a syntax error, as in QB64pe.

#### Scenario: In a CATCH part
- **WHEN** a `TRY` part runs `ERROR 100, "The save file is from a newer version"`
- **THEN** in the `CATCH` part `ERR` is 100 and `_ERRORMESSAGE$` is that text

#### Scenario: The message of the next error
- **WHEN** after that block another `TRY` part opens a file that is missing
- **THEN** `_ERRORMESSAGE$` in its `CATCH` part is `File not found`

#### Scenario: The extension off
- **WHEN** a program with no `$EXTENSIONS` line holds `ERROR 100, "x"`
- **THEN** the compile fails at that line

### Requirement: The message in the program's report
When nothing takes an error raised with a message, the program's report SHALL show the text in place of the error's own.

#### Scenario: Nothing takes it
- **WHEN** a program with no handler and no `TRY` runs `ERROR 100, "No level file"`
- **THEN** its report shows `No level file` and the line, and the exit code is 1

### Requirement: Long and failing messages
A message of more than 1,024 bytes SHALL be cut to that length, and in a UTF-8 program after a whole character. An error
raised by evaluating the message SHALL be raised in place of error `n`.

#### Scenario: A long message
- **WHEN** a `TRY` part runs `ERROR 100, STRING$(2000, "x")`
- **THEN** in the `CATCH` part `LEN(_ERRORMESSAGE$)` is 1024

#### Scenario: A message that fails
- **WHEN** a `TRY` part runs `ERROR 100, ReadAll("nofile.txt")`, and the FUNCTION's `OPEN` fails
- **THEN** in the `CATCH` part `ERR` is 53

## MODIFIED Requirements

### Requirement: ERROR, ERR and ERL
`ERROR n` SHALL raise error `n`, rounded half to even when fractional (a value of 0 or less raises error 5;
errors the runtime treats as critical, such as 256, end the program even with a handler). `ERR` SHALL give the number of the error
being handled, 0 outside a handler and after `RESUME`. In a `CATCH` part (spec `language/try-blocks`) `ERR` SHALL give
the number of the error the part took, also after a call of a procedure that handled an error of its own; after
`END TRY`, and when a jump, `EXIT` or `RETURN` leaves the part, it SHALL be what it was before the block. `ERL` SHALL give the last numbered line passed before the
error, in the order the program ran, in any body and any included file (a numbered line of a handler counts
too), and 0 when no numbered line was passed; it keeps that value after `RESUME`. Its value is the line's number
as the old compiler writes it into its C++ (`verification\v54`): `10.5` gives 10.5, `50.` 50, `1.10` 1.1, and a
suffixed number with a leading zero is read as C++ reads it (`010&` gives 8, as recorded in `v54_x25`). `ERR` SHALL
be typed LONG (the old compiler types it `_UNSIGNED LONG`; error numbers are below 2^31, so both print the same).

#### Scenario: ERROR with unusual values
- **WHEN** `ERROR 0`, `ERROR 2.5`, `ERROR 3.5` and `ERROR 70000` are each handled by a handler that prints `ERR`
- **THEN** it prints 5, 2, 4 and 70000

#### Scenario: ERR and ERL in a handler
- **WHEN** `ERROR 6` is handled by a handler that prints `ERR; ERL`, and no line of the program has a number
- **THEN** it prints ` 6  0 `

#### Scenario: ERR in a CATCH part
- **WHEN** a `CATCH` part that took error 53 calls a SUB whose own `TRY` block takes error 100, and then prints `ERR`,
  and `ERR` is printed again after `END TRY`
- **THEN** it prints ` 53 ` and ` 0 `

#### Scenario: ERL after a numbered line
- **WHEN** the lines `10 PRINT "a"` and `20 ERROR 6` run, and the handler prints `ERL`
- **THEN** it prints ` 20 `

#### Scenario: ERL after an unnumbered line
- **WHEN** the line numbered 30 runs, then an unnumbered line raises an error whose handler prints `ERL`
- **THEN** it prints ` 30 `, as the old compiler records (`verification\v54_a_line_numbers`)

#### Scenario: ERL after a numbered handler
- **WHEN** a handler whose first line is numbered 900 has handled an error with `RESUME NEXT`, and an unnumbered
  line then raises another
- **THEN** `ERL` is 900 (`verification\v54_a_line_numbers`)

#### Scenario: ERL in a procedure
- **WHEN** a FUNCTION's line `70 ERROR 5` raises an error handled in the main module
- **THEN** `ERL` is 70 in the handler and after the call (`verification\v54_x22`)
