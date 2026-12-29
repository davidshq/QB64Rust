# 14. Run-time errors

A run-time error has a number. The rules under Exceptions in each chapter say which statement raises which. This
chapter says what an error does, how a program takes one, and how it runs a SUB when an event happens.

## 14.1 The errors of the core language

### Semantics

- `error.num.1` The statements and expressions of this specification raise these errors. The built-in statements and
  functions raise others too, which the reference's appendix [Run-time errors](../reference/appendix-errors.md) lists.
  <!-- src: libqb\internal\c\libqb\src\error_handle.cpp -->
  <!-- test: verification\v82_s3_error_numbers -->

  | Number | Message | Raised by |
  |---|---|---|
  | 2 | Syntax error | `READ` of text into a number |
  | 4 | Out of DATA | `READ` with no item left |
  | 5 | Illegal function call | a bad power, a negative `ON n GOTO`, reversed bounds, a number or a text that is no enum member |
  | 6 | Overflow | `READ` of a number out of range, the smallest integer `\` -1 |
  | 7 | Out of memory | a list or a map that grows too large |
  | 9 | Subscript out of range | an index outside its bounds, an array without elements, a missing item or key |
  | 10 | Duplicate definition | a second `DIM` of an array, a `REDIM` of a static one |
  | 11 | Division by zero | `/`, `\` and `MOD` by 0 |
  | 53 | File not found | `RUN` of a program that is not there |
  | 91 | Object variable not set | a field used through `NOTHING`, a FUNCTION that gives no record |

- `error.num.2` `ERROR n` raises error `n`, a whole number. With `n` at 0 or less, or above 255, it raises
  error 5. `ERROR n, message$` also gives the error a message of its own, of which 1,024 bytes are kept, cut after a whole
  character. An error in `message$` is raised in place of error `n`.
  <!-- src: language/error-handling "ERROR, ERR and ERL"; compiler/fixes "Named fixes"; libqb\internal\c\libqb\src\qb64rust-error-message.cpp -->
  <!-- test: verification\v82_s3_error_numbers; tests\corpus\slice\s11_on_error; verification\v105_d1_error_message; tests\libqb\whole\error_handle.h -->
- `error.num.3` `ERR` is the number of the error that a `CATCH` part is handling, and 0 when none is.
  `_ERRORMESSAGE$` is the message of the last error.
  <!-- src: language/error-handling "ERROR, ERR and ERL"; language/error-handling "An error's message" -->
  <!-- test: tests\corpus\slice\s11_on_error; tests\corpus\slice\s136_errorline; crates\driver\tests\it\tries.rs -->
- `error.num.4` `_ERRORLINE` is the line of the last error, `_INCLERRORLINE` and `_INCLERRORFILE$` are the line and the file
  when it was in an included file, and `ERL` is the last line number that the program passed before it. All keep their
  value after `END TRY`.
  <!-- src: language/error-handling "The line and file of an error"; language/error-handling "ERROR, ERR and ERL" -->
  <!-- test: tests\corpus\slice\s136_errorline; tests\corpus\slice\s137_errorline_include; tests\frontend\line_numbers -->

## 14.2 What an error does to its statement

### Examples

```qb64
DIM x AS LONG
x = 7
TRY
    x = LOF(5)          ' error 52: no file is open as #5
CATCH
    PRINT x             ' x is still 7
END TRY
TRY
    PRINT "a"; LOF(5)   ' prints a, and no line end
CATCH
END TRY
```

### Semantics

- `error.stmt.1` An error abandons its statement: no part of the statement after the one that raised it stores, prints,
  opens or calls anything. Only `RND` may still take its next number. The error is handled when the statement ends.
  <!-- src: compiler/pipeline "ABI-neutral IR"; crates\codegen-cpp\src\order.rs -->
  <!-- test: verification\v105_b1_acting_statements; verification\v69_l_two_errors -->
- `error.stmt.2` An assignment whose value or place raises an error stores nothing. After `x = ASC("")`, `x` keeps its
  value. All targets of an assignment with several keep theirs. What a called procedure changed through a `BYREF`
  parameter or a shared variable before the error stays changed. A `READ` behaves as `assign.data.7` says.
  <!-- src: compiler/pipeline "ABI-neutral IR"; crates\codegen-cpp\src\stmt.rs -->
  <!-- test: verification\v105_a1_failing_stores; crates\driver\tests\it\tries.rs -->
- `error.stmt.3` A store into an element or an item that does not exist is not made. A procedure is
  not run when an argument raised an error. `PRINT` writes the items before the one that raised the error, and nothing
  after it. An error inside a FUNCTION that the statement calls belongs to the FUNCTION's own statement.
  <!-- src: compiler/pipeline "ABI-neutral IR" -->
  <!-- test: tests\corpus\slice\s12_error_in_print; verification\v69_d_sub_byref_errors; tests\corpus\slice\s20_arrays -->
- `error.stmt.4` When two parts of one statement raise an error, the first counts.
  <!-- src: compiler/pipeline "ABI-neutral IR" -->
  <!-- test: verification\v69_l_two_errors -->

## 14.3 The TRY block

### Syntax

<!-- grammar: TryBlock TryParts -->
```ebnf
TryBlock       = "TRY" Separator Body TryParts "END" "TRY" .
TryParts       = "CATCH" Separator Body [ "FINALLY" Separator Body ]
               | "FINALLY" Separator Body .
