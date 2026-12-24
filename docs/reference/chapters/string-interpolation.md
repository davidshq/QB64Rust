# String interpolation

`$"{n} items"` is a string with a value in it: with 5 in `n` it is `5 items`. Each pair of braces holds an
expression, and its value stands there in the text. This string is a language extension, `INTERPOLATION`: a file
turns it on with `$EXTENSIONS:INTERPOLATION`, and the edition `next` turns it on
([Language extensions](extensions.md)).

The pages of this area: [_TOSTR$](../entries/_tostr-str.md), [STR$](../entries/str-str.md),
[$EXTENSIONS](../entries/meta-extensions.md).

## The string

```text
$"text {expression} text"
```

The `$` stands directly before the quote and belongs to no name. The string is an expression of type `STRING`,
and stands wherever a string does: in `PRINT`, as an argument, joined to another string with `+`. Its
expressions are evaluated left to right, each time the string is evaluated.
<!-- src: language/string-interpolation "An interpolated string" -->

```qb64
$EXTENSIONS:INTERPOLATION
name$ = "Ann"
n = 5
PRINT $"{name$} has {n} items"
PRINT $"{UCASE$(name$)} has {n + 1} next week"
```

prints `Ann has 5 items` and `ANN has 6 next week`.
<!-- src: language/string-interpolation "An interpolated string"; language/string-interpolation "The text of a value in an interpolated string" -->

The text of each value is taken where it stands. If a FUNCTION in a later pair of braces changes a variable that
an earlier pair showed, the earlier text stays: with `s = "A"`, `$"{s}{Bang$}"` is `A!` even when `Bang$` sets
`s` to `"B"`. A plain `s + Bang$` reads `s` after the call, as in QB64pe, and gives `B!`. The string is a value,
never a variable: `Change $"{t$}"` passes a copy, so the SUB cannot change `t$`, and `BYREF $"{t$}"` is an error.
<!-- src: language/string-interpolation "An interpolated string is a value"; verification\v95_c1_interp_copies; verification\v95_c2_join_order; tests\frontend\interpolation_byref_errors.bas -->

A string with no `$` keeps its braces: `"{n}"` is those three characters, with the extension on too. A `$` that
ends a name is the name's: in `PRINT a$"x"` the string is a plain one.
<!-- src: language/string-interpolation "What is not an interpolated string" -->

## The text of a value

A string value stands as it is. A number stands as `_TOSTR$` gives it, with no blank before it:

| Value | In `$"{v}"` | `STR$(v)` | `PRINT v` |
|---|---|---|---|
| `5` | `5` | ` 5` | ` 5 ` |
| `-5` | `-5` | `-5` | `-5 ` |
| `0.5` | `0.5` | ` .5` | ` .5 ` |
| `1D-08` (a `DOUBLE`) | `1D-08` | ` .00000001` | ` .00000001 ` |
<!-- src: language/string-interpolation "The text of a value in an interpolated string"; verification\v20_c_string_edges -->

So `$"has {n} items"` has one blank on each side of the number, where `"has " + STR$(n) + " items"` has two
before it.
<!-- src: language/string-interpolation "The text of a value in an interpolated string"; tests\frontend\interpolation_check.bas -->

A `_FLOAT` shows all its digits, as with `_TOSTR$`. A `_FLOAT` set from a `DOUBLE` value shows that value's
digits: `f = 0.1##` gives `0.1`, but `f = 0.1#` gives `0.1000000000000000056`.
<!-- src: language/string-interpolation "The text of a value in an interpolated string" -->

An [enum](enums.md)'s value stands as `PRINT` writes it, its member's name: with `h` set to `Hue.Blue`,
`$"{h} after {Hue.Red}"` is `Blue after Red`. `CLNG(h)` in the braces gives its number.
<!-- src: language/string-interpolation "The text of a value in an interpolated string"; verification\v95_d1_interp_enum -->

There is no format in the braces yet. To set the digits, write `{_TOSTR$(price, 4)}`; to lay out a line, use
[`PRINT USING`](print-using.md).
<!-- src: tests\frontend\interpolation_syntax_errors.bas -->

## Braces and quotes

In the text, `{{` gives `{`, `}}` gives `}` and `""` gives one quote. A backslash is plain text, so a path is
written as it is:

```qb64
$EXTENSIONS:INTERPOLATION
f$ = "save.dat"
PRINT $"{{x}} is ""{f$}"" in C:\games"
```

prints `{x} is "save.dat" in C:\games`.
<!-- src: language/string-interpolation "Braces and quotes in an interpolated string" -->

A string literal may stand in the braces: `$"[{STRING$(3, "*")}]"` is `[***]`.
<!-- src: language/string-interpolation "An interpolated string" -->

## Errors

These are compile errors at their place in the line:

- Empty braces, `$"a{}b"`.
  <!-- src: language/string-interpolation "Braces and quotes in an interpolated string" -->
- A `{` with no `}` before the end of the string: "this `{` is not closed".
  <!-- src: language/string-interpolation "Braces and quotes in an interpolated string" -->
- A `}` alone in the text: the message says to write `}}`.
  <!-- src: language/string-interpolation "Braces and quotes in an interpolated string" -->
- A `:` or a `,` after the expression (`{x:0.00}`, `{name$,10}`): a format or a width is not available yet.
  <!-- src: tests\frontend\interpolation_syntax_errors.bas -->
- A string the line end cuts: "the interpolated string is not closed".
  <!-- src: tests\frontend\interpolation_syntax_errors.bas -->
- An error in the expression, at the expression's own column: `$"{1 + "x"}"` is "cannot mix strings and
  numbers".
  <!-- src: language/string-interpolation "Braces and quotes in an interpolated string" -->
- A value that is no number, no string and no enum's value, with the error of a value of its kind: a record, a
  list, a map.
  <!-- src: language/string-interpolation "The text of a value in an interpolated string"; tests\frontend\interpolation_errors.bas -->
- An interpolated string as a `CONST`'s value.
  <!-- src: tests\frontend\interpolation_errors.bas -->
- Any interpolated string in a file where `INTERPOLATION` is off: the error a `$` that belongs to no name was
  before the extension, "expected an expression".
  <!-- src: language/string-interpolation "An interpolated string" -->

## Differences

QB64pe has no interpolated string. A file with `INTERPOLATION` on is no QB64pe program
([Language extensions](extensions.md)).
<!-- src: D-085 -->
