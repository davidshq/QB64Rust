# ERROR

`ERROR n` raises run-time error `n`, as if a statement had failed. A program uses it to test a handler, or to raise
errors of its own above the ones BASIC uses.

## Syntax

```text
ERROR number
ERROR number, message
```

## Behavior

`ERROR n` raises error `n`: a handler runs with `ERR` equal to `n`. A number that is not whole is rounded half to
even.
<!-- src: language/error-handling "ERROR, ERR and ERL"; tests\reference\examples\error_1 -->

A number of 0 or less raises error 5 instead. A critical error number, such as 256, ends the program even with a
handler.
<!-- src: language/error-handling "ERROR, ERR and ERL" -->

In a file with the language extension `TRYCATCH` on, `ERROR n, message$` gives the error a text of its own:
`ERROR 100, "The save file is from a newer version"`. [`_ERRORMESSAGE$`](_errormessage-str.md) gives that text, in the
`CATCH` part of a [`TRY`](try.md) block and in a handler of `ON ERROR`. When nothing takes the error, the program's report
shows the text in place of the error's own, in the edition `next` with the number after it: `No level file (error 100)`.
<!-- src: crates\driver\tests\it\tries.rs; verification\v105_d1_error_message -->

A text of more than 1,024 bytes is cut to that length, in a UTF-8 program after a whole character. When the text itself
fails to compute, that error is raised and not error `n`.
<!-- src: crates\driver\tests\it\tries.rs; tests\libqb\whole\error_handle.h -->

Take 100 to 255 for errors of your own, since BASIC uses none of these.
<!-- src: crates\driver\tests\it\tries.rs; libqb\internal\c\libqb\src\error_handle.cpp -->

## Differences

From QB64pe: `ERROR n, message$` is an error there, and also here where `TRYCATCH` is off.
<!-- src: tests\frontend\try_catch_off_errors.bas; D-085 -->

From QB64pe: `ERROR 11` is a critical error there, which no handler catches. QB64Rust raises a trappable error 11
(`DIVERGENCES-QB64PE.md` D-052).
<!-- src: D-052 -->

From QuickBASIC 4.5: `ERROR` with a number above 255 raises error 5 there, which a handler traps. In QB64Rust, as in
QB64pe, 256 ends the program with "Out of stack space" (`DIVERGENCES-QB45.md` Q-050).
<!-- src: Q-050; verification\qb45\q45_illegal_calls -->

With the fix `quickbasic-argument-errors` on ([Fixes](../chapters/fixes.md)), a number above 255 raises error 5 in
its place.
<!-- src: language/builtin-functions "Fix quickbasic-argument-errors" -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:error_1 -->
```qb64
ON ERROR GOTO handler
ERROR 5
ERROR 200
PRINT "Done."
END

handler:
PRINT "Error"; ERR; "raised by ERROR"
RESUME NEXT
```

Output:

```text
Error 5 raised by ERROR
Error 200 raised by ERROR
Done.

Press any key to continue
```
<!-- end generated -->

## See also

[`ON ERROR`](on-error.md), [`TRY`](try.md), [`ERR`](err.md), [`_ERRORMESSAGE$`](_errormessage-str.md).