```
<!-- end grammar -->

### Examples

```qb64
DIM title AS STRING
TRY
    OPEN "level.txt" FOR INPUT AS #1
    LINE INPUT #1, title
CATCH
    PRINT "error"; ERR; _ERRORMESSAGE$
FINALLY
    CLOSE #1
END TRY
```

### Semantics

- `error.try.1` The statements after `TRY` run. When none raises an error that the block takes, the `CATCH` part does not
  run. When one does, the rest of the `TRY` part does not run, and the `CATCH` part does. The program then goes on after
  `END TRY`. A block without a `CATCH` takes no error.
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs; tests\frontend\try_catch_cpp -->
- `error.try.2` A block takes every error but those of `error.trap.6`: a missing file as well as a bad subscript.
  <!-- src: crates\codegen-cpp\src\try_rt.h -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.3` An error goes to the innermost `TRY` part being run whose block has a `CATCH`, in the procedure that raised it
  or in one that called it. Each procedure between them is left at once, as `EXIT SUB` leaves it, and the statement that made
  the call is abandoned. When there is no such part, the error ends the program (14.4).
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs; verification\v105_c1_leaving_procedures -->
- `error.try.4` In a `CATCH` part `ERR` is the number of the error it took, also after a call of a procedure that took one of
  its own. When the part ends or is left, `ERR` is what it was before the block.
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.5` A block takes no error of its own `CATCH` part. It goes to the next `TRY` part around the block, or ends the
  program.
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.6` `RETURN`, `EXIT` and `GOTO` may leave the `TRY` and the `CATCH` part, and the block then takes no error. A jump
  into a part from outside it, also from another part, is an error when compiling. The `RETURN` here is the one that
  leaves a procedure.
  <!-- src: crates\sema\src\check\flow.rs -->
  <!-- test: crates\driver\tests\it\tries.rs; tests\frontend\try_catch_jumps_errors -->
- `error.try.7` When the header of a block inside a `TRY` part raises an error that a block takes, no statement of the
  header's block runs.
  <!-- src: crates\ir\src\lower.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.8` An error in the SUB of an event is not taken by the `TRY` part that the event interrupted.
  <!-- src: crates\codegen-cpp\src\events.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.9` Below `$CHECKING:OFF` an error is taken at the next statement with checking on, or where the `TRY` part
  ends or is left. An error still pending from before the block is handled where the block starts, and the block does not
  take it.
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.10` `SUB _GL` holds no `TRY` block.
  <!-- src: crates\sema\src\check\blocks.rs -->
  <!-- test: tests\frontend\try_catch_places_errors -->
- `error.try.11` The `FINALLY` part runs once each time the `TRY` or the `CATCH` part ends or is left, by a statement or by an
  error. It runs before anything outside the block. Then the program goes on where it was going. The results of a `RETURN`
  are computed before the part runs.
  <!-- src: crates\ir\src\lower.rs; crates\codegen-cpp\src\finally_rt.h -->
  <!-- test: verification\v107_a1_ways_out; verification\v107_b1_leaving_procedures; crates\driver\tests\it\tries.rs -->
- `error.try.12` An error that goes on waits while the part runs, and `ERR` is what it was before the block. The error then goes
  on with its own number, message and line. An error that the part raises and does not take itself takes its place.
  <!-- src: crates\codegen-cpp\src\finally_rt.h -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.13` The part does not run when `END`, `SYSTEM`, `RUN` or `CHAIN` ends the program inside the block, nor at an error
  of `error.trap.6`.
  <!-- src: crates\ir\src\lower.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.14` `RETURN`, `EXIT`, `_CONTINUE` and `GOTO` that would leave a `FINALLY` part are errors when compiling.
  <!-- src: crates\sema\src\check\blocks.rs; crates\sema\src\check\flow.rs -->
  <!-- test: tests\frontend\try_finally_leave_errors -->

## 14.4 Errors that no block takes

### Syntax

<!-- grammar: ErrorStatement -->
```ebnf
ErrorStatement = TryBlock
               | "ON" "ERROR" "GOTO" [ "_NEWHANDLER" | "_LASTHANDLER" ] JumpTarget
               | "ON" EventWord [ Arguments ] EventAction
               | "ON" "KEY" Arguments EventAction
               | "RESUME" [ JumpTarget ]
               | "ERROR" Expression [ "," Expression ] .
