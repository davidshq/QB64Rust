# Spec Delta: language/arrays-and-types

## ADDED Requirements

### Requirement: A DIM item with a value
Where the language extension `DIMINIT` is on, a `DIM` item that declares a scalar MAY end with `=` and an
expression: `DIM n AS type = value`, `DIM n% = value`, `DIM AS type n = value`. The item SHALL declare the
variable as it would without the value, then assign the value as `n = value` on that line would, with the
same conversions and errors. This SHALL hold for `DIM SHARED` at module level and for every type such an
assignment accepts.

#### Scenario: A number
- **WHEN** a file with `$EXTENSIONS:DIMINIT` holds `DIM n AS LONG = 5: PRINT n`
- **THEN** it prints ` 5 `

#### Scenario: A conversion on assignment
- **WHEN** such a file holds `DIM i AS INTEGER = 2.7: PRINT i`
- **THEN** it prints ` 3 `, as `i = 2.7` would

#### Scenario: A run-time error in the value
- **WHEN** such a file holds `DIM a(10) AS LONG` and `ON ERROR GOTO h`, then `DIM v AS LONG = a(11)` on a
  numbered line, with a handler `h` that prints `ERR` and `ERL` and resumes next
- **THEN** it prints error 9 and the number of the `DIM`'s line, as `v = a(11)` on that line would

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds `DIM n AS LONG = 5`
- **THEN** the compile fails at that line with the same error as before this change

### Requirement: When and in which order DIM values are assigned
A `DIM` value SHALL be assigned each time its statement runs. The items of one statement SHALL be declared
and assigned one after the other, from left to right, so that a value may use a variable declared to its
left.

#### Scenario: A value that uses a variable to its left
- **WHEN** a file with `$EXTENSIONS:DIMINIT` holds `DIM a AS LONG = 1, b AS LONG = a + 1: PRINT a; b`
- **THEN** it prints ` 1  2 `

#### Scenario: The leading AS form
- **WHEN** such a file holds `DIM AS STRING s = "x", t = s + "y": PRINT t`
- **THEN** it prints `xy`

#### Scenario: Assigned again each time the line runs
- **WHEN** such a file holds `FOR k = 1 TO 2: DIM c AS LONG = 10: c = c + k: PRINT c;: NEXT`
- **THEN** it prints ` 11  12 `

### Requirement: Where a DIM value is refused
In a file where `DIMINIT` is on, these SHALL be compile errors at the value, each with a message that says
why: a value on an array item (`DIM a(3) AS LONG = 0`); a value on an item with no `AS` clause and no type
suffix (`DIM n = 5`), whose message says to write its type; and a value in a `STATIC`, `REDIM`, `COMMON` or
`SHARED` statement.

#### Scenario: An array
- **WHEN** a file with `$EXTENSIONS:DIMINIT` holds `DIM a(3) AS LONG = 0`
- **THEN** the compile fails at the value with an error that says an array cannot be given a value there

#### Scenario: No type written
- **WHEN** such a file holds `DIM n = 5`
- **THEN** the compile fails at the value with an error that says to write the type of `n`

#### Scenario: STATIC
- **WHEN** such a file holds a SUB with `STATIC calls AS LONG = 0`
- **THEN** the compile fails at the value with an error that names `STATIC`
