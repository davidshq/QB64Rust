## ADDED Requirements

### Requirement: The selector of SELECT CASE in the edition next
In the edition `next`, `SELECT CASE e` and `SELECT EVERYCASE e` SHALL evaluate `e` once, before the first test, also
when `e` is a variable alone. What a test or a `CASE` body stores in that variable SHALL NOT change what the later
tests compare with. Each call of a recursive procedure SHALL have a value of its own.

#### Scenario: A test that changes the variable
- **WHEN** `v` is 1 and `SELECT CASE v` in `next` has `CASE Two`, where FUNCTION `Two` sets `v` to 2 and returns 0, then
  `CASE 2` and `CASE 1`
- **THEN** the `CASE 1` body runs

#### Scenario: A body that changes the variable
- **WHEN** `v` is 1 and `SELECT EVERYCASE v` in `next` has `CASE 1` with `v = 2`, then `CASE 2`
- **THEN** only the `CASE 1` body runs, and `v` is 2

#### Scenario: Recursion between two tests
- **WHEN** a FUNCTION of `next` runs `SELECT CASE n * 10` for `n` = 1, and its first `CASE` calls the same FUNCTION for
  `n` = 2, before `CASE 10` and `CASE 20`
- **THEN** the outer call runs its `CASE 10` body

### Requirement: The comparisons of a CASE in the edition next
In the edition `next`, an item of a `CASE` SHALL match exactly when the same comparison in an `IF` is true: `e = v` for a
value, `e >= a` and `e <= b` for `a TO b`, and `e op v` for `IS op v`. No item SHALL be rounded or converted to the
selector's type first.

#### Scenario: A fraction and an integer selector
- **WHEN** `SELECT CASE i` in `next`, with `i` an `INTEGER` of 2, has `CASE 1.6`, then `CASE IS > 1.6`
- **THEN** the second body runs

#### Scenario: A range of fractions
- **WHEN** `SELECT CASE m` in `next`, with `m` a `LONG` of 1, has `CASE 1.4 TO 1.6` and `CASE ELSE`
- **THEN** the `CASE ELSE` body runs

#### Scenario: A range around a whole number
- **WHEN** the same `m` meets `CASE 0.6 TO 1.4`
- **THEN** its body runs

## MODIFIED Requirements

### Requirement: SELECT CASE
`SELECT CASE e` SHALL evaluate `e` once (a plain scalar variable is instead read at each test, as in the old
compiler; not in the edition `next`) and run the body of the first `CASE` with an item that matches it, or else the `CASE ELSE` body; an item SHALL be a value (equal), `a TO b` (from `a` to `b` inclusive) or `IS op v` (one of
the six comparisons). In the edition `next` the requirement
"The comparisons of a CASE in the edition next" SHALL hold in place of the following. An item SHALL be compared with the
selector as the old compiler compares them: a float item
against an integer selector is first rounded half to even to an integer (to the selector's type for a 64-bit
selector, else to LONG); an integer item against an integer selector is compared as written, in the type C++ gives
the two (so `CASE -1` matches an `_UNSIGNED LONG` selector holding 4294967295 but not an `_UNSIGNED INTEGER` one
holding 65535); any item against a float selector is converted to the selector's type. Numeric and string selectors
SHALL work; a numeric item for a string selector or the reverse SHALL be a compile error.

#### Scenario: Float item against an integer selector
- **WHEN** in the edition `qb64pe` `SELECT CASE i%` with `i% = 2` has `CASE 2.4` and `CASE ELSE`
- **THEN** the `CASE 2.4` body runs, as with the old compiler

#### Scenario: Negative item against unsigned selectors
- **WHEN** `SELECT CASE ui` with `ui AS _UNSIGNED INTEGER` holding 65535, and `SELECT CASE ul` with `ul AS
  _UNSIGNED LONG` holding 4294967295, each have `CASE -1` and `CASE ELSE`
- **THEN** the first runs its `CASE ELSE` body and the second its `CASE -1` body, as with the old compiler

#### Scenario: Items of each kind
- **WHEN** `SELECT CASE x` has `CASE 1, 3`, `CASE 4 TO 6`, `CASE IS > 10`, `CASE ELSE`, and runs for `x` = 3, 5, 11
  and 8
- **THEN** the first, second, third and `ELSE` bodies run, in that order

#### Scenario: String selector
- **WHEN** `SELECT CASE s$` has `CASE "a" TO "m"` and `CASE ELSE`, with `s$ = "dog"`
- **THEN** the first body runs

#### Scenario: Selector evaluated once
- **WHEN** the selector is a FUNCTION call that prints a line, and three `CASE` items are tested
- **THEN** the line is printed once

#### Scenario: Variable selector read at each test
- **WHEN** in the edition `qb64pe` `SELECT CASE v` (a `SHARED` variable `v = 1`) has `CASE f`, where FUNCTION `f` sets `v = 2` and returns
  0, then `CASE 2` and `CASE ELSE`
- **THEN** the `CASE 2` body runs, as with the old compiler

#### Scenario: Recursion between the test and a later CASE
- **WHEN** in the edition `qb64pe` a recursive FUNCTION computes `SELECT CASE n * 10` and, in a `CASE` item tested before the matching one,
  calls itself with another `n`
- **THEN** the outer `SELECT` tests its later items against the inner call's value, as with the old compiler (one
  static copy per `SELECT`; `DIVERGENCES-QB45.md` Q-002)

#### Scenario: Mismatched item
- **WHEN** `SELECT CASE x` has `CASE "a"` for a numeric `x`
- **THEN** it is a compile error
