# Handling errors

A run-time error stops the program unless something takes it: a `TRY` block, or a handler set by `ON ERROR GOTO`. The
edition `next` has the `TRY` block only, and the edition `qb64pe` has both, the block as a language extension. Both
find the error in `ERR`.

The pages of this area: [TRY](../entries/try.md), [CATCH](../entries/catch.md),
[FINALLY](../entries/finally.md),
[ON ERROR](../entries/on-error.md), [RESUME](../entries/resume.md),
[ERROR](../entries/error.md), [ERR](../entries/err.md), [ERL](../entries/erl.md),
[_ERRORLINE](../entries/_errorline.md), [_INCLERRORLINE](../entries/_inclerrorline.md),
[_ERRORMESSAGE$](../entries/_errormessage-str.md), [$ERRORLOCATION](../entries/meta-errorlocation.md),
[TRON](../entries/tron.md).

## A TRY block

`TRY … CATCH … END TRY` (language extension `TRYCATCH`, on in the edition `next`) runs statements that may fail. When one
fails, the rest of the `TRY` part does not run, and the `CATCH` part does, with `ERR` and `_ERRORMESSAGE$` set. The
program then goes on after `END TRY`:
<!-- src: crates\driver\tests\it\tries.rs -->

```text
TRY
    OPEN f$ FOR INPUT AS #1
    LINE INPUT #1, title$
CATCH
    PRINT "Not read: "; _ERRORMESSAGE$
FINALLY
    CLOSE #1
END TRY
```

The lines after `FINALLY` run last, whether or not something went wrong, also when `RETURN` or `EXIT` leaves the block. A
block with a `FINALLY` part needs no `CATCH`: a SUB then cleans up, and its caller takes the error
([FINALLY](../entries/finally.md)).
<!-- src: crates\driver\tests\it\tries.rs -->

The block also takes an error raised in a SUB or FUNCTION that the `TRY` part calls. Each procedure on the way is left as
`EXIT SUB` leaves it.
<!-- src: crates\driver\tests\it\tries.rs; verification\v105_c1_leaving_procedures -->

It takes mistakes in the program too, such as a bad subscript or a division by zero. So a server can log the error of one
request and go on with the next. Print or log `_ERRORMESSAGE$` in every `CATCH` part, or a mistake stays hidden. A few
errors still end the program ([CATCH](../entries/catch.md)).
<!-- src: crates\driver\tests\it\tries.rs -->

## A handler

`ON ERROR GOTO label` makes the lines from the label the handler. When a statement raises an error, the rest of it is
skipped and the handler runs with `ERR` set. In the edition `next`, `ON ERROR` and `RESUME` are compile errors.
<!-- src: language/error-handling "Error handler"; tests\reference\examples\on-error_1 -->

`RESUME` runs the failing statement again, `RESUME NEXT` goes on after it, and `RESUME label` at a label. Each ends
the handler and sets `ERR` back to 0.
<!-- src: language/error-handling "Resume"; tests\reference\examples\resume_1 -->

`ON ERROR GOTO _NEWHANDLER label` keeps the active handler, and `_LASTHANDLER` returns to it.
<!-- src: language/error-handling "The handler chain" -->

## What a failing statement leaves behind

An error is handled when its statement ends. With the extension `TRYCATCH` off, as in the edition `qb64pe`, the part that
failed counts as 0 or the empty string, and an assignment stores the value computed with it: `x` is 0 after
`x = ASC("")`.
<!-- src: verification\v105_a2_failing_stores_off; verification\v17_a_pending -->

In a file with `TRYCATCH` on, the statement stores nothing, and nothing after the failing part is carried out: `x` keeps its
value, a file is not opened and an item is not added. This holds under a handler as well as in a `TRY` block.
<!-- src: verification\v105_a1_failing_stores; verification\v105_b1_acting_statements -->

## Where an error came from

`ERR` gives the error's number, `_ERRORLINE` the main file's line, and `_INCLERRORLINE` and `_INCLERRORFILE$` the line
and file inside an included file.
<!-- src: language/error-handling "ERROR, ERR and ERL"; language/error-handling "The line and file of an error" -->

`ERROR n` raises error `n` on purpose, and `ERROR n, message$` gives it a text of its own where `TRYCATCH` is on
([ERROR](../entries/error.md)). An error that libqb treats as critical ends the program even with a handler.
<!-- src: language/error-handling "ERROR, ERR and ERL" -->

## A program ended by an error

In the edition `next`, an error that no `TRY` block takes ends the program: it runs the open `FINALLY` parts, shows the
error, and exits. The message gives the error's number after its text, as `Subscript out of range (error 9)`, and a message
box has an "OK" only. In the edition `qb64pe` the program asks "Continue?", as QB64pe's does, and a "yes" goes on after
the failing statement. `QB64PE_NOPROMPT=continue` answers "yes" there, and ends a program of `next`.
<!-- src: crates\driver\tests\it\tries.rs; libqb\internal\c\libqb\src\error_handle.cpp -->

A program that an error ends exits with code 1; QB64pe's exits with 0.
<!-- src: language/error-handling "The exit code of a program ended by an error"; D-012 -->

The message of an error that no handler takes names its line and the error. A program built with `--call-trace`,
or a debug build, adds a `Call stack:` block after them: the procedures that were running, the innermost first, each
with the line of its call, and each `GOSUB` that has not returned. They are the ones of the moment the error was
raised, also when `FINALLY` parts ran after it. `call_trace = true` in `[build]` of `qb64rust.toml` turns it on for a
project.
<!-- src: compiler/call-trace "The call stack of a runtime error"; compiler/cli "When a build has the call trace"; D-076 -->
