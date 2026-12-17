# ENUM

`ENUM … END ENUM` declares an enum: a type of its own with a fixed set of named members, such as the sides of a
war. It is a language extension of QB64Rust: a file uses it after the line `$EXTENSIONS:ENUM`.

## Syntax

```text
$EXTENSIONS:ENUM
ENUM name
    member
    member = value
END ENUM
```

## Behavior

Each line between `ENUM name` and `END ENUM` holds one member, a name with an optional `=` and value. Blank lines,
comments and metacommands may stand between members, and a colon may separate them as in a `TYPE` block. With
`$EXTENSIONS:_ENUM` the words are `_ENUM` and `END _ENUM`.
<!-- src: language/enums "The ENUM block"; verification\v81_a4_type_one_line -->

A member without `=` has the value 0 when it is the first, and else the value of the member before it plus 1. A
value after `=` is a whole number that fits a `LONG`, made of numbers, operators and the bare names of earlier
members of the block: `High = Low + 16`. No value is rounded.
<!-- src: language/enums "Member values"; verification\v81_e1_enum_values_names -->

Two members have different values, and one of them has the value 0, which a new variable of the enum holds.
<!-- src: language/enums "Every value once, and a member for zero" -->

A member is named by the enum's name, a dot and its own name: `Hue.Red`. Its bare name stays free for the program,
and two enums may have members of one name.
<!-- src: language/enums "Members are named with the enum's name" -->

The enum belongs to the whole program: every file and every procedure may use it, above its block too. Its name
names nothing else of the program, also in a file with the extension off. It is no reserved word and no built-in's
name. A member's name may be any other word, a reserved one too.
<!-- src: language/enums "An enum belongs to the whole program"; language/enums "An enum is not named like a reserved word or a built-in" -->

The enum is a type after `AS` in `DIM`, `REDIM`, `SHARED`, `STATIC`, `COMMON`, a parameter and a `TYPE` member,
and after `RETURNS` in a `FUNCTION` header: `FUNCTION Mix (a AS Hue) RETURNS Hue`. A value takes 4 bytes, and in a record or a file its bytes are a
`LONG`'s.
<!-- src: language/enums "The enum is a type"; verification\v81_e1_enum_values_names; verification\v81_e5_enum_bytes -->

A value of the enum may be assigned to a variable of the enum, passed to a parameter of it, compared with another
value of it by `=`, `<>`, `<`, `>`, `<=` and `>=`, used in a `SELECT CASE`, given to a `CONST`, swapped by `SWAP`,
and used as the index of an array the enum declares. A value of another enum, or a number, is a compile error there,
and so is a value of an enum where a number or a string is expected. `CLNG` gives its number, `Hue(n)` the member of
a number, and `ENUMNAME$` its name.
<!-- src: language/enums "What may be done with an enum value"; language/enums "A value of another type is refused"; language/enums "From an enum value to a number"; language/enums "From a number to an enum value" -->

`PRINT` shows a value as its member's name, as a string prints, so `PRINT c; d` prints `RedGreen`. A value that is
no member prints the enum's name and the number: `Hue(99)`.
<!-- src: language/enums "PRINT shows a member's name"; verification\v81_e5_enum_bytes -->

A `SELECT CASE` over a value of an enum with no `CASE ELSE` names every member in its `CASE`s, as a member, a range
of members or `IS` with a member. Adding a member to the enum then points at each `SELECT CASE` that must handle it.
<!-- src: language/enums "A SELECT CASE over an enum names every member" -->

`FOR EACH c IN Hue` runs its body once for each member, in the block's order.
<!-- src: language/enums "A loop over all members"; verification\v81_e2_for_each -->

An array may be declared by an enum, `DIM cash(Side) AS LONG`, and is then indexed only by values of it. The
dimension runs from the smallest member's value to the largest.
<!-- src: language/enums "An array declared by an enum"; verification\v81_c1_enum_arrays -->

## Errors

These are compile errors:

- `ENUM` in a file with the extension off: "`ENUM` is a language extension of QB64Rust, which this file does not turn
  on: add the line `$EXTENSIONS:ENUM` before its first statement".
  <!-- src: language/enums "ENUM where it is no word of the language" -->
- A block with no `END ENUM`, and a statement inside a block: "expected a member (`name` or `name = value`) or `END
  ENUM`".
  <!-- src: language/enums "The ENUM block" -->
- A member's value that is no whole number, or one past a `LONG`'s range: "the value `7 / 2` is not a whole number;
  a member's value is a `LONG`, and none is rounded".
  <!-- src: language/enums "Member values" -->
- A member's value that divides by zero, or is too large to compute, such as `1 / 0` or `1E20`: "a member's value
  divides by zero", "a member's value is too large".
  <!-- src: language/enums "Member values" -->
- Two members of one value, and an enum with no member of value 0: "the enum `NoZero` needs a member with the value
  0, which a new variable of it holds".
  <!-- src: language/enums "Every value once, and a member for zero" -->
- A constant of an enum with a type suffix, on its `CONST`'s name or where it is used: "a constant of an enum has no
  type suffix: `Default%`".
  <!-- src: language/enums "What may be done with an enum value" -->
- A member the enum does not have: "`Hue.Blue` is no member of the enum `Hue`; its members are Red, Green".
  <!-- src: language/enums "Members are named with the enum's name" -->
- A value of another type: "`3` is a number, where a value of the enum `Hue` is expected; `Hue(3)` gives the member
  of that value".
  <!-- src: language/enums "A value of another type is refused" -->

## Differences

From QB64pe: QB64pe has no `ENUM`, and rejects the line `$EXTENSIONS:ENUM` (`DIVERGENCES-QB64PE.md` D-085).
<!-- src: D-085; verification\v81_a2_enum_block -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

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

## See also

[`$EXTENSIONS`](meta-extensions.md), [`ENUMNAME$`](enumname-str.md), [`ENUMVALID`](enumvalid.md), [`CLNG`](clng.md), [`SELECT CASE`](select-case.md), [`FOR`](for.md), [`TYPE`](type.md), [`DIM`](dim.md)
