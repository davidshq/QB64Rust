# NEW

`NEW name(field = value, …)` makes a new record of a shared record type and gives a reference to it. It is a word of
the language extension `REFTYPES`, which the edition `next` turns on.

## Syntax

```text
$EXTENSIONS:REFTYPES
NEW name
NEW name(field = value [, field = value]...)
```

## Arguments

- `name`: the name of a [`REF TYPE`](ref-type.md), or `module.name` for a type that a module exports.
- `field`: the name of one of its fields. The fields may stand in any order.
- `value`: the field's first value, converted as an assignment converts it.

## Result

A reference to the new record. It is stored, passed, returned, added to a list, or used at once:
`cities.Add(NEW City(cname = "Oslo", owner = north))`.
<!-- src: verification\v98_a1_share.bas -->

## Behavior

A field that is left out gets its type's zero value: 0, an empty string, an empty list or map, a `TYPE` of zeros, or
[`NOTHING`](nothing.md) for a field declared `OR NOTHING`. `NEW Side` with no parentheses makes a record of zero values.
<!-- src: tests\reference\examples\new_1; verification\v98_f1_records.bas -->

A field whose type is a shared record type without `OR NOTHING` has no zero value, so `NEW` must give it.
<!-- src: tests\frontend\reftypes_new_errors.bas -->

Each `NEW` that runs makes another record, so two records with equal fields are not equal.
<!-- src: tests\reference\examples\new_1 -->

## Errors

These are compile errors:

- A required field left out: "a `City` must have its `owner` from the start: give it in `NEW City(…)`".
  <!-- src: tests\frontend\reftypes_new_errors.bas -->
- A field the type does not have: "`gold` is no field of `Army`". A field given twice: "the field `supply` is given
  twice".
  <!-- src: tests\frontend\reftypes_new_errors.bas -->
- A value without its field's name: "expected `field = value`: a field of a new record is given by its name".
  <!-- src: tests\frontend\reftypes_new_errors.bas -->
- A `TYPE`: "`Spot` is a `TYPE`, which `DIM` makes: `NEW` makes a record of a `REF TYPE`". Any other name: "no shared
  record type (`REF TYPE`) is named `Nowhere`".
  <!-- src: tests\frontend\reftypes_new_errors.bas -->
- `new` used as a name: "`NEW` is a reserved word in this file, since the extension `REFTYPES` is on; to keep the name,
  write `$EXTENSIONS:_REFTYPES`".
  <!-- src: tests\frontend\reftypes_new_errors.bas -->

## Differences

From QB64pe: QB64pe has no `NEW`, and rejects the line `$EXTENSIONS:REFTYPES` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v98_a1_share.bas -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:new_1 -->
```qb64
$EXTENSIONS:REFTYPES, DIMINIT

REF TYPE Side
    title AS STRING
    cash AS LONG
END TYPE

DIM s AS Side = NEW Side(cash = 500, title = "Rebels")
DIM t AS Side = NEW Side(title = "Rebels")
PRINT s.title; s.cash
PRINT t.title; t.cash
t.cash = 500
PRINT s = t
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v98_a1_share and v98_f1_records.
<!-- end generated -->

## See also

[`REF TYPE`](ref-type.md), [`NOTHING`](nothing.md), [`DIM`](dim.md), [`LIST`](list.md)
