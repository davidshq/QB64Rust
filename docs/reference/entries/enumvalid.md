# ENUMVALID

`ENUMVALID(name, n)` tells whether a number is the value of a member of an enum, so that a value read from a file
can be checked before it is converted. It is part of the language extension `ENUM`.

## Syntax

```text
ENUMVALID(name, n)
```

## Arguments

- `name`: an enum's name.
- `n`: an integer of any type.

## Result

A `LONG`: -1 when `name(n)` would give a member, 0 when it would raise error 5.

## Behavior

The number is compared exactly, in its own type: a value outside a `LONG`'s range is no member's. `ENUMVALID`
raises no error.
<!-- src: language/enums "Whether a number is a member's value"; verification\v81_e1_enum_values_names; verification\v81_e3_conversion_errors -->

With `$EXTENSIONS:_ENUM` the function is `_ENUMVALID`.
<!-- src: language/enums "The words of the feature are reserved where it is on" -->

## Errors

- A `SINGLE`, `DOUBLE` or `_FLOAT` argument is a compile error that names `CLNG`, as in the conversion `name(n)`.
  <!-- src: language/enums "Whether a number is a member's value" -->

## Differences

From QB64pe: QB64pe has no `ENUMVALID` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085 -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:enumvalid_1 -->
```qb64
$EXTENSIONS:ENUM
ENUM Hue
    Red
    Green
    Blue = 10
END ENUM

DIM c AS Hue, n AS LONG
n = 7
IF ENUMVALID(Hue, n) THEN c = Hue(n) ELSE c = Hue.Red
PRINT c
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. ENUMVALID is run in verification\v81_e1_enum_values_names and v81_e3_conversion_errors.
<!-- end generated -->

## See also

[`ENUM`](enum.md), [`ENUMNAME$`](enumname-str.md), [`CLNG`](clng.md)
