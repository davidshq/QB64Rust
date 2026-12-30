# language/try-blocks Specification

## Purpose
The structured handling of run-time errors where the language extension `TRYCATCH` is on: the block `TRY … CATCH … FINALLY … END
TRY`, which errors it takes, when its `FINALLY` part runs, how an error rises through calls, and what a failing statement leaves behind. QB64pe has
none of it, so every rule is this project's own and its programs are judged by reviewed outputs.

## Requirements

### Requirement: The TRY block
Where `TRYCATCH` is on, `TRY`, statements and `END TRY` SHALL be a block with a `CATCH` part, a `FINALLY` part or both between
them: `CATCH` and its statements, then `FINALLY` and its statements. It SHALL be accepted in the main module, in a SUB, in a
FUNCTION and in the procedures and top level of a module file, and inside any other block, another `TRY` among them. Each
part MAY be empty.

#### Scenario: In a loop
- **WHEN** a `FOR` over three file names holds a `TRY` that opens each, and the second file is missing
- **THEN** the first and third are opened, and the `CATCH` part runs once

#### Scenario: In a module
- **WHEN** a module's SUB holds a `TRY` block whose `OPEN` fails
- **THEN** the module compiles, and its `CATCH` part runs

#### Scenario: All three parts
- **WHEN** a block holds `TRY`, `CATCH`, `FINALLY` and `END TRY`, each part with a statement
- **THEN** the program compiles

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
An error that a block may take SHALL go to the innermost `TRY` part being run whose block has a `CATCH`, in the procedure
that raised it or in one that called it. Each procedure between them SHALL be left at once, as `EXIT SUB` leaves it: no
further statement of it runs but those of the `FINALLY` parts on the way, and its strings, lists, maps and shared records are
freed. The statement that made the call SHALL be abandoned. When no such `TRY` part is being run, the error SHALL be handled
where it was raised, as without the extension, except as "FINALLY and an error that nothing takes" says.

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

#### Scenario: A FINALLY part in each procedure
- **WHEN** in "Two calls deep" `Outer` and `Inner` each hold their statements in a block with a `FINALLY` part and no `CATCH`
- **THEN** the `FINALLY` part of `Inner` runs, then that of `Outer`, then the `CATCH` part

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
`RETURN`, `EXIT SUB`, `EXIT FUNCTION`, `EXIT` or `_CONTINUE` of a loop around the block, `EXIT CASE`, and `GOTO` to a label
outside it SHALL leave the `TRY` part or the `CATCH` part of a block. A `FINALLY` part SHALL run on the way. After that the
block SHALL take no error. `RETURN` here is the one of `RETURNVALUE`, which leaves a procedure; its values SHALL be computed
before the `FINALLY` part runs.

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

#### Scenario: The value of a RETURN
- **WHEN** a FUNCTION's `TRY` part runs `RETURN n` with `n` 5, and its `FINALLY` part sets `n` to 6
- **THEN** the FUNCTION gives 5

#### Scenario: _CONTINUE
- **WHEN** a block in a `FOR` of 1 to 3 runs `_CONTINUE` in its `TRY` part, and its `FINALLY` part prints the counter
- **THEN** 1, 2 and 3 are printed

### Requirement: When the FINALLY part runs
The statements after `FINALLY` SHALL run once each time the block is left in one of these ways: its `TRY` part ends, its
`CATCH` part ends, a statement of either part leaves the block ("Leaving a TRY block"), or an error of either part goes on
to a `CATCH` further out, in the same procedure or in a calling one. "FINALLY and an error that nothing takes" says what
happens when there is none.

#### Scenario: Nothing fails
- **WHEN** a block prints `a` in its `TRY` part, `b` in its `CATCH` part and `c` in its `FINALLY` part, and `d` stands after
  `END TRY`
- **THEN** the output is `a`, `c`, `d`

