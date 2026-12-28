## MODIFIED Requirements

### Requirement: Whole user-type values
`q = p` for two places of the same user type (variables, array elements, members of a user type) SHALL copy every
member, a `STRING` member as its own string and a member array element by element; a place assigned to itself
SHALL keep its value. Places of two different user types, also two with the same members, and a number SHALL be
compile errors. `SWAP` of two places of the same user type SHALL exchange their values, `STRING` members
included. An index outside its bounds on either side SHALL raise error 9, and element 0 of that array SHALL then
stand in for the element named, as in the old compiler (`a(9) = p` overwrites `a(0)`; decided 2026-10-11, listed
for review in `SOMEDAY.md`). The indexes of the target SHALL be evaluated before those of the source. For a type
with a `STRING` member, in itself or in a member of a user type, both SHALL be evaluated again for every part of
the value, as in the old compiler (but once in the edition `next`, and where `TRYCATCH` is on): a `STRING` member is a part, a member of a user type that holds a `STRING`
gives its own parts, any other member is one part (measured, `verification\v24_x306`, `x307`; listed for review
in `SOMEDAY.md`). Each element of a `STRING` member array SHALL be a part, each element of a member array of a
user type that holds a `STRING` SHALL give its own parts, and any other member array SHALL be one part, all its
elements together (measured, `v24_x310`). A dynamic member array SHALL be copied deep (requirement "Dynamic
member arrays"); for an owner type the indexes SHALL be evaluated as many times, and in the order, the old
compiler's copy evaluates them (measured, `verification\v35_x56`; listed for review in `SOMEDAY.md`).

#### Scenario: Indexes evaluated per part
- **WHEN** `a(one(1)) = b(one(2))` runs, where FUNCTION `one` prints its argument and returns 1, for a type of a
  LONG and an INTEGER, and for a type of a LONG, a `STRING` and a `STRING * 2`
- **THEN** ` 1  2 ` is printed for the first and ` 1  2  1  2  1  2 ` for the second

#### Scenario: Indexes of an owner type
- **WHEN** the same runs for a type of a LONG, a `_DYNAMIC` LONG member array and a LONG, and for a type of a LONG,
  a `STRING`, a `_DYNAMIC` LONG member array and a `_DYNAMIC` `STRING` member array
- **THEN** the old compiler's sequences are printed: ` 1  2  1  2  1  2  1  2 ` and ` 1  2  1  2  1  2  1  2  1
  1  2  1 `

#### Scenario: Index outside
- **WHEN** `a(0).x = 100: p.x = 6: a(9) = p` runs for `DIM a(3)` under a handler that prints `ERR` and resumes
  next, then `PRINT a(0).x`
- **THEN** the handler prints 9 and ` 6 ` is printed

#### Scenario: Copy
- **WHEN** `p.x = 5: p.n = "a": q = p: p.x = 6: p.n = "b": PRINT q.x; q.n` runs for two variables of a type with a
  LONG `x` and a `STRING` `n`
- **THEN** it prints ` 5 a`

#### Scenario: Element to variable
- **WHEN** `a(2).x = 9: q = a(2): PRINT q.x` runs for an array `a` of the same type
- **THEN** it prints ` 9 `

#### Scenario: Different types
- **WHEN** `q = r` is compiled for variables of two different user types
- **THEN** it is a compile error

#### Scenario: Member array copied
- **WHEN** `p.v(0) = 10: p.v(3) = 13: q = p: p.v(3) = 0: PRINT q.v(0); q.v(3)` runs for a type with `v(0 TO 3) AS
  LONG`
- **THEN** it prints ` 10  13 `

#### Scenario: SWAP with string members
- **WHEN** `p.n = "p": q.n = "q": SWAP p, q: PRINT p.n; q.n` runs
- **THEN** it prints `qp`

#### Scenario: SWAP of owner values
- **WHEN** `REDIM x.v(3 TO 4) AS LONG: x.v(4) = 4: SWAP x, y` runs for two owner values
- **THEN** `x.v` has bounds 0 to 1, `y.v` has bounds 3 to 4 and `y.v(4)` is 4

#### Scenario: Indexes evaluated once in next
- **WHEN** `a(one(1)) = b(one(2))` runs in `next`, also in a file with `TRYCATCH` off, for a type of a LONG, a `STRING` and
  a `STRING * 2`
- **THEN** ` 1  2 ` is printed
