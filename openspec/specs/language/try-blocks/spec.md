# language/try-blocks Specification

## Purpose
The structured handling of run-time errors where the language extension `TRYCATCH` is on: the block `TRY … CATCH … END
TRY`, which errors it takes, how an error rises through calls, and what a failing statement leaves behind. QB64pe has
none of it, so every rule is this project's own and its programs are judged by reviewed outputs.

## Requirements

### Requirement: The TRY block
Where `TRYCATCH` is on, `TRY`, statements, `CATCH`, statements and `END TRY` SHALL be a block. It SHALL be accepted in the
main module, in a SUB, in a FUNCTION and in the procedures and top level of a module file, and inside any other block,
another `TRY` among them. Either part MAY be empty.

#### Scenario: In a loop
- **WHEN** a `FOR` over three file names holds a `TRY` that opens each, and the second file is missing
- **THEN** the first and third are opened, and the `CATCH` part runs once

#### Scenario: In a module
- **WHEN** a module's SUB holds a `TRY` block whose `OPEN` fails
- **THEN** the module compiles, and its `CATCH` part runs

### Requirement: Which part of a TRY block runs
When no statement of the `TRY` part raises an error that the block takes, the `CATCH` part SHALL NOT run. When one does,
the rest of the `TRY` part SHALL NOT run, and the `CATCH` part SHALL run. In both cases the program SHALL go on after
`END TRY`.

#### Scenario: Nothing fails
- **WHEN** the `TRY` part prints `a`, the `CATCH` part prints `b`, and `c` is printed after `END TRY`
- **THEN** the output is `a`, `c`

#### Scenario: A missing file
- **WHEN** the `TRY` part holds `OPEN "nofile.txt" FOR INPUT AS #1` and then prints `opened`, and the `CATCH` part prints
  `ERR`
- **THEN** ` 53 ` is printed and `opened` is not

### Requirement: Which errors CATCH takes
A `TRY` block SHALL take every error that a handler of `ON ERROR GOTO` may take, whether a statement raises it or `ERROR`
does: a missing file, bad data, and a mistake in the program such as a bad subscript (user, 2026-12-26). The errors that
end a program past every handler SHALL end it inside a block too: 300 to 315, which are the memory errors and a failed
`_ASSERT`, and 256, 257, 259 to 261, 270, 271 and 502 to 518.

#### Scenario: A bad subscript
- **WHEN** a `TRY` part stores into an element outside its array's bounds
- **THEN** the `CATCH` part runs with `ERR` 9, and the program goes on after `END TRY`

#### Scenario: After a bug the program goes on
- **WHEN** a loop calls a SUB in a `TRY` part for the numbers 1 to 5, and the SUB stores into `parts(n)` of an array of 3
- **THEN** the first three calls finish, the `CATCH` part runs for 4 and for 5, and the statements after the loop run

#### Scenario: A failed _ASSERT
- **WHEN** a file with `$ASSERTS` runs `_ASSERT 1 = 2` in a `TRY` part
- **THEN** the program ends with "_ASSERT failed" and the exit code 1, and the `CATCH` part does not run

#### Scenario: The program's own number
- **WHEN** a `TRY` part runs `ERROR 100`
- **THEN** the `CATCH` part runs with `ERR` 100

#### Scenario: The limits
- **WHEN** `ERROR 1`, `ERROR 49`, `ERROR 91` and `ERROR 255` each run in a `TRY` part under an `ON ERROR` handler
- **THEN** the `CATCH` parts get all four, and the handler none

### Requirement: An error rises to the nearest TRY
An error that a block may take SHALL go to the innermost `TRY` part being run, in the procedure that raised it or in
one that called it. Each procedure between them SHALL be left at once, as `EXIT SUB` leaves it: no further statement of it
runs, and its strings, lists, maps and shared records are freed. The statement that made the call SHALL be abandoned.
When no `TRY` part is being run, the error SHALL be handled where it was raised, as without the extension.

#### Scenario: Two calls deep
- **WHEN** a `TRY` part calls `Outer`, which calls `Inner`, whose `OPEN` fails, and each prints a line after its call or
  its `OPEN`
- **THEN** the `CATCH` part runs, and neither line is printed

#### Scenario: From a FUNCTION in an expression
- **WHEN** a `TRY` part runs `PRINT "a"; Size("nofile.txt"); "b"` and the FUNCTION's `OPEN` fails
- **THEN** `a` is printed, `b` is not, and the `CATCH` part runs

#### Scenario: No TRY anywhere
- **WHEN** a SUB's `OPEN` fails and no `TRY` part is being run
- **THEN** the program reports the error with the line of the `OPEN`, as it does today