#### Scenario: The CATCH part ran
- **WHEN** the `TRY` part of that block runs `ERROR 100` before it prints
- **THEN** the output is `b`, `c`, `d`

#### Scenario: The error goes to a caller
- **WHEN** a SUB opens file #1 in a `TRY` part, fails, and closes #1 in its `FINALLY` part, with no `CATCH`, and the caller
  calls it twice, each time in a `TRY` with a `CATCH`
- **THEN** the file is closed before each `CATCH` part runs, and the second call opens it again

#### Scenario: An error in the CATCH part
- **WHEN** an inner block's `CATCH` part runs `ERROR 101`, and the block has a `FINALLY` part and stands in the `TRY` part of
  another
- **THEN** the inner `FINALLY` part runs, and then the outer `CATCH` part with `ERR` 101

### Requirement: Where the program goes after the FINALLY part
The `FINALLY` part SHALL run before anything outside the block does. After it the program SHALL go on where it was going:
after `END TRY`, at the jump's target, out of the procedure, or with the error to the `CATCH` further out.

#### Scenario: Several blocks at once
- **WHEN** `RETURN 5` stands in a block with a `FINALLY` part, inside another such block
- **THEN** the inner `FINALLY` part runs, then the outer one, and the FUNCTION gives 5

#### Scenario: A SUB that calls itself
- **WHEN** a SUB with a `FINALLY` part calls itself in the `TRY` part, three deep, and the innermost call leaves by
  `EXIT SUB`
- **THEN** each of the three calls runs its `FINALLY` part once, and the two outer ones go on after their call

### Requirement: FINALLY and an error that nothing takes
In the edition `next`, an error that no `CATCH` takes SHALL run each open `FINALLY` part on its way out, the innermost first, in
the procedure that raised it and in those that called it (user, 2026-12-27). Then the program SHALL report the error, with its
own line, text and call stack, and end. In the edition `qb64pe` the error SHALL be handled where it was raised, as without the
block, and no `FINALLY` part SHALL run for it.

#### Scenario: In next
- **WHEN** a program of `next` with no `CATCH` calls a SUB from a block whose `FINALLY` part prints `outer`, and the SUB runs
  `ERROR 100` on line 9 in a block whose `FINALLY` part prints `inner`
- **THEN** `inner` and `outer` are printed, then the program reports error 100 at line 9 and ends with the exit code 1

#### Scenario: An error in the part
- **WHEN** a program of `next` with no `CATCH` runs `ERROR 100` in a `TRY` part, and the `FINALLY` part runs `ERROR 101`
- **THEN** the program reports error 101 at its line, once, and ends with the exit code 1

#### Scenario: The SUB of a timer
- **WHEN** a program of `next` waits in a block with a `FINALLY` part, and the SUB of `ON TIMER` runs `ERROR 100` in a block with
  a `FINALLY` part of its own, with no `CATCH`
- **THEN** the SUB's `FINALLY` part runs, the interrupted block's does not, and the program reports error 100

#### Scenario: Under ON ERROR
- **WHEN** a block with a `FINALLY` part and no `CATCH` runs `ERROR 100` in a program of the edition `qb64pe` whose `ON ERROR`
  handler does `RESUME NEXT`
- **THEN** the handler runs, the program goes on in the `TRY` part, and the `FINALLY` part runs when the part ends

#### Scenario: In the edition qb64pe with no handler
- **WHEN** that block stands in a program of the edition `qb64pe` with no handler, run with `QB64PE_NOPROMPT=y`
- **THEN** the program reports error 100 and ends, and the `FINALLY` part does not run

### Requirement: When the FINALLY part does not run
The `FINALLY` part SHALL NOT run when `END`, `SYSTEM`, `RUN` or `CHAIN` ends the program inside the block, nor at an error that
`CATCH` never takes ("Which errors CATCH takes"). `END` or `SYSTEM` in a `FINALLY` part SHALL end the program with its own exit
code, and an error that waits SHALL then not be reported. In the edition `qb64pe`, `RESUME label` in a handler of `ON ERROR`
SHALL skip the part when it goes on outside the block.

