# NOTHING

`NOTHING` is the value that refers to no record: a city with no army in it, a window with no parent. Only a place
whose type says `OR NOTHING` may hold it. It is a word of the language extension `REFTYPES`, which the edition `next`
turns on.

## Syntax

```text
$EXTENSIONS:REFTYPES
name AS sharedtype OR NOTHING
name = NOTHING
IF name <> NOTHING THEN
IF name = NOTHING THEN
```

## Arguments

- `name`: a variable, a parameter, a field, a `TYPE`'s member, an array's element or a FUNCTION's result.
- `sharedtype`: the name of a [`REF TYPE`](ref-type.md).

## Behavior

A place declared `AS Army OR NOTHING` starts as `NOTHING`. It may be given an army or `NOTHING`, and `=` and `<>` ask
which it holds. A place declared `AS Army` never holds `NOTHING`.
<!-- src: tests\reference\examples\nothing_1; tests\frontend\reftypes_new_errors.bas -->

`NOTHING` has no fields. So a field of a value that may be `NOTHING` can be used only where a test shows that it is not.
The same holds where such a value is stored, passed or returned as a type without `OR NOTHING`. These count as a test:

- the `THEN` part of `IF c.army <> NOTHING`, and the `ELSE` part of `IF c.army = NOTHING`;
  <!-- src: tests\frontend\reftypes_test_check.bas -->
- the lines after `IF c.army = NOTHING THEN EXIT SUB`, or after another part that always leaves or gives `c.army` a
  record;
  <!-- src: tests\frontend\reftypes_test_check.bas -->
- the body of `DO WHILE w <> NOTHING`, `DO UNTIL w = NOTHING` and `WHILE w <> NOTHING`;
  <!-- src: tests\frontend\reftypes_test_check.bas -->
- the right side of `_ANDALSO` after such a test, as in `IF c.army <> NOTHING _ANDALSO c.army.supply > 0 THEN`, and the
  right side of `_ORELSE` after `c.army = NOTHING`;
  <!-- src: tests\frontend\reftypes_test_check.bas -->
- an assignment of a value that is a record, as `w = NEW City`, and the variable of `FOR EACH c IN cities`.
  <!-- src: tests\frontend\reftypes_test_check.bas; tests\reference\examples\nothing_1 -->

A test is of a variable or of a dotted name such as `c.army`. An array's element and a FUNCTION's result are stored in a
variable first, and that is tested.
<!-- src: tests\frontend\reftypes_test_value_errors.bas -->

A test stops counting at a line that assigns to the tested name or to a part of it (`c` or `c.army`), where that
variable is passed `BYREF` (or passed at all, where [`PARAMS`](byref.md) is off), at a label, at a `GOSUB` and at
`CLEAR`. In a loop it stops at the top of each pass when a line of the loop does one of these.
<!-- src: tests\frontend\reftypes_test_errors.bas -->

`AND` and `OR` are no test, since they always work out both sides.
<!-- src: tests\frontend\reftypes_test_errors.bas -->

The compiler does not look into a SUB that is called inside the `IF`, which may set `c.army` to `NOTHING`. So each use
of a field is checked again when the program runs, and one through `NOTHING` raises error 91, "Object variable not set".
Under `ON ERROR` with `RESUME NEXT`, the failed use reads zero or an empty string, and a store does nothing.
<!-- src: verification\v98_c1_nothing.bas; verification\v98_h1_unhandled.bas -->

A read that fails under `RESUME NEXT`, as `c = cities[99]`, gives `NOTHING`, also to a variable declared `AS City`. A
later use of it raises error 91. A FUNCTION whose result is a shared record type without `OR NOTHING`, and which ends
without giving one, raises error 91 at the call.
<!-- src: verification\v98_c1_nothing.bas -->

## Errors

These are compile errors:

- A field with no test before it: "`c.army` may be `NOTHING` here, which has no fields: use it inside
  `IF c.army <> NOTHING THEN`".
  <!-- src: tests\frontend\reftypes_test_errors.bas -->
- The same after `AND` or `OR`: "`AND` and `OR` are no test of it, since they always work out both sides; write
  `_ANDALSO` for `AND` (`_ORELSE` for `OR`), or one `IF` inside the other".
  <!-- src: tests\frontend\reftypes_test_errors.bas -->
- The same of an element or a FUNCTION's result: "store it in a variable `x` declared `OR NOTHING`, and use that inside
  `IF x <> NOTHING THEN`".
  <!-- src: tests\frontend\reftypes_test_value_errors.bas -->
- `NOTHING` where a record must be: "`NOTHING` cannot stand here: a value of type `City` always refers to a record; only
  one of `City OR NOTHING` may be `NOTHING`".
  <!-- src: tests\frontend\reftypes_new_errors.bas -->
- `OR NOTHING` after another type: "`OR NOTHING` stands only after a shared record type (`REF TYPE`), not after `LONG`".
  <!-- src: tests\frontend\reftypes_types_errors.bas -->

## Differences

From QB64pe: QB64pe has no `NOTHING`, and rejects the line `$EXTENSIONS:REFTYPES` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v98_c1_nothing.bas -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:nothing_1 -->
```qb64
$EXTENSIONS:REFTYPES, DIMINIT

REF TYPE Pane
    title AS STRING
    parent AS Pane OR NOTHING
END TYPE

DIM root AS Pane = NEW Pane(title = "Desktop")
DIM box AS Pane = NEW Pane(title = "Dialog", parent = root)
PRINT root.parent = NOTHING

DIM w AS Pane OR NOTHING = NEW Pane(title = "Button", parent = box)
DO WHILE w <> NOTHING
    PRINT w.title
    w = w.parent
LOOP
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v98_b1_circles and v98_c1_nothing.
<!-- end generated -->

## See also

[`REF TYPE`](ref-type.md), [`NEW`](new.md), [`_ANDALSO`](_andalso.md), [`_ORELSE`](_orelse.md),
[`ON ERROR`](on-error.md)