#### Scenario: Beside ON ERROR
- **WHEN** `ON ERROR GOTO handler` is set and a `TRY` part's `OPEN` fails
- **THEN** the `CATCH` part runs and the handler does not

### Requirement: An error in the CATCH part
A `CATCH` part SHALL NOT be protected by its own block. An error raised in it SHALL go to the next `TRY` part around it, in
the same procedure or a calling one, or be handled as without the extension.

#### Scenario: Passed on
- **WHEN** an inner `CATCH` part runs `ERROR ERR, _ERRORMESSAGE$` inside an outer `TRY` part
- **THEN** the outer `CATCH` part runs with the same `ERR` and the same message

#### Scenario: Not protected
- **WHEN** a `CATCH` part of a `TRY` with no other `TRY` around it runs `ERROR 100`
- **THEN** the program ends with error 100

### Requirement: Leaving a TRY block
`RETURN`, `EXIT SUB`, `EXIT FUNCTION`, `EXIT` of a loop around the block, and `GOTO` to a label outside it SHALL leave either
part of a block. After that the block SHALL take no error. `RETURN` here is the one of `RETURNVALUE`, which leaves a
procedure.

#### Scenario: RETURN from the TRY part
- **WHEN** a FUNCTION's `TRY` part runs `RETURN 5`, and the caller, with no `TRY` of its own, then runs `ERROR 100`
- **THEN** the FUNCTION gives 5, and the error ends the program

#### Scenario: EXIT FOR
- **WHEN** a `TRY` part inside a `FOR` runs `EXIT FOR`, and `ERROR 100` stands after the `NEXT`
- **THEN** the block's `CATCH` part does not run

#### Scenario: EXIT CASE
- **WHEN** either part of a block in a `CASE` runs `EXIT CASE`
- **THEN** the program goes on at the end of that `CASE`, also when a `SELECT` stands further down in the part or after the
  block

### Requirement: Jumps into a part
A jump into either part from outside it, from the other part among them, SHALL be a compile error that names the `TRY` and
its line, in every edition. That holds for every statement that names a label: `GOTO`, `GOSUB`, `ON … GOTO`,
`ON ERROR GOTO`, `RESUME`, `RUN` and the events.

#### Scenario: A jump in
- **WHEN** `GOTO inside` stands above a `TRY` whose part holds the label `inside`
- **THEN** the compile fails at `inside`

### Requirement: No GOSUB in a part
`GOSUB` and `ON … GOSUB` in either part of a block SHALL be a compile error that says to write a SUB. The `RETURN` of a
`GOSUB` in either part SHALL be one that says to write it after `END TRY`. `ON TIMER`, `ON KEY` and `ON STRIG` with
`GOSUB label` only set a handler, and SHALL be accepted.

#### Scenario: A GOSUB
- **WHEN** a `TRY` part holds `GOSUB helper`
- **THEN** the compile fails there, and the error says to write a SUB

#### Scenario: The RETURN of a GOSUB
- **WHEN** the lines of a `GOSUB` hold a `TRY` block with a `RETURN` in it
- **THEN** the compile fails at the `RETURN`, and the error says to write it after `END TRY`

#### Scenario: An event's handler
- **WHEN** a `TRY` part holds `ON TIMER(1) GOSUB tick`
- **THEN** the program compiles

### Requirement: An error in a block's header
When an `IF`, `ELSEIF`, `SELECT CASE`, `CASE`, `FOR`, `WHILE`, `DO` or `LOOP` line inside a `TRY` part raises an error that a
block takes, no statement of the header's block SHALL run.

#### Scenario: An IF
- **WHEN** a `TRY` part holds `IF Size("nofile.txt") > 0 THEN PRINT "big" ELSE PRINT "small"`, and `Size` raises error 53
- **THEN** neither word is printed, and the `CATCH` part runs

#### Scenario: A CASE and a FOR
- **WHEN** the FUNCTION that fails stands in a `CASE` line, or gives the limit of a `FOR`
- **THEN** neither the branch nor the loop's body runs, and the `CATCH` part runs

### Requirement: A failing statement stores nothing
In a file where `TRYCATCH` is on, a statement in which an error is raised SHALL store nothing into the target of an
assignment, inside a `TRY` block and outside one, whichever error it is. The several targets of one assignment SHALL all
keep their values when its call raises an error. What a procedure changed through a `BYREF` parameter or a shared variable
before it failed SHALL stay changed.

#### Scenario: A number
- **WHEN** `x = 7`, then `x = ASC("")` under an `ON ERROR` handler that resumes next
- **THEN** `x` is 7

