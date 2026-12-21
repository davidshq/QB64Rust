# language/string-interpolation Specification

## Purpose
The interpolated string of the language extension `INTERPOLATION`: a string literal marked with `$` whose
braces hold expressions, how each value becomes text, and what is refused. QB64pe has no such string, so
every program here is judged by a reviewed output in `tests\verification\diverged\`.

## Requirements

### Requirement: An interpolated string
In a file where the language extension `INTERPOLATION` is on, a `$` that belongs to no name and stands
directly before a string literal's opening quote SHALL make it an interpolated string: an expression of type
`STRING`. Its value SHALL be its text, with each `{expression}` replaced by the text of that expression's
value. The expressions SHALL be evaluated left to right, each time the string is evaluated. It SHALL stand
wherever a `STRING` expression stands.

#### Scenario: A string value
- **WHEN** a file with `$EXTENSIONS:INTERPOLATION` holds `n$ = "Ann"` and `PRINT $"Hello, {n$}!"`
- **THEN** it prints `Hello, Ann!`

#### Scenario: Several expressions
- **WHEN** such a file holds `a$ = "x"`, `b$ = "y"` and `PRINT $"{a$}-{b$}-{a$}"`
- **THEN** it prints `x-y-x`

#### Scenario: A call and an operator
- **WHEN** such a file holds `s$ = "hello"` and `PRINT $"{UCASE$(LEFT$(s$, 1))}{MID$(s$, 2)} has {LEN(s$) + 1}"`
- **THEN** it prints `Hello has 6`

#### Scenario: A string literal in the braces
- **WHEN** such a file holds `PRINT $"[{STRING$(3, "*")}]"`
- **THEN** it prints `[***]`

#### Scenario: No braces
- **WHEN** such a file holds `PRINT $"plain"; LEN($"")`
- **THEN** it prints `plain 0`

#### Scenario: As an argument and beside +
- **WHEN** such a file holds `n = 2`, `t$ = "a" + $"b{n}" + "c"` and `PRINT t$; LEN($"{n}{n}")`
- **THEN** it prints `ab2c 2`

#### Scenario: Left to right
- **WHEN** such a file holds a FUNCTION `Mark$` that prints its argument and gives it back, and
  `t$ = $"{Mark$("1")}{Mark$("2")}"`
- **THEN** it prints `1` and then `2`

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds `PRINT $"n is {n}"`
- **THEN** the compile fails at that line with the same error as before this change

#### Scenario: An argument of a built-in statement
- **WHEN** such a file holds `n = 2` and `_PRINTSTRING (1, 1), $"n is {n}"`
- **THEN** it compiles, and the text `n is 2` stands at the top left of the screen

### Requirement: An interpolated string is a value
The text of each string in braces SHALL be taken where it stands, so a later pair of braces that changes the
variable SHALL NOT change the text already taken. This SHALL hold for a variable, an element, a member and a
built-in function that gives its argument back. An interpolated string SHALL be a value, never a variable: one
pair of braces around a variable, `$"{s$}"`, SHALL be passed to a SUB or FUNCTION as a copy, and SHALL be no
`BYREF` argument. A plain join with `+` SHALL keep QB64pe's order: in `s$ + Change$()`, `s$` is read after
`Change$` runs.

#### Scenario: A later pair of braces changes the variable
- **WHEN** such a file holds `DIM SHARED s AS STRING`, a FUNCTION `Bang$` that sets `s` to `"B"` and gives `"!"`,
  and the lines `s = "A"` and `PRINT $"{s}{Bang$}"`
- **THEN** it prints `A!`

#### Scenario: Passed to a SUB
- **WHEN** such a file holds a SUB `Change (x AS STRING)` that sets `x` to `"changed"`, and the lines
  `t$ = "keep"`, `Change $"{t$}"` and `PRINT t$`
- **THEN** it prints `keep`

#### Scenario: No BYREF argument
- **WHEN** a file with `$EXTENSIONS:PARAMS, INTERPOLATION` holds a SUB `Mark (BYREF x AS STRING)` and the line
  `Mark BYREF $"{s$}"`
- **THEN** the compile fails at that line with the error that a `BYREF` argument is a variable, an element, a
  member or a whole array

### Requirement: The text of a value in an interpolated string
A `STRING` value SHALL stand as it is. A value of a numeric type SHALL stand as `_TOSTR$` with one argument
gives it: no blank before it, and `-` before a negative number. A value of an enum, where `ENUM` is on too, SHALL
stand as `PRINT` writes it (spec `language/enums`): its member's name (Q19 of the language specification; user,
2026-12-18). A value of any other type SHALL be a compile error at its braces.

#### Scenario: A number
- **WHEN** a file with `$EXTENSIONS:INTERPOLATION` holds `n = 5` and `PRINT $"{n} items"`
- **THEN** it prints `5 items`

#### Scenario: A negative number
- **WHEN** such a file holds `n = -5` and `PRINT $"[{n}]"`
- **THEN** it prints `[-5]`

#### Scenario: Every numeric type
- **WHEN** such a file holds a variable of each numeric type and prints `$"{v}"` and `_TOSTR$(v)` for each
- **THEN** the two texts are the same for each

#### Scenario: A _FLOAT that holds a DOUBLE value
- **WHEN** such a file holds `DIM f AS _FLOAT`, `f = 0.1##: PRINT $"{f}"` and `f = 0.1#: PRINT $"{f}"`
- **THEN** it prints `0.1` and then `0.1000000000000000056`, as `_TOSTR$(f)` gives them

