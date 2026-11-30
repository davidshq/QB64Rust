# Enums

An enum is a type with a fixed set of named members, such as the sides of a war or the phases of a turn. A value of
one enum is never taken for a number, or for a value of another enum, so the compiler finds such a mix-up. Enums
are a language extension: a file uses them after `$EXTENSIONS:ENUM`.

The pages of this area: [ENUM](../entries/enum.md), [ENUMNAME$](../entries/enumname-str.md),
[ENUMVALID](../entries/enumvalid.md), [$EXTENSIONS](../entries/meta-extensions.md).

## Declaring an enum

An `ENUM` block lists the members, each with a value: 0 for the first, then one more each, or the value after `=`.
Every enum has a member of value 0, which a new variable holds, and no two members share a value.
<!-- src: language/enums "The ENUM block"; language/enums "Member values"; language/enums "Every value once, and a member for zero" -->

<!-- begin generated: example:enum_1 -->
```qb64
$EXTENSIONS:ENUM
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM

DIM c AS Hue
c = Hue.Green
SELECT CASE c
    CASE Hue.Red: PRINT "stop"
    CASE Hue.Green: PRINT "go"
    CASE Hue.Blue: PRINT "sky"
END SELECT
FOR EACH c IN Hue
    PRINT ENUMNAME$(c); CLNG(c)
NEXT
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v81_e1_enum_values_names and v81_e2_for_each.
<!-- end generated -->

## A checked type

A member is written with its enum's name, `Side.Union`. A value of the enum goes only where a value of that enum is
expected: a variable, a parameter, a comparison, a `CASE`, a `CONST`, `SWAP` and an index of an array the enum
declares. Everything else is a compile error that names the enum.
<!-- src: language/enums "Members are named with the enum's name"; language/enums "What may be done with an enum value"; language/enums "A value of another type is refused" -->

The way out to numbers and strings is explicit: `CLNG(c)` gives the value, `Side(n)` the member of a number,
`ENUMNAME$(c)` the name and `Side(name$)` the member of a name. A number that is no member's value raises error 5,
and `ENUMVALID(Side, n)` tells before the conversion.
<!-- src: language/enums "From an enum value to a number"; language/enums "From a number to an enum value"; language/enums "A member's name as a string, and back"; language/enums "Whether a number is a member's value" -->

`PRINT`, `LPRINT` and `PRINT #` show a value as its member's name, for a quick look.
<!-- src: language/enums "PRINT shows a member's name" -->

## Every member handled

A `SELECT CASE` over an enum with no `CASE ELSE` names every member, so adding a member points at each one that must
handle it. `FOR EACH c IN Side` loops over the members.
<!-- src: language/enums "A SELECT CASE over an enum names every member"; language/enums "A loop over all members" -->

## Arrays by an enum

`DIM cash(Side) AS LONG` has one element per value from the smallest member's to the largest, indexed only by the
enum. An array parameter keeps the check when it names the enum, `SUB Total (a(Side) AS LONG)`, and a plain `a()`
indexes by numbers.
<!-- src: language/enums "An array declared by an enum"; language/enums "An array parameter declared by an enum"; language/enums "A plain array parameter takes numbers"; verification\v81_c1_enum_arrays -->

## In files

A value of an enum is stored as a `LONG`, so a record file keeps its numbers. Bytes read from a file are not
checked: a variable may then hold a value that is no member, which `PRINT` shows as `Side(99)`.
<!-- src: language/enums "The enum is a type"; language/enums "Bytes that are no member"; verification\v81_e5_enum_bytes -->
