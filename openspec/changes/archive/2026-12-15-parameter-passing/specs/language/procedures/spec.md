# Spec Delta: language/procedures

## ADDED Requirements

### Requirement: Arguments are copies where PARAMS is on
A SUB or FUNCTION defined in a file where the language extension `PARAMS` is on SHALL get a copy of each
argument whose parameter is written without `BYREF`. The argument SHALL be converted as for an assignment to
the parameter's type. A store into the parameter SHALL change no variable of the caller. This SHALL hold for
a parameter of every type: a number, a `STRING`, an array, a user type, a list and a map.

#### Scenario: A number
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Bump (x AS LONG)` with `x = x + 1: PRINT x`, and the
  lines `n& = 1`, `Bump n&` and `PRINT n&`
- **THEN** it prints ` 2` and then ` 1`

#### Scenario: A string
- **WHEN** such a file holds `SUB Shout (s AS STRING)` with `s = UCASE$(s): PRINT s`, and the lines
  `t$ = "hi"`, `Shout t$` and `PRINT t$`
- **THEN** it prints `HI` and then `hi`

#### Scenario: An array
- **WHEN** such a file holds `SUB Clear (a() AS LONG)` with `a(1) = 0: PRINT a(1)`, an array `v&()` with 7
  in `v&(1)`, and the lines `Clear v&()` and `PRINT v&(1)`
- **THEN** it prints ` 0` and then ` 7`

#### Scenario: A record
- **WHEN** such a file holds a `TYPE Point` with a member `x AS LONG`, `SUB Move (p AS Point)` with
  `p.x = p.x + 1`, a variable `q` with 3 in `q.x`, and the lines `Move q` and `PRINT q.x`
- **THEN** it prints ` 3`

#### Scenario: A list
- **WHEN** such a file, with `COLLECTIONS` on too, holds `SUB Fill (l AS LIST OF LONG)` with `l.Add 7`, and
  the lines `Fill nums` and `PRINT nums.Count`
- **THEN** it prints ` 0`

#### Scenario: A FUNCTION
- **WHEN** such a file holds `FUNCTION Depth% (n AS INTEGER)` that gives 0 for `n = 0` and otherwise
  subtracts 1 from `n` and gives `1 + Depth%(n)`, and the lines `k% = 3`, `PRINT Depth%(k%)` and `PRINT k%`
- **THEN** it prints ` 3` and then ` 3`

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds the `Bump` above and the lines `n& = 1`, `Bump n&` and
  `PRINT n&`
- **THEN** it prints ` 2` and then ` 2`, as before this change

### Requirement: What copied arguments stand in place of
For a procedure defined where `PARAMS` is on, "Arguments are copies where PARAMS is on" SHALL stand in place
of "Argument passing", of the sharing in "Array parameters" and "User-type parameters", and of
`language/collections`, "A collection as an argument". A procedure of a `DECLARE LIBRARY` block and a
built-in statement or function SHALL take their arguments as before.

#### Scenario: A built-in statement
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `a = 1: b = 2`, `SWAP a, b` and `PRINT a; b`
- **THEN** it prints ` 2  1 `, as before this change

### Requirement: The copy is made at every call
The copy of an argument SHALL be made at every call, also where the procedure's body stores nothing into the
parameter. A change made to the caller's value during the call SHALL not show in the parameter.

#### Scenario: The caller's value changed during the call
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `DIM SHARED g(1 TO 3) AS LONG` with 1 in `g(1)`,
  `SUB Look (a() AS LONG)` that stores 9 into `g(1)` and then prints `a(1)`, and the line `Look g()`
- **THEN** it prints ` 1`: the parameter is a copy taken at the call

### Requirement: BYREF parameters and arguments
Where `PARAMS` is on, a parameter of a SUB or FUNCTION MAY be written `BYREF name[suffix][()] [AS type]`. A
call SHALL then write `BYREF` before that argument, and the procedure SHALL work on the caller's variable:
a store into the parameter changes it. `BYVAL` in the header of a BASIC procedure SHALL stay a compile
error.

#### Scenario: A number
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Bump (BYREF x AS LONG)` with `x = x + 1`, and the
  lines `n& = 1`, `Bump BYREF n&` and `PRINT n&`
- **THEN** it prints ` 2`

#### Scenario: An array filled by a SUB
- **WHEN** such a file holds `SUB Fill (BYREF a() AS LONG)` that stores 7 into `a(1)`, and the lines
  `Fill BYREF v&()` and `PRINT v&(1)`
- **THEN** it prints ` 7`

#### Scenario: A record and a list
- **WHEN** such a file, with `COLLECTIONS` on too, passes a record `q` to `SUB Move (BYREF p AS Point)` and
  a list `nums` to `SUB Grow (BYREF l AS LIST OF LONG)`, each with `BYREF` at the call
- **THEN** `q.x` is 1 higher and `nums.Count` is 1 higher afterwards

#### Scenario: In a FUNCTION, with parentheses
- **WHEN** such a file holds `FUNCTION Take% (BYREF left AS LONG)` that subtracts 1 from `left` and gives 1,
  and the lines `n& = 5`, `t% = Take%(BYREF n&)` and `PRINT n&`
