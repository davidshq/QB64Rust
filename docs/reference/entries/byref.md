# BYREF

`BYREF` lets a SUB or FUNCTION change its caller's variable. It is a word of the language extension `PARAMS`,
which the edition `next` turns on: there every argument is a copy, unless both the parameter and the argument
are marked `BYREF`.

## Syntax

```text
$EXTENSIONS:PARAMS
SUB name (BYREF parameter AS type, ...)
FUNCTION name (BYREF parameter AS type, ...)
SUB name (BYREF REDIM parameter() AS type, ...)
name BYREF variable, ...
CALL name(BYREF variable, ...)
result = name(BYREF variable, ...)
```

## Arguments

- `parameter`: a parameter of any type a parameter may have, a whole array `a()` included.
- `variable`: a variable, an array element, a record's member or a whole array `a()`, of the parameter's
  exact type.

## Behavior

In a file with `PARAMS` on, each argument of a SUB or FUNCTION defined there is a copy: a number, a string, a
record, a list, a map or a whole array. What the procedure does to its parameter stays inside it. A parameter written
`BYREF parameter` shares the caller's variable instead, and each call writes `BYREF` before that argument, so the
line that calls shows which variables may change.
<!-- src: tests\frontend\params_ir.bas; tests\reference\examples\byref_1 -->

A whole array is copied with the caller's bounds, so a `REDIM` inside changes only the copy. Written
`BYREF a() AS LONG`, with `BYREF a()` at the call, the procedure shares the caller's array, and its `REDIM`
reaches the caller.
<!-- src: tests\frontend\params_ir.bas; verification\v97_e1_arrays.bas -->

In the edition `next`, a procedure may resize the caller's array only when its header says so:
`SUB Grow (BYREF REDIM a() AS LONG)`. The call stays `Grow(BYREF b())`, and `b` must be an array that `DIM b()` declares, a
`BYREF REDIM` parameter, or a member array marked `_DYNAMIC`. A parameter `BYREF a()` takes any array and keeps its bounds:
`ERASE` there clears the elements. No other parameter can be resized, a copy neither.
<!-- src: crates\driver\tests\it\declarations.rs; tests\frontend\next_arrays_errors.bas -->

An array argument has elements of the parameter's type. In the edition `next` this is the exact type: an
`_UNSIGNED LONG` array does not go to a `LONG` parameter.
<!-- src: tests\frontend\next_arrays_errors.bas -->

In the edition `next`, while an element of a resizable array is passed `BYREF`, or a member of an element, a `REDIM`, an
`ERASE` and a [`ToArray`](list.md) of that array raise error 10 until the call has ended. This does not cover a member
array marked `_DYNAMIC`: do not resize or erase one while an element of it is passed `BYREF`, since the procedure's
parameter then names memory that is freed.
<!-- src: crates\driver\tests\it\declarations.rs -->

The file that defines the procedure decides how its arguments are taken. A file with `PARAMS` off calls a
procedure that has `BYREF` parameters with a plain variable in their place, and a file with it on calls a
procedure of a file with it off as that file would. Where `PARAMS` is off, `BYREF` is no word, and `byref` may be a
variable's name; with it on, `byref` is still a name everywhere but before a parameter or an argument.
<!-- src: tests\frontend\params_off_errors.bas; tests\frontend\extensions_params_underscore_errors.bas -->

`BYVAL` stays a word of `DECLARE LIBRARY` ([DECLARE LIBRARY](declare-library.md)). A SUB or FUNCTION of the
program takes no `BYVAL`.
<!-- src: tests\frontend\params_errors.bas -->

## Errors

These are compile errors, in a file with `PARAMS` on:

- A `BYREF` argument that is no place: "a `BYREF` argument is a variable, an array element, a member or a whole
  array: `5` is none".
  <!-- src: tests\frontend\params_errors.bas -->
- A `BYREF` argument of another type: "`k%` is `INTEGER` and the parameter `x` is `LONG`: a `BYREF` argument has
  the parameter's type".
  <!-- src: tests\frontend\params_errors.bas -->
- A `BYREF` parameter whose argument has no mark: "the parameter `x` is `BYREF`: write `BYREF n&` to let the
  procedure change it".
  <!-- src: tests\frontend\params_errors.bas -->
- A mark where the parameter has none: "the parameter `x` is not `BYREF`: write the argument without `BYREF`".
  <!-- src: tests\frontend\params_errors.bas -->
- A mark before an argument of a built-in: "`BYREF` stands before an argument of a SUB or FUNCTION whose parameter
  is `BYREF`".
  <!-- src: tests\frontend\params_errors.bas -->
- `BYREF (q)`, which reads as an element of an array named `byref`: the message says to write `BYREF` before a
  variable, without parentheses.
  <!-- src: tests\frontend\params_errors.bas -->
- `REDIM` without `BYREF` before it: "`REDIM` in a header stands after `BYREF`: `BYREF REDIM name()`". Before a parameter
  that is no array: "`REDIM` in a header is for an array: `BYREF REDIM x()`". In the edition `qb64pe`: "`BYREF REDIM` in a
  header needs the edition `next`".
  <!-- src: tests\frontend\next_arrays_errors.bas; tests\frontend\params_redim_errors.bas -->
- A fixed array for a `BYREF REDIM` parameter: "this argument may be resized, and `a` is a fixed array: declare it with
  `DIM a() AS LONG` to resize it".
  <!-- src: tests\frontend\next_arrays_errors.bas -->
- `BYVAL` in a SUB's or FUNCTION's header: "expected `,` or `)`".
  <!-- src: tests\frontend\params_errors.bas -->

## Differences

QB64pe has no `BYREF`, and every argument there that is a variable is shared. QB64pe rejects a file with a
`$EXTENSIONS` line ([$EXTENSIONS](meta-extensions.md)).

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:byref_1 -->
```qb64
$EXTENSIONS:PARAMS

DIM total AS LONG, label AS STRING
total = 5
label = "count"
Bump BYREF total, label
PRINT label; total
END

SUB Bump (BYREF n AS LONG, s AS STRING)
    n = n + 1
    s = UCASE$(s)
    PRINT s; n
END SUB
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v97_a1_copies and v97_b1_byref.
<!-- end generated -->

## See also

[SUB](sub.md), [FUNCTION](function.md), [CALL](call.md), [$EXTENSIONS](meta-extensions.md), chapter
[Procedures](../chapters/procedures.md#copied-arguments-and-byref)
