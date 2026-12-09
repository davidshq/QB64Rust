# Spec Delta: language/collections

## ADDED Requirements

### Requirement: An operation statement takes parentheses where CALLPARENS is on
In a file where the language extension `CALLPARENS` is on, an operation of a list or a map written as a
statement SHALL take its arguments in parentheses, with `()` or nothing when it has none. The form without
parentheses SHALL be a compile error that shows the statement as it is to be written. With `CALLPARENS` off, the
statement SHALL be written as before. An operation used for its value is not changed.

#### Scenario: Adding an item
- **WHEN** a file with `COLLECTIONS` and `CALLPARENS` on holds `DIM names AS LIST OF STRING`, then
  `names.Add("Ann")` and `PRINT names.Count`
- **THEN** it compiles and prints ` 1`

#### Scenario: Two arguments
- **WHEN** the same file holds `names.Insert(0, "Bea")`
- **THEN** it compiles, and `names[0]` is `Bea`

#### Scenario: No argument
- **WHEN** the same file holds `names.Clear()` and, on the next line, `names.Clear`
- **THEN** both lines compile

#### Scenario: The form without parentheses
- **WHEN** the same file holds `names.Add "Ann"`
- **THEN** the compile fails at that line with an error that shows `names.Add("Ann")`

#### Scenario: CALLPARENS off
- **WHEN** a file with `COLLECTIONS` on and `CALLPARENS` off holds `names.Add "Ann"`
- **THEN** it compiles, as before this change
