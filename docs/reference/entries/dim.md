# DIM

`DIM` declares variables and arrays and gives them a type: `DIM total AS LONG`, `DIM scores(1 TO 5) AS INTEGER`.
`DIM SHARED` in the main module makes them visible in the procedures below it.

## Syntax

```text
DIM [SHARED] name[(bounds)] [AS type] [, name[(bounds)] [AS type]]...
DIM [SHARED] AS type name[(bounds)] [, name[(bounds)]]...
```

## Arguments

- `name`: a variable or array name, with a type suffix or an `AS` clause, not both.
- `bounds`: for each dimension, `upper` or `lower TO upper`, separated by commas.
- `type`: a numeric type, `STRING`, `STRING * n`, a user type or `_MEM`.

## Behavior

`DIM name AS type` declares a variable of that type. With `AS type` before the names, every name of the list gets
that type: `DIM AS DOUBLE x, y`.
<!-- src: language/arrays-and-types "DIM AS type lists"; tests\reference\examples\dim_1 -->

A dimension written `upper` runs from 0, or from 1 under `OPTION BASE 1`. Bounds that are not whole numbers are
rounded half to even: `DIM a(2.5)` runs from 0 to 2.
<!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "OPTION BASE" -->

Every element starts at 0, as an empty string, or as NUL bytes for a fixed-length string. A variable declared by
`DIM` starts the same way.
<!-- src: language/arrays-and-types "Static arrays"; tests\reference\examples\dim_1 -->

In the main module, an array with constant bounds is static: it exists from the start of the program, and its `DIM`
line does nothing when it runs, even when it runs twice. A bound with an operator, such as `DIM a(k + 1)`, or a
variable, or `$DYNAMIC` in effect, makes a dynamic array, which `REDIM` can change.
<!-- src: language/arrays-and-types "Static arrays" -->

A dynamic array with a dimension of no element, its upper bound one below its lower bound, raises error 5 and is
left allocated with those bounds and no element. With an upper bound lower still, it raises error 5 and is left not
allocated. With the fix `dim-empty-error` on ([Fixes](../chapters/fixes.md)), a dimension of no element also leaves
it not allocated, and a `DIM` whose bound raises an error allocates nothing.
<!-- src: language/arrays-and-types "Dynamic arrays" -->

An array is a name plus a type, in a name space of its own: `DIM a(3)` and a variable `a` are two things.
`DIM a()` with nothing in the parentheses declares the variable `a`, not an array.
<!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "A scalar and an array of one name" -->

`DIM` in a SUB or FUNCTION declares a local, new on each call. An array there is dynamic unless the procedure is
`STATIC`.
<!-- src: language/procedures "Procedure scopes"; language/arrays-and-types "Static arrays" -->

In the edition `next`, a variable or array that a `DIM` declares in a block is known only from there to the end of that
block. A block is a part of an `IF`, also of one on a single line, the body of a loop, a `CASE`, or a part of a `TRY`. Two
blocks beside each other may declare one name, with any types. The test after `LOOP` stands outside the loop's body, so
a variable it reads is declared above the `DO`. In the edition `qb64pe` such a variable is known to the end of the main
module or the procedure.
<!-- src: tests\frontend\next_blocks_ok.bas; tests\frontend\next_blocks_errors.bas; crates\driver\tests\it\declarations.rs -->

In the edition `next`, a `DIM` that runs again gives its variables their first values again: a number is 0, a string,
a list and a map are empty, and an array has new elements, with the bounds that hold then. So each pass of a loop starts
with a fresh variable. In a procedure with `STATIC` after its header the variables keep their values, and the
`DIM` of an array with a bound such as `n` or `2 + 3` raises error 10 when it runs again. A `DIM` of a large
array in a loop clears it at each pass, which takes time: declare the array above the loop if it need not be cleared.
<!-- src: crates\driver\tests\it\declarations.rs -->

