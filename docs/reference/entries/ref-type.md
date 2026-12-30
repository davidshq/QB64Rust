# REF TYPE

`REF TYPE … END TYPE` defines a shared record type: a record that several variables, fields and lists can refer to at
once. A city and the army in it can each refer to the other, and what is changed through one name is seen through
all. A `TYPE` is copied by `=`; a `REF TYPE` is not. It is a form of the language extension `REFTYPES`, which the
edition `next` turns on.

## Syntax

```text
$EXTENSIONS:REFTYPES
REF TYPE name
    field AS type
    field AS sharedtype OR NOTHING
    AS type field [, field]...
END TYPE
```

## Arguments

- `name`: the type's name. A `REF TYPE` and a `TYPE` cannot share one.
- `field`: a field's name, without a type suffix.
- `type`: any type a variable may have but `_BIT`: a number, a `STRING`, a `STRING * n`, a `TYPE`, an enum, a list, a
  map or a shared record type.
- `sharedtype`: the name of a `REF TYPE`.

## Behavior

A variable of a shared record type holds a reference: it says which record is meant. [`NEW`](new.md) makes a record,
and `c.cname` reads or stores a field of the record that `c` refers to.
<!-- src: tests\reference\examples\ref-type_1; verification\v98_a1_share.bas -->

What is shared and what is copied:

| Line | What happens |
|---|---|
| `b = a`, two armies | Both names are the same army. No field is copied |
| `b = a`, two records of a plain `TYPE` with an `Army` member | The members are copied. Both records refer to the same army |
| `l2 = l1`, two lists of armies | The list is copied, the armies are not: both lists hold the same armies |
| `Hold(c)` | The SUB works on the caller's city, with no mark at the call |
| `Replace(BYREF c)` | The SUB may also make the caller's `c` another city |
| `FOR EACH a IN armies` | `a` is each army itself, so `a.supply = 0` changes it |
| `IF a = b`, `armies.Find(a)` | They ask whether it is the same record. Equal fields do not make two records equal |
<!-- src: verification\v98_a1_share.bas; verification\v98_b1_circles.bas; verification\v98_f1_records.bas; verification\v98_i1_game.bas -->

There is no built-in copy of a shared record. A program that needs one writes a FUNCTION that makes a
[`NEW`](new.md) record from the fields it wants to copy.
<!-- src: verification\v98_a1_share.bas -->

The types of a program are known before its statements, so two types may name each other in either order.
<!-- src: tests\frontend\reftypes_fields_check.bas; tests\frontend\reftypes_types_check.bas -->

A value of type `City` always refers to a record. `City OR NOTHING` may also hold [`NOTHING`](nothing.md), and starts
as `NOTHING`. So a variable of type `City` is declared with its value, `DIM c AS City = NEW City(…)`. An array's
elements and a `TYPE`'s member start with nothing in them, so they are declared `OR NOTHING`. A list and a map start
empty, so `LIST OF City` needs no `OR NOTHING`.
<!-- src: tests\frontend\reftypes_types_check.bas; tests\frontend\reftypes_types_errors.bas -->

A shared record passed to a SUB or FUNCTION is the caller's record. With [`PARAMS`](byref.md) on, the parameter is a
copy of the reference: a procedure that assigns another record to its parameter leaves the caller's variable as it
was, unless both are marked `BYREF`. With `PARAMS` off, an argument that is a variable is shared, as any other is.
<!-- src: verification\v98_a1_share.bas; verification\v98_c1_nothing.bas; verification\v98_e1_params_off.bas -->

A program never frees a record. A record goes away when nothing in the program can reach it any more, and its
strings and lists go with it. Records that refer to each other in a circle, as a city and its army do, are found and
freed while the program runs.
<!-- src: verification\v98_b1_circles.bas; tests\libqb\ref_rt.cpp -->

A SUB that raises an error which a handler ends with `RESUME label`, at a label outside the SUB, is never left. The
records its variables refer to are then kept until the program ends.
<!-- src: verification\v98_d1_ways_out.bas -->

A module (language extension `MODULES`) may export a shared record type, which another file names as `World.City`.
That file needs `REFTYPES` on too.
<!-- src: verification\v98_j1_modules.bas; crates\driver\tests\it\modules.rs -->

