# FINALLY

`FINALLY` starts the last part of a [`TRY`](try.md) block, which runs whether or not something went wrong. Close files and free
images there. It is a language extension of QB64Rust, turned on by `$EXTENSIONS:TRYCATCH` and by the edition `next`.

## Syntax

```text
TRY
    statements
CATCH
    statements
FINALLY
    statements
END TRY
```

The `CATCH` part may be left out.
<!-- src: crates\syntax\tests\it\parser.rs -->

## Behavior

The `FINALLY` part runs once each time the block is left:

- at the end of the `TRY` part, or of the `CATCH` part; <!-- src: verification\v107_a1_ways_out -->
- when `RETURN`, `EXIT`, `_CONTINUE` or `GOTO` leaves one of them; <!-- src: verification\v107_a1_ways_out -->
- when an error goes on, because the block has no `CATCH` or the `CATCH` part itself failed.
  <!-- src: crates\driver\tests\it\tries.rs -->

After it the program goes on where it was going: after `END TRY`, at the jump's target, out of the procedure, or with the
error to the next `CATCH` further out. A jump that leaves several blocks runs the part of each, the innermost first.
<!-- src: verification\v107_a1_ways_out; verification\v107_b1_leaving_procedures; crates\driver\tests\it\tries.rs -->

`END`, `SYSTEM`, `RUN` and `CHAIN` end the program at once, and the part does not run. It does not run either at the errors
that end the program inside a block, such as a failed [`_ASSERT`](_assert.md) ([`CATCH`](catch.md) names them).
<!-- src: crates\driver\tests\it\tries.rs; crates\ir\src\lower.rs -->

With no `CATCH` for the error in the procedure or in one that called it, the editions differ:

- In `next` the open `FINALLY` parts run, the innermost first. Then the program shows the error and ends.
  <!-- src: crates\driver\tests\it\tries.rs -->
- In `qb64pe` the error is handled where it was raised, by the handler of [`ON ERROR`](on-error.md) or by the question
  "Continue?", and no `FINALLY` part runs for it. When the program goes on in the block, the part runs
  at its end. A handler's `RESUME label` that goes on outside the block skips the part.
<!-- src: crates\driver\tests\it\tries.rs; crates\codegen-cpp\src\stmt.rs -->

While the part runs, an error that goes on waits. The part's statements run as usual, and [`ERR`](err.md) is what it was
before the block. Then the error goes on with its own number, message and line. When the part fails itself, the new error
takes the place of the one that waited.
<!-- src: crates\driver\tests\it\tries.rs -->

`RETURN value` computes its value before the part runs, so the part cannot change it.
<!-- src: crates\driver\tests\it\tries.rs -->

`CLOSE` of a file that is not open does nothing, so the part may close a file whose `OPEN` failed.
<!-- src: language/file-io "OPEN and CLOSE"; crates\driver\tests\it\tries.rs -->

With `$EXTENSIONS:_TRYCATCH` the word is `_FINALLY`, and `finally` stays free as a name.
<!-- src: crates\syntax\tests\it\parser.rs -->

## Errors

These are compile errors:

- `FINALLY` outside a block: "`FINALLY` without `TRY`". A second one in a block: "the `TRY` on line 2 already has a
  `FINALLY`". A `CATCH` below it: "`FINALLY` stands last in a `TRY` block: write the `CATCH` above it".
  <!-- src: crates\syntax\tests\it\parser.rs -->
- Anything after the word: "`FINALLY` stands alone: its statements start on the next line".
  <!-- src: crates\syntax\tests\it\parser.rs -->
- `RETURN`, `EXIT`, `_CONTINUE` or `GOTO` out of the part: "`EXIT FOR` would leave the `FINALLY` part on line 10, which runs
  to its end: write it after `END TRY`". An `EXIT` of a loop that stands in the part is free.
  <!-- src: tests\frontend\try_finally_leave_errors.bas -->
- [`RESUME`](resume.md) in any part of a block that has a `FINALLY` part: "`RESUME` cannot stand in a `TRY` block with a
  `FINALLY` part, which it would skip: write it after `END TRY`".
  <!-- src: tests\frontend\try_finally_places_errors.bas -->

## Differences

From QB64pe: QB64pe has no `FINALLY` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v107_a1_ways_out -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:finally_1 -->
```qb64
$EXTENSIONS:TRYCATCH, RETURNVALUE

TRY
    PRINT FirstLine$("no such file.txt")
CATCH
    PRINT "Not read: "; _ERRORMESSAGE$
END TRY
END

' The file is closed after RETURN and after an error, which goes on to the caller.
FUNCTION FirstLine$ (f AS STRING)
    DIM s AS STRING
    TRY
        OPEN f FOR INPUT AS #1
        LINE INPUT #1, s
        RETURN s
    FINALLY
        CLOSE #1
    END TRY
END FUNCTION
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in crates\driver\tests\it\tries.rs, `a_finally_part_runs_on_every_way_out`.
<!-- end generated -->

## See also

[`TRY`](try.md), [`CATCH`](catch.md), [`ERROR`](error.md), [`ERR`](err.md)