#### Scenario: A string from a FUNCTION
- **WHEN** `text` holds `old`, and a `TRY` part runs `text = ReadAll("nofile.txt")`, whose `OPEN` fails
- **THEN** `text` is `old`

#### Scenario: Several targets
- **WHEN** `ok, text = Load("nofile.txt")` fails inside `Load`
- **THEN** `ok` and `text` keep their values

#### Scenario: The extension off
- **WHEN** the first scenario's program is built with no `$EXTENSIONS` line and no edition
- **THEN** `x` is 0, as with QB64pe

### Requirement: A failing statement does nothing more
In a file where `TRYCATCH` is on, and in every file of a program that holds a `TRY`, a statement in which an error is raised
SHALL carry out no built-in statement, no built-in function that changes something and no library call after the part that
raised it. `RND` MAY still take its next number.

#### Scenario: A file is not opened
- **WHEN** a `TRY` part runs `OPEN "scores" + Suffix$ FOR OUTPUT AS #1`, and `Suffix$` raises error 100
- **THEN** no file `scores` is made, and the `CATCH` part runs with `ERR` 100

#### Scenario: Under a handler
- **WHEN** `MKDIR "saves" + CHR$(-1)` runs under an `ON ERROR` handler that resumes next
- **THEN** the handler gets error 5, and no folder is made

### Requirement: An event's SUB is on its own
A `TRY` part that a timer, key or joystick event interrupts SHALL NOT take an error of the event's SUB. A `TRY` block inside
that SUB SHALL work as in any other.

#### Scenario: A timer
- **WHEN** a `TRY` part waits in a loop, and the SUB of `ON TIMER` runs `ERROR 100` with no `TRY` of its own
- **THEN** the program reports error 100, and the `CATCH` part does not run

### Requirement: Where checking is off
In a `TRY` part, an error raised by a statement below `$CHECKING:OFF` SHALL be taken no later than the next statement with
checking on, and no later than the end of the `TRY` part or the jump, `EXIT` or `RETURN` that leaves it. An error still
pending from before the block SHALL be handled where the block starts, and the block SHALL NOT take it.

#### Scenario: The whole part unchecked
- **WHEN** every statement of a `TRY` part stands below `$CHECKING:OFF`, and its `OPEN` fails
- **THEN** the `CATCH` part runs

#### Scenario: An unchecked way out
- **WHEN** a `TRY` part below `$CHECKING:OFF` runs `ERROR 100` and then `EXIT FOR`
- **THEN** the `CATCH` part runs, and the loop is not left

#### Scenario: An error from before the block
- **WHEN** a statement below `$CHECKING:OFF` fails just above a `TRY`, under an `ON ERROR` handler that resumes next
- **THEN** the handler gets the error, and the `TRY` part runs

### Requirement: Compile errors of the block
Each of these SHALL be a compile error at the line named: a `TRY` with no `CATCH`, at the `TRY`; a `TRY` with no `END TRY`, at
the `TRY`; a second `CATCH` in one block, at the second; `CATCH` or `END TRY` outside a block, at the word; and a `TRY` in
`SUB _GL`, at the `TRY`.

#### Scenario: No CATCH
- **WHEN** a block is `TRY`, `CLOSE #1`, `END TRY`
- **THEN** the compile fails at `TRY` with an error that says the block needs a `CATCH`

### Requirement: Forms from other languages
A name after `CATCH` SHALL be a compile error that names `ERR` and `_ERRORMESSAGE$`. `FINALLY` alone on a line inside a
block SHALL be one that says there is no `FINALLY`, and to write the statements after `END TRY`.

#### Scenario: CATCH e
- **WHEN** a line is `CATCH e`
- **THEN** the compile fails there, and the error names `ERR` and `_ERRORMESSAGE$`

#### Scenario: FINALLY
- **WHEN** a line inside a `TRY` block is `FINALLY`
- **THEN** the compile fails there, and the error says to write the statements after `END TRY`

### Requirement: The words where TRYCATCH is off
Where `TRYCATCH` is off, `try`, `catch` and `end try` SHALL be what they are in QB64pe: ordinary names, and a syntax error.
Where only a `TRY` block is missing the extension, the error at `TRY` SHALL name the extension and how to turn it on.

#### Scenario: Names
- **WHEN** a program with no `$EXTENSIONS` line holds `try = 1: catch = 2: PRINT try + catch`
- **THEN** it compiles and prints ` 3 `

#### Scenario: The block with the extension off
- **WHEN** a program with no `$EXTENSIONS` line holds a block closed by `END TRY`
- **THEN** the compile fails, and the error names `$EXTENSIONS:TRYCATCH`