In the edition `next`, `DIM a(9)` declares a fixed array and `DIM a()` one that [`REDIM`](redim.md) may resize, which has
no elements yet ([Arrays in the edition next](../chapters/arrays-and-types.md#arrays-in-the-edition-next)).
<!-- src: crates\driver\tests\it\declarations.rs; tests\frontend\next_arrays_errors.bas -->

`DIM SHARED` in the main module makes the variable visible in every procedure that comes later in the file. A
procedure above the `DIM SHARED` line does not see it: its name there is a local.
<!-- src: language/procedures "Procedure scopes" -->

With the language extension `ENUM`, `DIM c AS Hue` declares a variable of an enum, and `DIM cash(Side) AS LONG` an
array indexed by one, from the smallest member's value to the largest ([`ENUM`](enum.md)).
<!-- src: language/enums "The enum is a type"; language/enums "An array declared by an enum"; verification\v81_c1_enum_arrays -->

In a module (language extension `MODULES`), a variable of the top level declared with `DIM SHARED` is seen
by every procedure of the module, and one declared with a plain `DIM` only by a procedure that names it in
its own `SHARED` statement, as in the main module. Only a `DIM SHARED` variable can be exported
([`MODULE`](module.md)).
<!-- src: language/modules "A module's own variables"; language/modules "The EXPORT list"; verification\v84_d3_module_variables -->

With the language extension `COLLECTIONS`, `DIM names AS LIST OF STRING` declares an empty list ([`LIST`](list.md)).
The type stands after the name: the form with the type before the names does not take it. A list's name has no
suffix, and an array of the same name may stand beside it.
<!-- src: language/collections "The LIST and MAP types"; language/collections "A collection variable's name"; verification\v85_d1_list_storage -->

With the language extension `DIMINIT`, a variable may be declared with its value: `DIM n AS LONG = 5`,
`DIM t$ = "x"`, or `DIM AS LONG a = 1, b = a + 1`. The line declares the variable, then assigns the value as
`n = 5` on that line would, with the same conversions and errors. The value is assigned again each time the
line runs, so in a loop the variable starts each pass with it. The items are declared and assigned from left
to right, so a value may use a variable to its left. A value needs a type written, as an `AS` clause or a
suffix. A `FOR` line may declare its counter the same way ([`FOR`](for.md)).
<!-- src: language/arrays-and-types "A DIM item with a value"; language/arrays-and-types "When and in which order DIM values are assigned" -->

With the language extension `REFTYPES`, a variable of a [`REF TYPE`](ref-type.md) is declared with its record,
`DIM c AS City = NEW City(…)`, or as one that may hold none, `DIM c AS City OR NOTHING`, which starts as
[`NOTHING`](nothing.md). An array of them is declared `DIM cities(40) AS City OR NOTHING`.
<!-- src: tests\frontend\reftypes_types_check.bas; tests\frontend\reftypes_types_errors.bas -->

## Errors

These are compile errors:

- A name with a type suffix and an `AS` clause, as in `DIM a%% AS _BYTE`: "a name with a type suffix cannot have an
  `AS` clause".
  <!-- src: language/numeric-semantics "Numeric types"; verification\v21_x09_suffix_and_as -->
- A suffix on a name of a `DIM AS type` list: "a name in a list with the type before the names cannot have a type
  suffix: `b%`".
  <!-- src: language/arrays-and-types "DIM AS type lists" -->
- A second `DIM` of a variable: "name already in use: `x`". A second `DIM` of a static array: "the static array `a`
  is already declared".
  <!-- src: language/arrays-and-types "Static arrays" -->
- In the edition `next`, a name used below the block that declares it, or declared again there: "`total` is known only
  inside the `FOR` of line 2, where it is declared". A `DIM SHARED` in a block: "`DIM SHARED` cannot stand inside a
  block, where the code below the block would not know the name: write it above the block".
  <!-- src: tests\frontend\next_blocks_errors.bas -->
- In the edition `next`, a second declaration of an array: "the array `a` is already declared here".
  <!-- src: tests\frontend\next_arrays_errors.bas -->
- An upper bound below the lower bound, as in `DIM a(3 TO 1)`: "invalid bounds for `a`: 3 TO 1".
  <!-- src: language/arrays-and-types "Static arrays" -->
- A `DIM` of a constant's name: "name already in use".
  <!-- src: language/constants "CONST visibility" -->
- With `DIMINIT`, a value on an array, as in `DIM a(3) AS LONG = 0`: "the array `a` cannot be given a value in
  its `DIM`: assign its elements below". A value on a name with no type written, as in `DIM n = 5`: "`n` has no
  type written: declare it `DIM n AS type = value`, or with a type suffix". A value in `REDIM`, `COMMON` or
  `SHARED`: "`REDIM` takes no value: only `DIM` declares a variable with its value". A `STATIC` scalar takes a
  value ([STATIC](static.md)).
  <!-- src: language/arrays-and-types "Where a DIM value is refused" -->

## Differences

From QuickBASIC 4.5: an array used without `DIM` in a SUB is an array 0 to 10 there, kept between calls. In
QB64Rust, as in QB64pe, every use raises error 9 until a `DIM` or `REDIM` of it in the SUB runs
(`DIVERGENCES-QB45.md` Q-009).
<!-- src: Q-009; language/arrays-and-types "Implicit arrays" -->

From QB64pe: a dynamic array with a dimension of fewer than no element, as `DIM d(n)` with `n = -3`, raises error 5
there and then ends the program with "Out of memory", past any `ON ERROR` handler. QB64Rust raises error 5 and
allocates nothing, so a handler can go on (`DIVERGENCES-QB64PE.md` D-040).
<!-- src: D-040 -->

From QuickBASIC 4.5: an array used without `DIM` gets the warning "Array not dimensioned" there at its first
use. QB64Rust, as QB64pe, gives no message (`DIVERGENCES-QB45.md` Q-017).
<!-- src: Q-017 -->

## Availability

<!-- begin generated: availability -->
Supported. All 75 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:dim_1 -->
```qb64
DIM total AS LONG, name1 AS STRING
DIM AS DOUBLE x, y
DIM scores(1 TO 5) AS INTEGER
DIM grid(3, 3)
total = 100000: name1 = "Davout": x = 1 / 3
scores(1) = 90: scores(5) = 70
grid(3, 3) = 2.5
PRINT name1; total; x; y
PRINT "scores runs from"; LBOUND(scores); "to"; UBOUND(scores); "and scores(5) is"; scores(5)
PRINT "grid(3, 3) is"; grid(3, 3); "and grid(0, 0) is"; grid(0, 0)
END
```

Output:

```text
Davout 100000  .3333333333333333  0 
scores runs from 1 to 5 and scores(5) is 70 
grid(3, 3) is 2.5 and grid(0, 0) is 0 

Press any key to continue
```
<!-- end generated -->

## See also

[`REDIM`](redim.md), [`SHARED`](shared.md), [`STATIC`](static.md), [`COMMON`](common.md), [`OPTION`](option.md), [`TYPE`](type.md), [`ERASE`](erase.md).
