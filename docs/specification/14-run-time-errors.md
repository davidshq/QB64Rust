# 14. Run-time errors

A run-time error has a number. The rules under Exceptions in each chapter say which statement raises which. This
chapter says what an error does, how a program traps one, and how it runs a SUB when an event happens.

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
  | 11 | Division by zero | `\` and `MOD` by 0 |
  | 20 | RESUME without error | `RESUME` when no handler runs |
  | 53 | File not found | `RUN` of a program that is not there |
  | 91 | Object variable not set | a field used through `NOTHING`, a FUNCTION that gives no record |

- `error.num.2` `ERROR n` raises error `n`, rounded to a whole number. With `n` at 0 or less, or above 255, it raises
  error 5. `ERROR n, message$` also gives the error a message of its own, of which 1,024 bytes are kept, cut after a whole
  character. An error in `message$` is raised in place of error `n`.
  <!-- src: language/error-handling "ERROR, ERR and ERL"; compiler/fixes "Named fixes"; libqb\internal\c\libqb\src\qb64rust-error-message.cpp -->
  <!-- test: verification\v82_s3_error_numbers; tests\corpus\slice\s11_on_error; verification\v105_d1_error_message; tests\libqb\whole\error_handle.h -->
- `error.num.3` `ERR` is the number of the error that a handler or a `CATCH` part is handling, and 0 when none is.
  `_ERRORMESSAGE$` is the message of the last error.
  <!-- src: language/error-handling "ERROR, ERR and ERL"; language/error-handling "An error's message" -->
  <!-- test: tests\corpus\slice\s11_on_error; tests\corpus\slice\s136_errorline; crates\driver\tests\it\tries.rs -->
- `error.num.4` `_ERRORLINE` is the line of the last error, `_INCLERRORLINE` and `_INCLERRORFILE$` are the line and the file
  when it was in an included file, and `ERL` is the last line number that the program passed before it. All keep their
  value after `RESUME`.
  <!-- src: language/error-handling "The line and file of an error"; language/error-handling "ERROR, ERR and ERL" -->
  <!-- test: tests\corpus\slice\s136_errorline; tests\corpus\slice\s137_errorline_include; tests\frontend\line_numbers -->

## 14.2 What an error does to its statement

### Examples

```qb64
ON ERROR GOTO trap
x = 7
x = ASC("")         ' error 5; x is still 7
PRINT "a"; ASC("")  ' prints a, and no line end
END
trap: RESUME NEXT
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

<!-- grammar: TryBlock -->
```ebnf
TryBlock       = "TRY" Separator Body "CATCH" Separator Body "END" "TRY" .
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
END TRY
CLOSE #1
```

### Semantics

- `error.try.1` The statements after `TRY` run. When none raises an error that the block takes, the `CATCH` part does not
  run. When one does, the rest of the `TRY` part does not run, and the `CATCH` part does. The program then goes on after
  `END TRY`.
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs; tests\frontend\try_catch_cpp -->
- `error.try.2` A block takes the errors numbered 50 to 90 and 92 to 255. Every other error behaves as if the block were not
  there.
  <!-- src: crates\codegen-cpp\src\try_rt.h -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.3` An error goes to the innermost `TRY` part being run, in the procedure that raised it or in one that called
  it. Each procedure between them is left at once, as `EXIT SUB` leaves it, and the statement that made the call is
  abandoned. When no `TRY` part is being run, the error goes to the handler (14.4).
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs; verification\v105_c1_leaving_procedures -->
- `error.try.4` In a `CATCH` part `ERR` is the number of the error it took, also after a call of a procedure that took one of
  its own. After a handler (14.4) took another error in the part and resumed, it is 0. When the part ends or is left, `ERR`
  is what it was before the block.
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.5` A block takes no error of its own `CATCH` part. It goes to the next `TRY` part around the block, or to the
  handler.
  <!-- src: crates\codegen-cpp\src\tries.rs -->
  <!-- test: crates\driver\tests\it\tries.rs -->
- `error.try.6` `RETURN`, `EXIT` and `GOTO` may leave either part, and the block then takes no error. A jump into a part from
  outside it, also from the other part, is an error when compiling. So are `ON ERROR GOTO` and `RESUME` with a label in a
  part. The `RETURN` here is the one that leaves a procedure.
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

## 14.4 Handlers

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

### Examples

```qb64
ON ERROR GOTO trap
PRINT 1 \ 0
PRINT "done"
END

trap:
PRINT "error"; ERR; "in line"; _ERRORLINE
RESUME NEXT
```

### Semantics

- `error.trap.1` `ON ERROR GOTO label` makes the statements at the label the program's *handler*. The label, or line
  number, belongs to the main module. There is one handler for the whole program: one set in a procedure stays after
  the procedure ends, and an error in any procedure goes to it.
  <!-- src: language/error-handling "Error handler"; language/error-handling "Errors raised inside procedures"; language/error-handling "Line numbers in error handling" -->
  <!-- test: tests\corpus\slice\s11_on_error; verification\v17_d_on_error_sub_stays; tests\frontend\error_handling_errors -->
