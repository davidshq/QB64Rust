## ADDED Requirements

### Requirement: How a CONST computes in the edition next
In the edition `next`, an operator in a constant expression SHALL give what it gives in a statement (spec
`language/numeric-semantics`), and `^` SHALL group from the left. What raises an error there SHALL be a compile error here.
Comparing two strings SHALL stay an error, and a function SHALL keep giving the correctly rounded value. `_D2R`, `_R2D`,
`_D2G`, `_G2D`, `_R2G` and `_G2R` SHALL give what they give in a statement. A fraction for a color function, for `CHR$` or for the
position of `ASC` SHALL be a compile error, as in a statement.

#### Scenario: A chain of powers
- **WHEN** `CONST c = 2 ^ 3 ^ 2: PRINT c; 2 ^ 3 ^ 2` runs in `next`
- **THEN** it prints ` 64  64 `

#### Scenario: Beyond 64 bits
- **WHEN** a program of `next` holds `CONST c = 9223372036854775807 + 1`
- **THEN** the compile fails, and the error says that the value is too large

#### Scenario: One third
- **WHEN** `CONST third = 1 / 3: PRINT third; third = 1 / 3` runs in `next`
- **THEN** it prints ` .3333333333333333 -1 `

#### Scenario: Units of angles
- **WHEN** `CONST g = _R2G(_PI): PRINT g; _R2G(_PI)` runs in `next`
- **THEN** it prints ` 200  200 `

#### Scenario: A fraction for a color
- **WHEN** a program of `next` holds `CONST c = _RGB32(1.5, 0, 0)`
- **THEN** the compile fails at `1.5`

### Requirement: The type of a CONST in the edition next
In the edition `next`, a constant without a type SHALL be a whole number when its value is whole and `_INTEGER64` or
`_UNSIGNED _INTEGER64` holds it, and else a `DOUBLE`. With a type or a suffix, a value with a fraction for an integer type, and a
whole number that the type does not hold, SHALL be compile errors. The value of a `STATIC` item SHALL follow the same rule.

#### Scenario: A whole value
- **WHEN** `CONST half = 8 / 2: DIM a(half) AS LONG: PRINT UBOUND(a)` runs in `next`
- **THEN** it prints ` 4 `

#### Scenario: A fraction for an INTEGER
- **WHEN** a program of `next` holds `CONST small AS INTEGER = 2.5`, `CONST small% = 2.5` or `STATIC small AS INTEGER = 2.5`
- **THEN** the compile fails at the value

#### Scenario: Too large for the suffix
- **WHEN** a program of `next` holds `CONST b%% = 200`
- **THEN** the compile fails at the value
