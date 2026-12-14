# Spec Delta: language/control-flow

## ADDED Requirements

### Requirement: A FOR line that declares its counter
In a file where the language extension `DIMINIT` is on, a `FOR` line MAY declare its counter:
`FOR name AS type = start TO end [STEP step]`. The type SHALL be one a `FOR` counter may have (requirement
"FOR loops"), and the name SHALL carry no type suffix, dot or indexes. The loop SHALL run as `FOR name = start TO end` runs
with a scalar variable of that type, and SHALL count as a declaration under `OPTION _EXPLICIT`. `NEXT name`
SHALL close it.

#### Scenario: A loop
- **WHEN** a file with `$EXTENSIONS:DIMINIT` holds `FOR i AS INTEGER = 1 TO 3: PRINT i;: NEXT i`
- **THEN** it prints ` 1  2  3 `

#### Scenario: Under OPTION _EXPLICIT
- **WHEN** such a file holds `OPTION _EXPLICIT` and then `FOR i AS LONG = 1 TO 2: PRINT i;: NEXT`
- **THEN** it compiles and prints ` 1  2 `

#### Scenario: A counter of a type a FOR counter cannot have
- **WHEN** such a file holds `FOR s AS STRING = 1 TO 2: NEXT`
- **THEN** the compile fails at the type

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds `FOR i AS INTEGER = 1 TO 3: NEXT`
- **THEN** the compile fails at that line with the same error as before this change

### Requirement: The scope of a declared FOR counter
A counter declared in a `FOR` line SHALL be known only from that line to the `NEXT` that closes its loop.
Each such loop SHALL have a variable of its own, so two loops of one procedure MAY declare the same name,
with any type. A use or a `DIM` of the name outside the loop, in the same procedure (or at module level for a
loop there), SHALL be a compile error that names the line of the `FOR` that declared it. So SHALL a `SHARED`
of the name in a SUB or FUNCTION, where the loop is at module level.

#### Scenario: Two loops with the same name
- **WHEN** a file with `$EXTENSIONS:DIMINIT` holds `FOR i AS INTEGER = 1 TO 2: PRINT i;: NEXT` and then
  `FOR i AS DOUBLE = 0.5 TO 1: PRINT i;: NEXT`
- **THEN** it prints ` 1  2  .5  1 `

#### Scenario: Read after the loop
- **WHEN** such a file holds `FOR i AS INTEGER = 1 TO 3: NEXT` on line 2 and `PRINT i` on line 3
- **THEN** the compile fails at line 3 with an error that says `i` is known only inside the loop of line 2

#### Scenario: Loops in two procedures
- **WHEN** such a file holds a loop `FOR i AS INTEGER = 1 TO 2` at module level that calls a SUB, and the SUB
  holds its own `FOR i AS INTEGER = 1 TO 3` and prints `i`
- **THEN** it compiles, and the SUB's loop does not change the module's counter

#### Scenario: SHARED of a module-level counter
- **WHEN** such a file holds `FOR i AS INTEGER = 1 TO 2: NEXT` at module level on line 2, and a SUB holds
  `SHARED i AS INTEGER`
- **THEN** the compile fails at the `SHARED` line with an error that says `i` is known only inside the loop of
  line 2

### Requirement: Names a declared FOR counter cannot take
A `FOR` line SHALL NOT declare a name that is already a variable, a parameter or a constant where the loop
stands. This includes a `SHARED` variable and the counter of a loop around it. The counter is declared after
its start, end and step are read, so its name in one of them is a variable already there. Such a line SHALL be
a compile error at the `FOR` line.

#### Scenario: The name of a variable already there
- **WHEN** a file with `$EXTENSIONS:DIMINIT` holds `DIM i AS LONG` and then `FOR i AS INTEGER = 1 TO 3: NEXT`
- **THEN** the compile fails at the `FOR` line with an error that says `i` is already a variable

#### Scenario: The same name in a nested loop
- **WHEN** such a file holds `FOR i AS INTEGER = 1 TO 2: FOR i AS INTEGER = 1 TO 2: NEXT: NEXT`
- **THEN** the compile fails at the second `FOR`

#### Scenario: The name in its own limit
- **WHEN** such a file holds `FOR m AS LONG = 1 TO m: NEXT`
- **THEN** the compile fails at the `FOR` line with an error that says `m` is already a variable
