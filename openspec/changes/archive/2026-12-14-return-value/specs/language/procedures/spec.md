# Spec Delta: language/procedures

## ADDED Requirements

### Requirement: RETURN with a value in a FUNCTION
In a file where the language extension `RETURNVALUE` is on, `RETURN expression` in a FUNCTION SHALL give the
expression's value as the FUNCTION's result and leave the FUNCTION. The value SHALL be converted as an
assignment to a variable of the result's type converts it. A `RETURN` with nothing after it in a FUNCTION
SHALL be a compile error. `EXIT FUNCTION` and an assignment to the FUNCTION's name SHALL work as before.

#### Scenario: Leaving a loop with the result
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds a FUNCTION `Find%` that runs `FOR i = 1 TO 5`, holds
  `IF i = 3 THEN RETURN i` in the loop and `RETURN 0` after it, and the line `PRINT Find%`
- **THEN** it prints ` 3`

#### Scenario: A name or a number is a value
- **WHEN** such a file holds a FUNCTION with a local variable `row` holding 7 and the line `RETURN row`, and
  another with the line `RETURN 10`
- **THEN** the first gives 7 and the second gives 10

#### Scenario: In a one-line IF
- **WHEN** such a file holds a FUNCTION with the line `IF x > 0 THEN RETURN 1 ELSE RETURN 2`
- **THEN** it gives 1 for a positive `x` and 2 otherwise

#### Scenario: The name and EXIT FUNCTION
- **WHEN** such a file holds `FUNCTION Two%` with the lines `Two% = 2` and `EXIT FUNCTION`, and `PRINT Two%`
- **THEN** it prints ` 2`, as before this change

#### Scenario: A bare RETURN in a FUNCTION
- **WHEN** such a file holds a FUNCTION with the line `RETURN`
- **THEN** the compile fails at that line

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds a FUNCTION with the line `RETURN 5`
- **THEN** the compile fails at that line with the same error as before this change

### Requirement: A FUNCTION header with RETURNS
Where `RETURNVALUE` or `COLLECTIONS` is on, a FUNCTION header MAY end in `RETURNS type` for one result, with
any type a variable may have. Where `RETURNVALUE` is on, it MAY end in
`RETURNS (name AS type, name AS type, …)` for two or more results. The FUNCTION's name SHALL then have no
suffix. `RETURNS` SHALL stay free as a name elsewhere.

#### Scenario: One result
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds `FUNCTION Greeting (n AS STRING) RETURNS STRING` with
  the line `RETURN "Hello, " + n`, and `PRINT Greeting("Ann")`
- **THEN** it prints `Hello, Ann`

#### Scenario: Two results
- **WHEN** such a file holds
  `FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)` with the line
  `RETURN a \ b, a MOD b`, and the lines `q& = 0: r& = 0`, `q&, r& = DivMod(17, 5)` and `PRINT q&; r&`
- **THEN** it prints ` 3  2 `

#### Scenario: A result without a name
- **WHEN** such a file holds `FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (LONG, LONG)`
- **THEN** the compile fails at the header, and the message says each result needs a name

#### Scenario: One result where only COLLECTIONS is on
- **WHEN** a file with `$EXTENSIONS:COLLECTIONS` holds `FUNCTION Twice (n AS LONG) RETURNS LONG` whose body
  is `Twice = n * 2`, and `PRINT Twice(4)`
- **THEN** it prints ` 8`

#### Scenario: A variable named returns
- **WHEN** such a file holds `returns = 1: PRINT returns`
- **THEN** it compiles and prints ` 1`

### Requirement: The results of a FUNCTION are its variables
In a FUNCTION with several results, each result's name SHALL be a variable of the FUNCTION, of the result's
type, that starts at 0, the empty string or the empty value. A FUNCTION that is left by `EXIT FUNCTION`, or
reaches its end, SHALL give what those variables hold. A result's name that is also a parameter's name, and
an assignment to such a FUNCTION's own name, SHALL each be a compile error.

#### Scenario: Results assigned by name
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds
  `FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)` with the lines
  `quotient = a \ b` and `remainder = a MOD b`, and takes its results into `q&` and `r&` for `DivMod(17, 5)`
- **THEN** `q&` holds 3 and `r&` holds 2

#### Scenario: EXIT FUNCTION after one result is set
- **WHEN** such a file holds a `DivMod` whose body is `quotient = 9` and `EXIT FUNCTION`, and takes its
  results into `q&` and `r&`, which held 5 and 6
- **THEN** `q&` holds 9 and `r&` holds 0

#### Scenario: An assignment to the FUNCTION's name
- **WHEN** such a file holds the `DivMod` above with the line `DivMod = 1`
- **THEN** the compile fails at that line

### Requirement: RETURN with several values
In a FUNCTION with several results, `RETURN` SHALL give as many values as the header has results, separated
by commas, each converted to its result's type, and leave the FUNCTION. All values SHALL be evaluated before
any result is set. Another count of values SHALL be a compile error that names both counts.