`$EXTENSIONS:_REFTYPES` turns the extension on with its words spelled `_REF TYPE`, `_NEW` and `_NOTHING`, and `ref`,
`new` and `nothing` stay free as names.
<!-- src: tests\frontend\reftypes_underscore_check.bas -->

## Errors

These are compile errors:

- The block in a file with the extension off: "`REF` is a language extension of QB64Rust, which this file does not
  turn on: add the line `$EXTENSIONS:REFTYPES` before its first statement".
  <!-- src: tests\frontend\reftypes_off_errors.bas -->
- An array as a field: "a field of a `REF TYPE` cannot be an array: use a `LIST OF LONG`". A `_BIT` field: "a field of
  a `REF TYPE` cannot be a `_BIT`".
  <!-- src: tests\frontend\reftypes_types_errors.bas -->
- Types that must refer to one another, so that none can be made first: "the shared record types `City` and `Army`
  must refer to one another, so none of them can be made first: write `OR NOTHING` after the type of one of their
  fields, such as `army` of `City`".
  <!-- src: tests\frontend\reftypes_types_errors.bas -->
- A variable without its value: "`c` must refer to a record from the start: write `DIM c AS City = NEW City(…)`, or
  `DIM c AS City OR NOTHING`".
  <!-- src: tests\frontend\reftypes_types_errors.bas -->
- An array of them without `OR NOTHING`: "an array's elements start as `NOTHING`: write `AS City OR NOTHING`, or use a
  `LIST OF City`".
  <!-- src: tests\frontend\reftypes_types_errors.bas -->
- One type where another is expected: "`lee` refers to an `Army`, where a `City` is expected".
  <!-- src: tests\frontend\reftypes_pass_errors.bas -->
- `<`, `>`, `<=` or `>=` between references: "records have no order: `=` and `<>` ask whether two values refer to the
  same record".
  <!-- src: tests\frontend\reftypes_compare_errors.bas -->
- A reference where a number or a string is taken, as in `PRINT c`, `IF c THEN`, `STR$(c)` or `_IIF`: "`c` refers to a
  `City`, which is no number and no string: name one of its fields, as in `c.cname`".
  <!-- src: tests\frontend\reftypes_out_errors.bas -->
- A reference, or a `TYPE` or array that holds one, where its bytes are taken: `GET`, `PUT`, `LEN`, `_MEM`, `VARPTR`,
  `COMMON`, `FIELD` and `DECLARE LIBRARY`. The message ends "a reference has no meaning outside the running program".
  Save the fields, and make the records again when loading.
  <!-- src: tests\frontend\reftypes_out_errors.bas -->

At run time, a field used through `NOTHING` raises error 91, "Object variable not set" ([`NOTHING`](nothing.md)).
<!-- src: verification\v98_c1_nothing.bas; verification\v98_h1_unhandled.bas -->

## Differences

From QB64pe: QB64pe has no shared records, and rejects the line `$EXTENSIONS:REFTYPES` (`DIVERGENCES-QB64PE.md`
D-085).
<!-- src: D-085; verification\v98_a1_share.bas -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:ref-type_1 -->
```qb64
$EXTENSIONS:REFTYPES, DIMINIT, COLLECTIONS

REF TYPE City
    cname AS STRING
    army AS Army OR NOTHING
END TYPE
REF TYPE Army
    aname AS STRING
    supply AS LONG
    location AS City
END TYPE

DIM cairo AS City = NEW City(cname = "Cairo")
DIM grant AS Army = NEW Army(aname = "Grant", supply = 9, location = cairo)
cairo.army = grant

DIM attacker AS Army = grant
attacker.supply = 3
PRINT grant.supply; attacker = grant
PRINT grant.location.cname
IF cairo.army <> NOTHING THEN PRINT cairo.army.aname
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v98_a1_share and v98_i1_game.
<!-- end generated -->

## See also

[`NEW`](new.md), [`NOTHING`](nothing.md), [`TYPE`](type.md), [`LIST`](list.md), [`BYREF`](byref.md),
[`$EXTENSIONS`](meta-extensions.md), chapter [Arrays and user types](../chapters/arrays-and-types.md#shared-records)
