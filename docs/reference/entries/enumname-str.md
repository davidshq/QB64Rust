# ENUMNAME$

`ENUMNAME$(value)` gives the name of an enum's member as its block spells it. It is part of the language extension
`ENUM`: a file uses it after the line `$EXTENSIONS:ENUM`.

## Syntax

```text
ENUMNAME$(value)
```

## Arguments

- `value`: a value of an enum.

## Result

A `STRING`: the member's name, without the enum's name.

## Behavior

`ENUMNAME$(Hue.Green)` is `Green`. The enum's name with a string in parentheses goes the other way: `Hue("green")`
is the member whose name equals the string, letter case ignored. Blanks are not removed, and `"Hue.Green"` is no
member's name.
<!-- src: language/enums "A member's name as a string, and back"; verification\v81_e1_enum_values_names; verification\v81_e3_conversion_errors -->

With `$EXTENSIONS:_ENUM` the function is `_ENUMNAME$`, and `ENUMNAME$` is an ordinary name. In a file with the
extension off it is an ordinary name too.
<!-- src: language/enums "The words of the feature are reserved where it is on"; language/enums "What a file with the feature off may use" -->

## Errors

- A value that is no member, as one read from a file, raises error 5. Under `RESUME NEXT` the function then gives
  an empty string, as `CHR$(-1)` does.
  <!-- src: language/enums "Bytes that are no member"; language/enums "A conversion's error behaves as a built-in function's"; verification\v81_d2_enumname_resume_next -->
- `Hue(name$)` raises error 5 when no member has that name; a string constant that names none is a compile error.
  <!-- src: language/enums "A member's name as a string, and back"; verification\v81_e3_conversion_errors -->
- An argument that is no value of an enum is a compile error: "`ENUMNAME$` takes a value of an enum, not `n`".
  <!-- src: language/enums "A value of another type is refused" -->

## Differences

From QB64pe: QB64pe has no `ENUMNAME$` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085 -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:enumname-str_1 -->
```qb64
$EXTENSIONS:ENUM
ENUM Side
    None
    Union
    Rebel
END ENUM

DIM s AS Side
s = Side("rebel")
PRINT ENUMNAME$(s)
s = Side(1)
PRINT "The winner is "; s
END
```

Not run: QB64pe rejects a file with a `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. The conversions it shows are run in verification\v81_e1_enum_values_names and v81_e3_conversion_errors.
<!-- end generated -->

## See also

[`ENUM`](enum.md), [`ENUMVALID`](enumvalid.md), [`$EXTENSIONS`](meta-extensions.md)
