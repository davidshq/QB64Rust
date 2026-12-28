## MODIFIED Requirements

### Requirement: The copy is made at every call
The copy of an argument SHALL be made at every call, also where the procedure's body stores nothing into the
parameter. A change made to the caller's value during the call SHALL not show in the parameter. The copy of
a string, an array, a user type, a list or a map given as a variable, an element or a member SHALL be made when
the procedure starts, after every argument of the call is evaluated. In the edition `next` the parameter SHALL
instead hold the value the argument had when its turn came, so a FUNCTION called in a later argument does not
change it. A `BYREF` argument SHALL still pass the variable itself.

#### Scenario: The caller's value changed during the call
- **WHEN** a file with `$EXTENSIONS:PARAMS` holds `DIM SHARED g(1 TO 3) AS LONG` with 1 in `g(1)`,
  `SUB Look (a() AS LONG)` that stores 9 into `g(1)` and then prints `a(1)`, and the line `Look g()`
- **THEN** it prints ` 1`: the parameter is a copy taken at the call

#### Scenario: A later argument changes the variable, in next
- **WHEN** `Show(q, Change)` runs in `next`, where `q` is a record, an array, a list, a map or a string, FUNCTION `Change`
  changes it, and `Show` prints what its first parameter holds
- **THEN** it prints what `q` held before `Change` ran

#### Scenario: A later argument changes a BYREF argument
- **WHEN** `Show(BYREF t, Change)` runs in `next`, where `t` is `"old"` and `Change` sets it to `"new"`
- **THEN** `Show` sees `new`

### Requirement: Taking several results
Where `RETURNVALUE` is on, a statement `target, target, … = call` SHALL call a FUNCTION with several results
and store each result into the target at its place. A target SHALL be a variable, an array element, an item of a
list or a map, or a member of a record. Where `CALLPARENS` is off, the first target SHALL be a variable or a member
of a record in one, since `Show (1), x = 5` is then a call of the old form; where it is on too, as in the edition
`next`, the first target MAY be any of them (Q22 of the language specification; user, 2026-12-18). The call SHALL be
made first; then each target SHALL be stored, left to right, with the conversion of an assignment. In the edition
`next` the indexes and keys of all targets SHALL be evaluated before the call, from left to right; whether an element
exists is still checked when it is stored.

#### Scenario: A value that goes round
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE` holds
  `FUNCTION Swap (a AS LONG, b AS LONG) RETURNS (first AS LONG, second AS LONG)` with `RETURN b, a`, and the
  lines `m& = 1: n& = 2`, `m&, n& = Swap(m&, n&)` and `PRINT m&; n&`
- **THEN** it prints ` 2  1 `

#### Scenario: A member and an element as targets
- **WHEN** such a file holds `p.x, v&(1) = DivMod(17, 5)`, where `p.x` is a `LONG`
- **THEN** `p.x` holds 3 and `v&(1)` holds 2

#### Scenario: An element as the first target
- **WHEN** a file with `$EXTENSIONS:RETURNVALUE, CALLPARENS` holds `a(1), r = DivMod(17, 5)`
- **THEN** `a(1)` holds 3 and `r` holds 2 (`verification\v96_f1_first_target`)

#### Scenario: The targets' indexes in next
- **WHEN** `a(F(1)), x = Two(F(2))` runs in `next`, where `F` prints its argument and returns it
- **THEN** it prints ` 1  2 `

#### Scenario: A target that is another target's index
- **WHEN** `i` is 1 and `i, a(i) = DivMod(17, 5)` runs in `next`
- **THEN** `i` is 3 and `a(1)` is 2