#### Scenario: END
- **WHEN** a `TRY` part runs `END`
- **THEN** the program ends and the `FINALLY` part does not run

#### Scenario: A failed _ASSERT
- **WHEN** a file with `$ASSERTS` runs `_ASSERT 1 = 2` in a `TRY` part whose block has a `FINALLY` part
- **THEN** the program ends with "_ASSERT failed", and the `FINALLY` part does not run

### Requirement: The error that waits
While a `FINALLY` part runs because an error goes on, the error SHALL wait: the part's statements run as if none were
pending, and `ERR` is what it was before the block. When the part ends, the error SHALL go on with its own number, message
and line, also when a procedure that the part called took another error meanwhile. An error raised in the `FINALLY` part and
not taken inside it SHALL take the place of the one that waits.

#### Scenario: The same error
- **WHEN** a `TRY` part runs `ERROR 100, "No level file"`, and its `FINALLY` part calls a SUB that opens a missing file in a
  `TRY` of its own and takes the error
- **THEN** the outer `CATCH` part has `ERR` 100, `_ERRORMESSAGE$` `No level file` and `_ERRORLINE` the line of the `ERROR`

#### Scenario: Another error
- **WHEN** a `TRY` part runs `ERROR 100`, and its `FINALLY` part runs `ERROR 101`
- **THEN** the outer `CATCH` part runs once, with `ERR` 101

#### Scenario: Closing a file that was not opened
- **WHEN** the `OPEN` of file #1 in the `TRY` part fails, and the `FINALLY` part runs `CLOSE #1`
- **THEN** the outer `CATCH` part runs with the error of the `OPEN`

### Requirement: Leaving the FINALLY part
`RETURN`, `EXIT`, `_CONTINUE` and `GOTO` SHALL be a compile error in a `FINALLY` part where they would leave it, and the error
SHALL say that the part runs to its end. Inside a loop or a `SELECT` that stands in the part, `EXIT` and `_CONTINUE` SHALL work
as anywhere. `END`, `SYSTEM` and `RUN` SHALL be accepted.

#### Scenario: RETURN
- **WHEN** a FUNCTION's `FINALLY` part holds `RETURN 1`
- **THEN** the compile fails there

#### Scenario: EXIT of a loop around the block
- **WHEN** a block stands in a `FOR`, and its `FINALLY` part holds `EXIT FOR`
- **THEN** the compile fails there

#### Scenario: EXIT of a loop inside the part
- **WHEN** a `FINALLY` part holds a `FOR` with an `EXIT FOR` in it
- **THEN** the program compiles

### Requirement: No RESUME in a block with a FINALLY part
`RESUME`, in every form, SHALL be a compile error in any part of a block that has a `FINALLY` part.

#### Scenario: RESUME NEXT
- **WHEN** a handler of `ON ERROR` holds a block with a `FINALLY` part, and `RESUME NEXT` in its `TRY` part
- **THEN** the compile fails at the `RESUME`

### Requirement: Jumps into a part
A jump into any part from outside it, from another part of the same block among them, SHALL be a compile error that names
the `TRY` and its line, in every edition. That holds for every statement that names a label: `GOTO`, `GOSUB`, `ON … GOTO`,
`ON ERROR GOTO`, `RESUME`, `RUN` and the events.

#### Scenario: A jump in
- **WHEN** `GOTO inside` stands above a `TRY` whose part holds the label `inside`
- **THEN** the compile fails at `inside`

#### Scenario: From the TRY part to the FINALLY part
- **WHEN** a `TRY` part holds `GOTO tidy`, and the label `tidy` stands in the block's `FINALLY` part
- **THEN** the compile fails at `tidy`