- `error.trap.2` `ON ERROR GOTO 0` takes the handler away.
  <!-- src: language/error-handling "Error handler" -->
  <!-- test: tests\corpus\slice\s11_on_error -->
- `error.trap.3` `ON ERROR GOTO _NEWHANDLER label` keeps the handler that was set and sets another. `ON ERROR GOTO
  _LASTHANDLER` sets the one that was kept last again. With none kept, there is no handler. `ON ERROR GOTO 0` forgets
  them all.
  <!-- src: language/error-handling "The handler chain" -->
  <!-- test: verification\v50_a_chain; tests\frontend\handler_chain_typed; tests\frontend\handler_chain_errors -->
- `error.trap.4` A handler runs until a `RESUME`. Leaving it with `GOTO` does not end it.
  <!-- src: language/error-handling "Error handler"; language/error-handling "Resume" -->
  <!-- test: tests\corpus\slice\s11_on_error -->
- `error.trap.5` An error that no handler takes ends the program with its message and the exit code 1. So does an error
  that is raised while a handler runs. The program may first ask its user whether to go on.
  <!-- src: language/error-handling "Error handler"; language/error-handling "The exit code of a program ended by an error" -->
  <!-- test: verification\v17_b_untrapped; tests\corpus\slice\s19_header_errors -->
- `error.trap.6` Some errors end the program even with a handler, with messages of their own. "Out of stack space" and "Out
  of memory" for an array are two of them. The reference's appendix lists their numbers.
  <!-- src: language/error-handling "Error handler" -->
  <!-- test: none -->

## 14.5 RESUME

### Semantics

- `error.resume.1` `RESUME` ends the handler and runs the statement that raised the error again, from its start.
  `RESUME 0` is the same.
  <!-- src: language/error-handling "Resume" -->
  <!-- test: verification\v17_b_resume; tests\corpus\slice\s11_on_error -->
- `error.resume.2` `RESUME NEXT` ends the handler and goes on with the statement after the one that raised the error, also
  when that is in a procedure.
  <!-- src: language/error-handling "Resume"; language/error-handling "Errors raised inside procedures" -->
  <!-- test: verification\v17_b_resume_next; tests\corpus\slice\s11_on_error -->
- `error.resume.3` `RESUME label` ends the handler and goes on at the label, which belongs to the main module. The calls
  of procedures that were running are left.
  <!-- src: language/error-handling "Resume" -->
  <!-- test: tests\frontend\error_handling_typed; tests\corpus\slice\s11_on_error -->
- `error.resume.4` `RESUME` in a procedure is an error when compiling.
  <!-- src: language/error-handling "Fix resume-in-procedure" -->
  <!-- test: tests\frontend\decided_fixes_errors -->
- `error.resume.5` After an error in the condition of an `IF`, an `ELSEIF`, a `WHILE` or a `DO`, `RESUME NEXT` goes on
  after the whole block.
  <!-- src: language/error-handling "Fix resume-after-block" -->
  <!-- test: tests\frontend\decided_fixes_cpp; crates\driver\tests\it\editions.rs -->
- `error.resume.6` (open: Q37) After an error in the header of a `FOR`, `RESUME NEXT` goes on in the body, and the counter keeps its
  value. After one in a `SELECT CASE`, it goes on with the tests, where the value that raised the error counts as 0 or
  the empty string.
  <!-- open: Q37 -->
  <!-- src: language/error-handling "Errors in block headers"; language/control-flow "Errors in SELECT CASE" -->
  <!-- test: tests\corpus\slice\s19_header_errors; tests\frontend\lower_header_errors; tests\corpus\slice\s28_select_case -->

### Exceptions

- `error.resume.7` `RESUME` when no handler runs raises error 20.
  <!-- src: language/error-handling "Resume" -->
  <!-- test: tests\corpus\slice\s11_on_error -->

## 14.6 Events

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
  <!-- test: tests\frontend\returnvalue_gosub_errors; tests\frontend\events_errors -->
- `error.event.3` The SUB runs only while its event is on: after `TIMER ON`, `KEY(k) ON` or `STRIG(b) ON`. `OFF` turns the
  event off and forgets one that happened. `STOP` keeps one that happens until the next `ON`.
  <!-- src: language/events "Event switches" -->
  <!-- test: tests\corpus\slice\s134_events_timer; tests\frontend\events_typed -->
- `error.event.4` The SUB runs between two statements, never inside one. It does not run while an error handler runs, nor
  while it is itself still running.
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
goes on after a block whose condition raised an error, refuses `RESUME` in a procedure, and has no events that run a
label.
