## ADDED Requirements

### Requirement: The order in the edition next
In the edition `next`, each part of a statement SHALL be evaluated once, where it stands, from left to right: the
operands of an operator, the arguments of a call and the indexes of an element. No key of the settings file and no
option SHALL turn this off. A part that is evaluated only when needed SHALL stay so: the right side of `_ANDALSO`
and `_ORELSE`, and the branch of `_IIF` not chosen.

#### Scenario: FIELD
- **WHEN** `FIELD #F(1), F(4) AS e(F(2))` runs in `next`, where `F` prints its argument and returns it
- **THEN** it prints ` 1  4  2 `; in the edition `qb64pe` it prints ` 1  2  4 `

#### Scenario: SWAP of two records
- **WHEN** `SWAP u(F(1)), u(F(2))` runs in `next` for an array `u` of a `TYPE`
- **THEN** it prints ` 1  2 `; in the edition `qb64pe` it prints ` 2  1 `

#### Scenario: A list's operation
- **WHEN** `li(F(1)).ADD(F(2))` runs in `next` for an array `li` of lists
- **THEN** it prints ` 1  2 `

#### Scenario: Two errors
- **WHEN** `r(9).n = ASC("")` runs in a `TRY` part of a program of `next`, where `r` has no element 9
- **THEN** `ERR` is 9 in the `CATCH` part

### Requirement: A variable is read where it stands
In the edition `next`, a variable, an element or a member in an expression SHALL give the value it has when its turn
comes, a string as a number. A FUNCTION called later in the statement SHALL NOT change that value.

#### Scenario: A string and a FUNCTION that changes it
- **WHEN** `t` is `"old"` and `PRINT t + Change("new")` runs in `next`, where `Change` stores its argument in `t` and
  returns `""`
- **THEN** it prints `old`; in the edition `qb64pe` it prints `new`

#### Scenario: A comparison
- **WHEN** `t` is `"old"` and `PRINT t = Change("new")` runs in `next`, where `Change` stores its argument in `t` and
  returns `"old"`
- **THEN** it prints `-1`

#### Scenario: An argument of a built-in function
- **WHEN** `t` is `"old"` and `PRINT LEFT$(t, Three)` runs in `next`, where `Three` sets `t` to `"new"` and returns 3
- **THEN** it prints `old`

#### Scenario: A fixed-length string and _IIF
- **WHEN** the first scenario's line is `PRINT f + Change("new")` with `f AS STRING * 3`, or
  `PRINT _IIF(1, t, "x") + Change("new")`, and `Change` changes that variable
- **THEN** each prints `old`

### Requirement: The store comes last
In the edition `next`, an assignment SHALL evaluate the indexes and keys of its target first, then the value, and then
store. This SHALL hold for every target: a variable, an element, a member, an item of a list or a map, and a field of
a shared record. When an index or a key raises an error, the value SHALL NOT be evaluated.

#### Scenario: A number stored in a member
- **WHEN** `r(F(1)).n = F(2)` runs in `next`, where `F` prints its argument and `n` is a `LONG`
- **THEN** it prints ` 1  2 `; in the edition `qb64pe` it prints ` 2  1 `

#### Scenario: A record that a FUNCTION gives
- **WHEN** `r(F(1)) = MakeRec(2)` runs in `next`, where `MakeRec` prints its argument and returns a record
- **THEN** it prints ` 1  2 `

#### Scenario: An index outside
- **WHEN** `r(9).n = F(2)` runs in a `TRY` part of a program of `next`, where `r` has no element 9
- **THEN** `F` is not called, and `ERR` is 9 in the `CATCH` part

#### Scenario: The value makes the array smaller
- **WHEN** `r(5).n = Shrink` runs in `next`, where `Shrink` runs `REDIM r(2)` and returns 1
- **THEN** error 9 is raised and nothing is stored

## MODIFIED Requirements

### Requirement: Parts are evaluated in the Windows build's order on every platform
In the edition `qb64pe`, the parts of an expression and the arguments of a call or statement SHALL be evaluated in the order that QB64pe
4.7.0's Windows build evaluates them in, on every platform. That is the order of QB64pe's C++, which is not
always the BASIC order. This covers:
- the arguments of a SUB, a FUNCTION, a library procedure, a built-in function or a built-in statement;
- the operands of an operator;
- the indexes of one element;
- the target and the value of a string assignment.

#### Scenario: A built-in statement's arguments
- **WHEN** `FIELD #fn, wd AS e(ix)` is run with FUNCTIONs `fn`, `wd` and `ix` that each print their name
- **THEN** it prints `fn ix wd` on Windows and on Linux

### Requirement: Orders the C++ already fixes stay as they are
This holds for the edition `qb64pe`. A part that QB64pe's Windows build evaluates only when needed SHALL still be evaluated only when needed: the
right side of `_ANDALSO` and `_ORELSE`, and the branch of `_IIF` that is not chosen. Each item of a `PRINT`,
`WRITE` or `INPUT` SHALL still be evaluated after the previous item is done. A store into an element of an array
SHALL evaluate the element's indexes before the value, as a step of its own. A number stored through a member with
an index on the way (`r(i).n = v`) SHALL be evaluated before that index, as both of QB64pe's builds do.

#### Scenario: `_IIF` with FUNCTIONs in both branches
- **WHEN** a program evaluates `_IIF(c, f(1), f(2))` with `c` true, where `f` prints its argument
- **THEN** it prints `1` only

#### Scenario: A store into an element: the index first
- **WHEN** a program runs `a(f(1)) = f(2)`, where `f` prints its argument and returns it
- **THEN** it prints `1` before `2`, on Windows and on Linux

#### Scenario: A number stored through a member: the value first
- **WHEN** a program runs `r(f(1)).n = f(2)`, where `r` is an array of a `TYPE` with a `LONG` member `n`
- **THEN** it prints `2` before `1`, on Windows and on Linux

#### Scenario: Two index checks
- **WHEN** a program prints `a(i) + b(j)` with both indexes out of range under an `ON ERROR` handler
- **THEN** the handler reports error 9 once, as QB64pe's Windows build does
