# Spec Delta: language/collections

## RENAMED Requirements

- FROM: `### Requirement: A FUNCTION's result written with AS`
- TO: `### Requirement: A FUNCTION's result written with RETURNS`

## MODIFIED Requirements

### Requirement: A FUNCTION's result written with RETURNS
In a file with `COLLECTIONS` on, a FUNCTION header SHALL take `RETURNS type` after its parameter list, with
any type a variable may have: a number, a `STRING`, a `TYPE`, an `ENUM`, a list or a map. The name SHALL then
have no suffix. Inside the FUNCTION its name SHALL be the result's variable. The caller SHALL get a value
of its own. `AS type` after the parameter list SHALL be a compile error that says to write `RETURNS`.

#### Scenario: A FUNCTION that returns a list
- **WHEN** a program defines `FUNCTION Pair (a AS STRING, b AS STRING) RETURNS LIST OF STRING` whose body is
  `Pair.Add a` and `Pair.Add b`, and holds `names = Pair("x", "y")` and `PRINT names.Count; names[1]`
- **THEN** it prints ` 2 y`

#### Scenario: A FUNCTION that returns a record
- **WHEN** `TYPE Pt` has `x AS LONG` and `y AS LONG`, a program defines `FUNCTION Origin RETURNS Pt` whose
  body is `Origin.x = 3`, and holds `p = Origin` and `PRINT p.x; p.y`
- **THEN** it prints ` 3  0`

#### Scenario: A FUNCTION that returns a number
- **WHEN** a program defines `FUNCTION Twice (n AS LONG) RETURNS LONG` whose body is `Twice = n * 2`, and
  holds `PRINT Twice(4)`
- **THEN** it prints ` 8`

#### Scenario: A suffix and RETURNS
- **WHEN** a line is `FUNCTION Twice& (n AS LONG) RETURNS LONG`
- **THEN** the compile fails at that line with an error that says to write the suffix or `RETURNS`, not both

#### Scenario: A suffix and AS
- **WHEN** a line is `FUNCTION Twice& (n AS LONG) AS LONG`
- **THEN** the compile fails at that line

#### Scenario: The old form
- **WHEN** a file with `COLLECTIONS` on holds `FUNCTION Twice (n AS LONG) AS LONG`
- **THEN** the compile fails at that line, and the message says to write `RETURNS LONG`

#### Scenario: With the feature off
- **WHEN** a file with no `$EXTENSIONS` line holds `FUNCTION Twice (n AS LONG) AS LONG` or
  `FUNCTION Twice (n AS LONG) RETURNS LONG`
- **THEN** the compile fails at `AS` or at `RETURNS`, as before this change

#### Scenario: The result is new on each call
- **WHEN** `Pair` is called twice
- **THEN** each call's result holds two items
