# TRY

`TRY … CATCH … END TRY` runs statements that may fail, such as opening a file, and gives the program a place to go on
when one does. It is a language extension of QB64Rust: a file uses it after the line `$EXTENSIONS:TRYCATCH`, and the
edition `next` has it on.

## Syntax

```text
TRY
    statements
CATCH
    statements
END TRY
```

## Behavior

The statements after `TRY` run. When none of them fails, the ones after `CATCH` do not run. When one fails, the rest of
the `TRY` part does not run, and the `CATCH` part does. Either way the program goes on after `END TRY`.
<!-- src: crates\driver\tests\it\tries.rs -->

The block takes the errors numbered 50 to 90 and 92 to 255: files, devices, and the numbers a program raises itself. An
error such as a bad subscript, a division by zero or "Illegal function call" is a fault in the program, and the block
does not take it. It goes to the handler of [`ON ERROR`](on-error.md), or ends the program
([`CATCH`](catch.md) lists the errors).
<!-- src: crates\driver\tests\it\tries.rs -->

An error rises through calls. When the failing statement is in a SUB or FUNCTION that the `TRY` part called, directly or
through others, each of these procedures is left at once, as `EXIT SUB` leaves it, and the `CATCH` part runs. The nearest
`TRY` part takes the error, before any handler of `ON ERROR`. Without one, the error is handled where it was raised.
<!-- src: crates\driver\tests\it\tries.rs; verification\v105_c1_leaving_procedures -->

A statement that fails stores nothing, inside a block and outside one: after `title = FirstLine$(f$)` fails, `title` has
its old value. The targets of `ok, text = Load(f$)` all keep theirs. What a procedure had already changed through a
`BYREF` parameter or a shared variable stays changed. The rest of the statement is not carried out either: no `PRINT` item
after the failing one is printed, and `MKDIR Folder$(n)` makes no folder when `Folder$` fails.
<!-- src: verification\v105_a1_failing_stores; verification\v105_b1_acting_statements -->

When the condition of an `IF`, a `CASE`, the limit of a `FOR` or any other header of a block fails, no statement of that
block runs.
<!-- src: crates\driver\tests\it\tries.rs -->

`RETURN`, `EXIT SUB`, `EXIT FUNCTION`, `EXIT` of a loop around the block, and `GOTO` may leave it from either part. A jump
may not enter it. The `RETURN` meant here leaves a SUB or FUNCTION (language extension `RETURNVALUE`), not a `GOSUB`.
<!-- src: crates\driver\tests\it\tries.rs; tests\frontend\try_catch_jumps_errors.bas -->

A block may stand in another, in a loop, in a SUB or FUNCTION and in a module. Either part may be empty. A
`TRY` part does not take the errors of a SUB that `ON TIMER`, `ON KEY` or `ON STRIG` runs meanwhile; such a SUB may hold a
block of its own.
<!-- src: crates\driver\tests\it\tries.rs -->

Below `$CHECKING:OFF` an error is taken at the next statement with checking on, or where the `TRY` part ends or is left.
An error from before the block is handled where the block starts, and the block does not take it.
<!-- src: crates\driver\tests\it\tries.rs -->

With `$EXTENSIONS:_TRYCATCH` the words are `_TRY`, `_CATCH` and `END _TRY`, and `try` and `catch` stay free as names.
<!-- src: crates\driver\tests\it\tries.rs -->

There is no `FINALLY`: a statement that must run either way, such as `CLOSE`, stands after `END TRY`.
<!-- src: crates\syntax\tests\it\parser.rs -->

## Errors

These are compile errors:

- `TRY` in a file with the extension off: "`TRY` is a language extension of QB64Rust, which this file does not turn on:
  add the line `$EXTENSIONS:TRYCATCH` before its first statement".
  <!-- src: tests\frontend\try_catch_off_errors.bas -->
- A block with no `CATCH`: "this `TRY` block needs a `CATCH` before its `END TRY`". One with no end: "`TRY` without `END
  TRY`".
  <!-- src: crates\syntax\tests\it\parser.rs -->
- `FINALLY` in a block: "a `TRY` block has no `FINALLY`: write the statements after `END TRY`, where both parts go on".
  <!-- src: crates\syntax\tests\it\parser.rs -->
- A jump into a part, also from the other part, and also by `ON ERROR GOTO` or `RESUME`: "the label `inside` stands in the
  `TRY` block on line 9, which no jump may enter: start before its `TRY`".
  <!-- src: tests\frontend\try_catch_jumps_errors.bas -->
- `GOSUB` or `ON … GOSUB` in a part: "`GOSUB` cannot stand in a `TRY` block, which would not take the errors of its lines:
  write a SUB and call it". The `RETURN` of a `GOSUB`: "`RETURN` from a `GOSUB` cannot stand in a `TRY` block: write it
  after `END TRY`". `ON TIMER(…) GOSUB label` may stand there, since it only sets a handler.
  <!-- src: tests\frontend\try_catch_places_errors.bas -->
- A block in `SUB _GL`: "`SUB _GL` cannot hold a `TRY` block: it runs beside the main program, and an error of one could
  reach the other's `CATCH`".
  <!-- src: tests\frontend\try_catch_places_errors.bas -->

## Differences

From QB64pe: QB64pe has no `TRY`, and rejects the line `$EXTENSIONS:TRYCATCH` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v105_a1_failing_stores -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:try_1 -->
```qb64
$EXTENSIONS:TRYCATCH, RETURNVALUE

DIM title AS STRING
title = "no title"
TRY
    title = FirstLine$("no such file.txt")
    PRINT "Read."
CATCH
    PRINT "Not read: "; _ERRORMESSAGE$
END TRY
CLOSE
PRINT title
END

FUNCTION FirstLine$ (f AS STRING)
    DIM s AS STRING
    OPEN f FOR INPUT AS #1
    LINE INPUT #1, s
    RETURN s
END FUNCTION
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in crates\driver\tests\it\tries.rs, `a_failing_statement_stores_nothing`.
<!-- end generated -->

## See also

[`CATCH`](catch.md), [`ERROR`](error.md), [`ERR`](err.md), [`_ERRORMESSAGE$`](_errormessage-str.md),
[`ON ERROR`](on-error.md), [`$EXTENSIONS`](meta-extensions.md)
