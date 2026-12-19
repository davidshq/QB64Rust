# Spec Delta: language/collections

## MODIFIED Requirements

### Requirement: Asking a list
`list.Count` SHALL give the number of items as a `LONG`. `list.Find(value)` SHALL give the index of the
first item equal to the value, or -1. `list.Has(value)` SHALL give -1 when an item is equal to it, else 0.
Two items SHALL be equal when `=` says so for their type, so two shared records (spec
`language/shared-records`) SHALL be equal when they are the same record. `Find` and `Has` SHALL be compile
errors on a list whose items are records of a plain `TYPE`, lists or maps.

#### Scenario: Find and Has
- **WHEN** a list holds `"a"`, `"b"`, `"a"` and a program holds
  `PRINT l.Find("a"); l.Find("z"); l.Has("b"); l.Has("z")`
- **THEN** it prints ` 0 -1 -1  0`

#### Scenario: Count in an expression
- **WHEN** a list holds three items and a program holds `FOR i = 0 TO l.Count - 1: PRINT l[i]: NEXT`
- **THEN** it prints the three items

#### Scenario: A list of records
- **WHEN** `people` is a `LIST OF Person` and a line is `PRINT people.Has(p)`
- **THEN** the compile fails at `Has` with an error that says records cannot be compared

#### Scenario: A list of shared records
- **WHEN** `armies` is a `LIST OF Army` holding `lee` and not `grant`, and a line is
  `PRINT armies.Find(lee); armies.Has(grant)`
- **THEN** it prints ` 0  0`

#### Scenario: Equal fields are not the same record
- **WHEN** `armies` holds one army named `"Lee"`, and a program makes another with
  `NEW Army(name = "Lee", …)` into `twin` and holds `PRINT armies.Has(twin)`
- **THEN** it prints ` 0`
