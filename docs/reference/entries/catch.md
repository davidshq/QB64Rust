# CATCH

`CATCH` starts the second part of a [`TRY`](try.md) block, which runs when a statement of the first part fails. It is a
language extension of QB64Rust, turned on by `$EXTENSIONS:TRYCATCH` and by the edition `next`.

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

The `FINALLY` part may be left out.
<!-- src: crates\syntax\tests\it\parser.rs -->

## Behavior

`CATCH` stands alone. In its part [`ERR`](err.md) is the number of the error, [`_ERRORMESSAGE$`](_errormessage-str.md) its
text and [`_ERRORLINE`](_errorline.md) the line that raised it, which may be in a procedure. After `END TRY` the error is
over, and `ERR` is what it was before the block.
<!-- src: crates\driver\tests\it\tries.rs -->

A `CATCH` part takes every error that `ON ERROR` traps:

| What | Numbers, for example |
|---|---|
| Files and devices | 53 "File not found", 55 "File already open", 62 "Input past end of file", 70 "Permission denied", 75 "Path/File access error", 76 "Path not found" |
| Bad data and mistakes in the program | 5 "Illegal function call", 6 "Overflow", 9 "Subscript out of range", 11 "Division by zero", 91 "Object variable not set" |
| The program's own | The numbers a program or a library raises with [`ERROR`](error.md) |
<!-- src: crates\driver\tests\it\tries.rs; libqb\internal\c\libqb\src\error_handle.cpp -->

A failed [`_ASSERT`](_assert.md), "Out of stack space", the errors of memory blocks and a few others end the program inside
a block too. [Run-time errors](../appendix-errors.md) lists them.
<!-- src: crates\driver\tests\it\tries.rs; libqb\internal\c\libqb\src\error_handle.cpp -->

Print or log `_ERRORMESSAGE$` in a `CATCH` part, also while you expect one error only. Another may come in its place, such as
55 where a file was left open, or 9 from a mistake in the lines of the block. A part that says nothing hides it.
<!-- src: libqb\internal\c\libqb\src\error_handle.cpp -->

A file that the `TRY` part opened stays open when a later statement fails. Close it in a [`FINALLY`](finally.md) part:

```text
TRY
    OPEN f$ FOR INPUT AS #1
    LINE INPUT #1, title$
CATCH
    PRINT _ERRORMESSAGE$
FINALLY
    CLOSE #1
END TRY
```

`CLOSE` of a file that is not open does nothing.
<!-- src: language/file-io "OPEN and CLOSE" -->

A block does not take the errors of its own `CATCH` part. They go to the next `TRY` part around it, in the same procedure
or a calling one, after the block's `FINALLY` part. `ERROR ERR, _ERRORMESSAGE$` passes the error on that way, with its
number and text; its line is then the line of that `ERROR`.
<!-- src: crates\driver\tests\it\tries.rs -->

## Errors

These are compile errors:

- `CATCH` outside a block: "`CATCH` without `TRY`". A second one in a block: "the `TRY` on line 2 already has a `CATCH`".
  <!-- src: crates\syntax\tests\it\parser.rs -->
- Anything after the word, such as a variable: "`CATCH` stands alone: `ERR` holds the error's number and
  `_ERRORMESSAGE$` its text".
  <!-- src: crates\syntax\tests\it\parser.rs -->

## Differences

From QB64pe: QB64pe has no `CATCH` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v105_a1_failing_stores -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:catch_1 -->
```qb64
$EXTENSIONS:TRYCATCH

DIM version AS LONG
version = 3
TRY
    IF version > 2 THEN ERROR 100, "The file is of version" + STR$(version)
    PRINT "Loaded."
CATCH
    SELECT CASE ERR
        CASE 53: PRINT "There is no such file."
        CASE 100: PRINT _ERRORMESSAGE$
        CASE ELSE: ERROR ERR, _ERRORMESSAGE$
    END SELECT
END TRY
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in crates\driver\tests\it\tries.rs, `an_error_with_a_message` and `an_error_in_the_catch_part`.
<!-- end generated -->

## See also

[`TRY`](try.md), [`FINALLY`](finally.md), [`ERR`](err.md), [`_ERRORMESSAGE$`](_errormessage-str.md), [`_ERRORLINE`](_errorline.md),
[`ERROR`](error.md)