#### Scenario: A record
- **WHEN** such a file holds a variable `p` of a user type and `PRINT $"{p}"`
- **THEN** the compile fails at `p`

#### Scenario: An enum's value
- **WHEN** a file with `$EXTENSIONS:INTERPOLATION, ENUM` holds `ENUM Hue` with `Red` and `Blue`, `h = Hue.Blue` and
  `PRINT $"{h} after {Hue.Red}"`
- **THEN** it prints `Blue after Red` (`verification\v95_d1_interp_enum`)

### Requirement: Braces and quotes in an interpolated string
In the text of an interpolated string, `{{` SHALL give `{`, `}}` SHALL give `}`, and `""` SHALL give one
quote. A backslash SHALL be plain text. An empty `{}`, a `{`
with no `}` before the end of the string, and a `}` that closes nothing SHALL each be a compile error at
that brace. An error in an expression SHALL be reported at the expression's own place in the line.

#### Scenario: Doubled braces
- **WHEN** a file with `$EXTENSIONS:INTERPOLATION` holds `n = 1` and `PRINT $"{{{n}}} and {{n}}"`
- **THEN** it prints `{1} and {n}`

#### Scenario: A quote
- **WHEN** such a file holds `n$ = "hi"` and `PRINT $"He said ""{n$}"" at C:\games"`
- **THEN** it prints `He said "hi" at C:\games`

#### Scenario: Empty braces
- **WHEN** such a file holds `PRINT $"a{}b"`
- **THEN** the compile fails at the `{`

#### Scenario: A brace that is not closed
- **WHEN** such a file holds `PRINT $"a{n b"`
- **THEN** the compile fails, and the message says the `{` is not closed

#### Scenario: A closing brace alone
- **WHEN** such a file holds `PRINT $"a}b"`
- **THEN** the compile fails at the `}`, and the message says to write `}}` for a brace

#### Scenario: An error inside the braces
- **WHEN** such a file holds `PRINT $"total: {1 + }"` with the `{` in column 16
- **THEN** the compile fails, and the error's column is inside the braces

### Requirement: What is not an interpolated string
A string literal with no `$` before it SHALL keep its braces as text, with the extension on or off. A `$`
that ends a name SHALL belong to the name: a string literal after it SHALL be a plain one. The text of a
`DATA` line and of a comment SHALL be read as before.

#### Scenario: A plain string
- **WHEN** a file with `$EXTENSIONS:INTERPOLATION` holds `n = 5` and `PRINT "{n}"`
- **THEN** it prints `{n}`

#### Scenario: A name before the quote
- **WHEN** such a file holds `a$ = "x"` and `PRINT a$; "{y}"`, and another holds `PRINT a$"{y}"`
- **THEN** the first prints `x{y}`, and the second does what it did before this change

#### Scenario: A DATA line
- **WHEN** a file, with the extension on or off, holds `DATA $"a{b}"`, `READ s$` and `PRINT s$`
- **THEN** it prints what it printed before this change