```
<!-- end grammar -->

### Semantics

- `error.trap.7` `ON ERROR` and `RESUME` are errors when compiling, in every form. A `TRY` block takes their place.
  <!-- src: compiler/editions "Forms the next edition leaves out" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `error.trap.5` An error that no `TRY` block takes ends the program. The open `FINALLY` parts run first, the innermost first.
  Then the program shows the error's message, number and line, and exits with the code 1. It does not ask whether to go on.
  <!-- src: language/error-handling "Error handler"; language/error-handling "The exit code of a program ended by an error" -->
  <!-- test: verification\v17_b_untrapped; crates\driver\tests\it\tries.rs -->
- `error.trap.6` Some errors end the program from inside a `TRY` part too, with messages of their own. "Out of stack
  space" and "Out of memory" for an array are two of them. The reference's appendix lists their numbers.
  <!-- src: language/error-handling "Error handler" -->
  <!-- test: crates\driver\tests\it\tries.rs -->

## 14.5 Events

### Syntax

<!-- grammar: EventWord EventAction event_name -->
```ebnf
EventWord      = "TIMER" | "STRIG" | "PEN" | "COM" | "UEVENT" .
EventAction    = "GOSUB" JumpTarget | ( event_name | number ) [ Expression ] .
event_name     = <a name other than GOSUB> .
```
<!-- end grammar -->

### Examples

```qb64
ON TIMER(1) Tick
TIMER ON

SUB Tick
    PRINT "a second"
END SUB
```

### Semantics

- `error.event.1` `ON TIMER(seconds)`, `ON TIMER(n, seconds)`, `ON KEY(k)` and `ON STRIG(b)` name the SUB that runs when
  the event happens. The SUB has no parameter, or one of an integer type. The argument for it follows its name in
  parentheses, as in `ON TIMER(1) Tick(3)`.
  <!-- src: language/events "Timer handlers"; language/events "Key handlers"; language/events "Joystick-button handlers"; language/events "Rejected handler forms"; compiler/editions "Forms the next edition leaves out" -->
  <!-- test: verification\v96_d1_event_subs; tests\corpus\slice\s134_events_timer; tests\frontend\events_errors; crates\driver\tests\it\editions.rs -->
- `error.event.2` A label in place of the SUB, after `GOSUB`, is an error. So are the events `PEN`, `COM` and `UEVENT`.
  <!-- src: language/events "Event handlers where RETURNVALUE is on"; language/events "Events the old compiler does not have" -->
  <!-- test: tests\frontend\returnvalue_gosub_errors; tests\frontend\events_errors; tests\frontend\next_left_out_errors -->
- `error.event.3` The SUB runs only while its event is on: after `TIMER ON`, `KEY(k) ON` or `STRIG(b) ON`. `OFF` turns the
  event off and forgets one that happened. `STOP` keeps one that happens until the next `ON`.
  <!-- src: language/events "Event switches" -->
  <!-- test: tests\corpus\slice\s134_events_timer; tests\frontend\events_typed -->
- `error.event.4` The SUB runs between two statements, never inside one. It does not run while it is itself still
  running.
  <!-- src: language/events "When an event is serviced" -->
  <!-- test: tests\corpus\slice\s134_events_timer -->

### Exceptions

- `error.event.5` A timer number that `_FREETIMER` has not given, and a key number out of range, raise error 5.
  <!-- src: language/events "Timer handlers"; language/events "Key handlers" -->
  <!-- test: tests\corpus\slice\s134_events_timer -->

### Not fixed

- `error.event.6` Between which two statements an event is noticed is implementation-defined, and so is how exact a timer
  is.
  <!-- src: language/events "When an event is serviced" -->
  <!-- test: none -->

### Remarks

Against the edition `qb64pe`, `next` has the `TRY` block and `ERROR` with a message, stores nothing when a statement fails,
has no `ON ERROR` and no `RESUME`, and has no events that run a
label.