### Requirement: No GOSUB in a part
`GOSUB` and `ON … GOSUB` in any part of a block SHALL be a compile error that says to write a SUB. The `RETURN` of a
`GOSUB` in any part SHALL be one that says to write it after `END TRY`. `ON TIMER`, `ON KEY` and `ON STRIG` with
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
pending from before the block SHALL be handled where the block starts, and the block SHALL NOT take it. No error of the
`TRY` part or the `CATCH` part SHALL still be pending when the `FINALLY` part starts: one that goes to a `CATCH` further out
waits, as does every error in the edition `next`, and any other is handled there.

#### Scenario: The whole part unchecked
- **WHEN** every statement of a `TRY` part stands below `$CHECKING:OFF`, and its `OPEN` fails
- **THEN** the `CATCH` part runs

#### Scenario: An unchecked way out
- **WHEN** a `TRY` part below `$CHECKING:OFF` runs `ERROR 100` and then `EXIT FOR`
- **THEN** the `CATCH` part runs, and the loop is not left

#### Scenario: An error from before the block
- **WHEN** a statement below `$CHECKING:OFF` fails just above a `TRY`, under an `ON ERROR` handler that resumes next
- **THEN** the handler gets the error, and the `TRY` part runs

#### Scenario: An unchecked part before FINALLY
- **WHEN** a `TRY` part below `$CHECKING:OFF` runs `ERROR 100`, its block has a `FINALLY` part and no `CATCH`, and the caller
  has a `CATCH`
- **THEN** every statement of the `FINALLY` part runs, and then the caller's `CATCH` part with `ERR` 100

### Requirement: Compile errors of the block
Each of these SHALL be a compile error at the line named: a `TRY` with neither `CATCH` nor `FINALLY`, at the `TRY`; a `TRY`
with no `END TRY`, at the `TRY`; a second `CATCH` or a second `FINALLY` in one block, at the second; a `CATCH` after the
`FINALLY`, at the `CATCH`; `CATCH`, `FINALLY` or `END TRY` outside a block, at the word; and a `TRY` in `SUB _GL`, at the
`TRY`.

#### Scenario: No CATCH
- **WHEN** a block is `TRY`, `CLOSE #1`, `END TRY`
- **THEN** the compile fails at `TRY` with an error that says the block needs a `CATCH` or a `FINALLY`

#### Scenario: CATCH after FINALLY
- **WHEN** a block holds `FINALLY` and, below it, `CATCH`
- **THEN** the compile fails at the `CATCH`, and the error says that `FINALLY` stands last

### Requirement: Forms from other languages
A name after `CATCH` SHALL be a compile error that names `ERR` and `_ERRORMESSAGE$`.

#### Scenario: CATCH e
- **WHEN** a line is `CATCH e`
- **THEN** the compile fails there, and the error names `ERR` and `_ERRORMESSAGE$`

#### Scenario: FINALLY
- **WHEN** a line inside a `TRY` block is `FINALLY`
- **THEN** it starts the block's `FINALLY` part, and the program compiles

### Requirement: The words where TRYCATCH is off
Where `TRYCATCH` is off, `try`, `catch`, `finally` and `end try` SHALL be what they are in QB64pe: ordinary names, and a
syntax error. Where only a `TRY` block is missing the extension, the error at `TRY` SHALL name the extension and how to turn
it on.

#### Scenario: Names
- **WHEN** a program with no `$EXTENSIONS` line holds `try = 1: catch = 2: PRINT try + catch`
- **THEN** it compiles and prints ` 3 `

#### Scenario: A variable named finally
- **WHEN** a program with no `$EXTENSIONS` line, or with `$EXTENSIONS:_TRYCATCH`, holds `finally = 4: PRINT finally`
- **THEN** it compiles and prints ` 4 `

#### Scenario: The block with the extension off
- **WHEN** a program with no `$EXTENSIONS` line holds a block closed by `END TRY`
- **THEN** the compile fails, and the error names `$EXTENSIONS:TRYCATCH`
