# Spec Delta: language/string-interpolation

## Purpose
The interpolated string of the language extension `INTERPOLATION`: a string literal marked with `$` whose
braces hold expressions, how each value becomes text, and what is refused. QB64pe has no such string, so
every program here is judged by a reviewed output in `tests\verification\diverged\`.

## ADDED Requirements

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

### Requirement: The text of a value in an interpolated string
A `STRING` value SHALL stand as it is. A value of a numeric type SHALL stand as `_TOSTR$` with one argument
gives it: no blank before it, and `-` before a negative number. A value of any other type SHALL be a compile
error at its braces.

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
