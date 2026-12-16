# language/compound-assignment Specification

## Purpose
The statements `+=`, `-=` and `*=` of the language extension `OPASSIGN`: what each stores, how often its
target is evaluated, and which targets are refused. QB64pe has none of them, so every program here is judged
by a reviewed output in `tests\verification\diverged\`.

## Requirements

### Requirement: Compound assignment
In a file where the language extension `OPASSIGN` is on, `target += value`, `target -= value` and
`target *= value` SHALL be statements, with or without `LET` before them. Each SHALL store what
`target = target + (value)` stores, with `-` or `*` in place of `+`: the operation SHALL have the types, the
conversion to the target's type and the run-time errors of that assignment. The two characters of the
operator SHALL stand together with nothing between them.

#### Scenario: A number
- **WHEN** a file with `$EXTENSIONS:OPASSIGN` holds `DIM n AS LONG`, `n = 5`, `n += 2`, `n -= 1`, `n *= 3`
  and `PRINT n`
- **THEN** it prints ` 18`

#### Scenario: The value is one operand
- **WHEN** such a file holds `n = 2`, `n *= 3 + 4` and `PRINT n`
- **THEN** it prints ` 14`

#### Scenario: Text
- **WHEN** such a file holds `s$ = "ab"`, `s$ += "cd"` and `PRINT s$`
- **THEN** it prints `abcd`

#### Scenario: The conversion to the target's type
- **WHEN** such a file holds `DIM k AS INTEGER`, `k = 3`, `k *= 1.5` and `PRINT k`
- **THEN** it prints what `k = k * 1.5` prints in the twin program recorded with `qb64pe.exe`

#### Scenario: With LET
- **WHEN** such a file holds `n = 1`, `LET n += 1` and `PRINT n`
- **THEN** it prints ` 2`

#### Scenario: A type the operation does not have
- **WHEN** such a file holds `s$ -= "a"`
- **THEN** the compile fails at that line with the error `s$ = s$ - "a"` gives

#### Scenario: The characters apart
- **WHEN** such a file holds `n + = 1`
- **THEN** the compile fails at that line

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds `n += 1`
- **THEN** the compile fails at that line with the same error as before this change

### Requirement: The targets of a compound assignment
The target of a compound assignment SHALL be any place a plain assignment stores into: a variable, an array
element, a member of a record, or an item of a list or a map.

#### Scenario: An element, a member and an item
- **WHEN** a file with `$EXTENSIONS:OPASSIGN, COLLECTIONS` adds 1 with `+=` to an array element `a(2)`, a
  record's member `r.count` and a list's item `names[0]`, each holding 4
- **THEN** each holds 5

### Requirement: The target of a compound assignment is evaluated once
The indexes and keys of the target SHALL be evaluated once, before the value. A FUNCTION called in an index
SHALL be called once, and an error an index raises SHALL be raised once.

#### Scenario: A FUNCTION in the index
- **WHEN** a file with `$EXTENSIONS:OPASSIGN` holds a FUNCTION `NextSlot%` that counts its calls and gives
  1, and the line `a(NextSlot%) += 5`
- **THEN** `NextSlot%` has been called once, and `a(1)` has grown by 5

#### Scenario: The index before the value
- **WHEN** such a file holds `a(Mark%(1)) += Mark%(2)`, where `Mark%` prints its argument and gives it back
- **THEN** it prints ` 1` and then ` 2`

#### Scenario: A plain variable as the index
- **WHEN** such a file holds `i = 2`, `a(i) = 4`, `a(i) += i` and `PRINT a(2)`
- **THEN** it prints ` 6`

#### Scenario: The value changes a variable of the index
- **WHEN** such a file holds a FUNCTION `Bump% (x AS INTEGER)` that adds 1 to `x` and gives 10, and the
  lines `i% = 1`, `a(1) = 0: a(2) = 0`, `a(i%) += Bump%(i%)` and `PRINT a(1); a(2); i%`
- **THEN** it prints ` 10  0  2 `: the element was chosen before the value changed `i%`

### Requirement: Where a compound assignment is refused
A compound assignment whose target is the name of the FUNCTION it stands in SHALL be a compile error that
says the long form would call the FUNCTION. A target that a plain assignment refuses SHALL be refused with
that assignment's error.

#### Scenario: A FUNCTION's own name
- **WHEN** a file with `$EXTENSIONS:OPASSIGN` holds `FUNCTION Total&` with the line `Total& += 1`
- **THEN** the compile fails at that line, and the message says to add to a variable and assign it to the
  name

#### Scenario: A FUNCTION's first named result
- **WHEN** a file with `$EXTENSIONS:OPASSIGN, RETURNVALUE` holds
  `FUNCTION Pair () RETURNS (first AS LONG, second AS LONG)` with the lines `first = 1`, `second = 10`,
  `first += 1` and `second += 1`, and `a&, b& = Pair()` and `PRINT a&; b&`
- **THEN** it prints ` 2  11 `: the first result is a variable of the FUNCTION, as the second is

#### Scenario: A constant
- **WHEN** such a file holds `CONST Limit = 5` and `Limit += 1`
- **THEN** the compile fails at that line with the error `Limit = Limit + 1` gives
