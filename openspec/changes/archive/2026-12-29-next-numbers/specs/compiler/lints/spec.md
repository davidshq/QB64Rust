## ADDED Requirements

### Requirement: A chain of powers
In the edition `next`, a chain of two or more `^` without parentheses SHALL get the warning `power-chain`, in a `CONST` and in
any other expression. It SHALL say that BASIC groups from the left, unlike Python, and show both ways to write it with
parentheses. It SHALL take the place of the warning about such a chain in a `CONST`.

#### Scenario: Three numbers
- **WHEN** a program of `next` holds `PRINT 2 ^ 3 ^ 2`
- **THEN** it gets one warning `power-chain`, which shows `(2 ^ 3) ^ 2` and `2 ^ (3 ^ 2)`

#### Scenario: With parentheses
- **WHEN** a program of `next` holds `CONST c = (2 ^ 3) ^ 2`
- **THEN** it gets no such warning

#### Scenario: The edition qb64pe
- **WHEN** a program of the edition `qb64pe` holds `PRINT 2 ^ 3 ^ 2`
- **THEN** it gets no such warning

### Requirement: Equality of a computed fraction
In the edition `next`, `=` and `<>` between two numbers SHALL get the warning `computed-equality` when one side is a fraction that an
operator or a mathematical function computes, unless the other side is a written whole number. It SHALL say that a
computed fraction is seldom exactly equal, and show `ABS(a - b) < .000001` with the two sides, or `>= .000001` for `<>`.

#### Scenario: A sum
- **WHEN** `x` and `y` are `DOUBLE`s and a line of `next` is `IF x + y = .3 THEN`
- **THEN** it gets the warning, which shows `ABS((x + y) - .3) < .000001`

#### Scenario: A variable and the number it was set to
- **WHEN** a line of `next` is `IF s = 2.1 THEN`
- **THEN** it gets no such warning

#### Scenario: Against zero
- **WHEN** a line of `next` is `IF x - y = 0 THEN`
- **THEN** it gets no such warning

## MODIFIED Requirements

### Requirement: Codes
Each lint warning SHALL carry a code: `used-once`, `unused-procedure`, `unused-label`, `hides-shared`,
`unreachable`, `undeclared-utf8`, `pds-function`, `never-set`, `single-fraction`, `sets-clock`, `chr-above-127`, `hides-standard-module`, `gosub-no-return`,
`power-chain` or `computed-equality` for ours, and `unused-variable`, `empty-select`, `duplicate-const` or
`debug-incompatible` for QB64pe's. No other warning SHALL carry a code.

#### Scenario: The code of a lint
- **WHEN** a program's only lint warning is for an unused label
- **THEN** that warning's code is `unused-label`