#### Scenario: Results of different types
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds
  `FUNCTION Parse (s AS STRING) RETURNS (ok AS LONG, word AS STRING)` that returns `-1, UCASE$(s)`, and takes
  the results into `ok&` and `w$` for `Parse("hi")`
- **THEN** `ok&` holds -1 and `w$` holds `HI`

#### Scenario: Too few values
- **WHEN** such a file holds the `DivMod` above with the line `RETURN a \ b`
- **THEN** the compile fails at that line, and the message says `DivMod` returns 2 values, not 1

#### Scenario: Values that use the results
- **WHEN** such a file holds a `DivMod` whose body is `quotient = 1`, `remainder = 2` and
  `RETURN remainder, quotient`
- **THEN** it gives 2 and 1

### Requirement: Taking several results
Where `RETURNVALUE` is on, a statement `target, target, … = call` SHALL call a FUNCTION with several results
and store each result into the target at its place. The first target SHALL be a variable or a member of a
record; a further target MAY also be an array element. The call SHALL be made first; then each target SHALL
be stored, left to right, with the conversion of an assignment.

#### Scenario: A value that goes round
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds
  `FUNCTION Swap (a AS LONG, b AS LONG) RETURNS (first AS LONG, second AS LONG)` with `RETURN b, a`, and the
  lines `m& = 1: n& = 2`, `m&, n& = Swap(m&, n&)` and `PRINT m&; n&`
- **THEN** it prints ` 2  1 `

#### Scenario: A member and an element as targets
- **WHEN** such a file holds `p.x, v&(1) = DivMod(17, 5)`, where `p.x` is a `LONG`
- **THEN** `p.x` holds 3 and `v&(1)` holds 2

### Requirement: Where a call with several results may stand
A FUNCTION with several results SHALL be called only as the right side of a statement that takes its
results. A count of targets other than the count of results SHALL be a compile error that names both counts.
Such a call inside an expression, or as a statement of its own, SHALL be a compile error at the call.

#### Scenario: Too many targets
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` and the `DivMod` above holds `a&, b&, c& = DivMod(17, 5)`
- **THEN** the compile fails at that line, and the message says `DivMod` returns 2 values, not 3

#### Scenario: Inside an expression
- **WHEN** such a file holds `PRINT DivMod(17, 5)` or `t& = DivMod(17, 5) + 1`
- **THEN** the compile fails at the call

### Requirement: RETURN leaves a SUB
Where `RETURNVALUE` is on, a `RETURN` with nothing after it in a SUB SHALL leave the SUB. `RETURN` with a
value in a SUB SHALL be a compile error that says a SUB returns none. `EXIT SUB` SHALL work as before.

#### Scenario: Leaving a SUB
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds a SUB with `PRINT "a"`, `RETURN` and `PRINT "b"`, and
  calls it
- **THEN** it prints `a` only, and no error is raised

#### Scenario: EXIT SUB
- **WHEN** such a file holds a SUB with `PRINT "a"`, `EXIT SUB` and `PRINT "b"`, and calls it
- **THEN** it prints `a` only

#### Scenario: A value in a SUB
- **WHEN** such a file holds a SUB with the line `RETURN 5`
- **THEN** the compile fails at that line

### Requirement: GOSUB is off where RETURNVALUE is on
Where `RETURNVALUE` is on, each of these SHALL be a compile error whose message says to write a SUB and call
it: `GOSUB`; `ON … GOSUB`; `RETURN` in the main module, bare or with a label or a line number; and the
`GOSUB label` form of `ON TIMER`, `ON KEY` and `ON STRIG`. Those three statements SHALL take a SUB's name
as before. `GOTO` and `ON … GOTO` SHALL work as before.

#### Scenario: A GOSUB in the main module
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds `GOSUB work`, `END`, the label `work:`, `PRINT "w"`
  and `RETURN`
- **THEN** the compile fails at the `GOSUB` line

#### Scenario: A GOSUB in a SUB
- **WHEN** such a file holds a SUB with the line `GOSUB lab`
- **THEN** the compile fails at that line

#### Scenario: A timer with a label
- **WHEN** such a file holds `ON TIMER(2) GOSUB tick`
- **THEN** the compile fails at that line

#### Scenario: A timer with a SUB
- **WHEN** such a file holds `SUB Tick` and `ON TIMER(2) Tick`
- **THEN** it compiles, and the timer runs `Tick` as before this change

#### Scenario: GOTO
- **WHEN** such a file holds `GOTO done`, `PRINT "skipped"` and the label `done:`
- **THEN** it compiles and prints nothing

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds a SUB with `GOSUB lab`, `PRINT "done"`, `EXIT SUB`, the
  label `lab:`, `PRINT "lab"` and `RETURN`
- **THEN** it prints `lab` and then `done`, as before this change