- **THEN** it prints ` 4`

#### Scenario: Beside copies
- **WHEN** such a file holds `SUB Both (a AS LONG, BYREF b AS LONG)` that adds 1 to each, called as
  `Both m&, BYREF n&` with 1 in each variable
- **THEN** `m&` holds 1 and `n&` holds 2

#### Scenario: BYVAL in a BASIC header
- **WHEN** such a file holds `SUB Bump (BYVAL x AS LONG)`
- **THEN** the compile fails at that line

#### Scenario: With the extension off
- **WHEN** a file with no `$EXTENSIONS` line holds `SUB Bump (BYREF x AS LONG)`
- **THEN** the compile fails at that line with the same error as before this change

### Requirement: What a BYREF argument may be
A `BYREF` argument SHALL be a variable, an array element, a member of a record, or a whole array written
with `()`, of the parameter's type. Any other argument SHALL be a compile error at the argument: a number or
another expression, and a variable of another type, whose message SHALL name both types.

#### Scenario: An element and a member
- **WHEN** a file with `$EXTENSIONS:PARAMS` and `SUB Bump (BYREF x AS LONG)` that adds 1 to `x` holds
  `Bump BYREF v&(2)` and `Bump BYREF q.x`, where `q.x` is a `LONG`
- **THEN** each is 1 higher afterwards

#### Scenario: A number as the argument
- **WHEN** such a file holds `Bump BYREF 5`
- **THEN** the compile fails at the argument

#### Scenario: A variable of another type
- **WHEN** such a file holds `Bump BYREF k%`, where `k%` is an `INTEGER`
- **THEN** the compile fails at the argument, and the message names `INTEGER` and `LONG`

### Requirement: A fixed-length string as a BYREF argument
A `STRING * n` variable, element or member SHALL be accepted as the `BYREF` argument of a `STRING` parameter,
one written `STRING * n` included, which is a `STRING`. The procedure's stores SHALL reach it cut and padded,
as without the mark (`verification\v21_c_fixed_args`).

#### Scenario: A fixed-length string
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Five (BYREF s AS STRING * 5)` that stores
  `"12345678"` in `s`, and the line `Five BYREF fx`, where `fx` is a `STRING * 5`
- **THEN** `fx` is `12345` afterwards

### Requirement: The header and the call agree on BYREF
Where `PARAMS` is on, an argument without `BYREF` for a parameter that has it SHALL be a compile error at
the argument that names the parameter. An argument with `BYREF` for a parameter that has none SHALL be a
compile error at the marker.

#### Scenario: The marker missing at the call
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `SUB Bump (BYREF x AS LONG)` and the line `Bump n&`
- **THEN** the compile fails at `n&`, and the message says the parameter `x` is `BYREF` and how to write
  the call

#### Scenario: The marker where the parameter has none
- **WHEN** such a file holds `SUB Show (x AS LONG)` and the line `Show BYREF n&`
- **THEN** the compile fails at `BYREF`

### Requirement: Procedures and calls in files with different settings
How a procedure takes its arguments SHALL be decided by the file that defines it. A file where `PARAMS` is
on SHALL write `BYREF` at a call exactly where the procedure's header has it, also for a procedure of
another file. A procedure defined in a file where `PARAMS` is off has no `BYREF` parameter, and SHALL take
its arguments as before from every caller.

#### Scenario: An old procedure called from a new file
- **WHEN** a module file with `PARAMS` off exports `SUB Bump (x AS LONG)` that adds 1 to `x`, and a file
  with `PARAMS` on imports it and holds `n& = 1`, `Bump n&` and `PRINT n&`
- **THEN** it prints ` 2`: the procedure's own file decides

### Requirement: A call from a file where PARAMS is off
A file where `PARAMS` is off SHALL call a procedure with a `BYREF` parameter with a plain argument, which
SHALL be a variable, an element, a member or a whole array written with `()`, of the parameter's type. Any
other argument SHALL be the compile error of "What a BYREF argument may be". Its arguments for the
procedure's other parameters SHALL be copies.

#### Scenario: A new procedure called from an old file
- **WHEN** a module file with `PARAMS` on exports `SUB Bump (BYREF x AS LONG)` and `SUB Show (x AS LONG)`
  that each add 1 to `x`, and a file with `PARAMS` off imports it and holds `n& = 1`, `Show n&`, `Bump n&`
  and `PRINT n&`
- **THEN** it prints ` 2`: `Show` changed a copy, and `Bump` changed `n&`

#### Scenario: An expression from an old file
- **WHEN** a file with `PARAMS` off imports that `Bump` and holds `Bump n& + 1`
- **THEN** the compile fails at the argument

#### Scenario: A whole array from an old file
- **WHEN** a module file with `PARAMS` on exports `SUB Fill (BYREF a() AS LONG)` that stores 7 into `a(1)`,
  and a file with `PARAMS` off imports it and holds `Fill v&()` and `PRINT v&(1)`
- **THEN** it prints ` 7`
