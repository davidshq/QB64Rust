# Spec Delta

## ADDED Requirements

### Requirement: An export's list or map type
The rule of "An export's types are exported too" SHALL cover the item type and the key type of a list or
a map, at any depth: an exported SUB, FUNCTION, variable or `TYPE` SHALL NOT name a list or map of a `TYPE`
or an `ENUM` that the module hides. An exported FUNCTION SHALL be able to return a list or a map, and an
exported variable SHALL be able to be one.

#### Scenario: An exported FUNCTION returns a list
- **WHEN** module `Words` has `COLLECTIONS` on and exports
  `FUNCTION Split (s AS STRING, sep AS STRING) AS LIST OF STRING`, and a program with `COLLECTIONS` on holds
  `parts = Words.Split("a,b", ",")` and `PRINT parts.Count`
- **THEN** the program compiles and prints ` 2`

#### Scenario: A list of a hidden type
- **WHEN** module `Words` exports `FUNCTION All AS LIST OF Rec` and does not export `Rec`
- **THEN** the compile fails at `Rec` in the FUNCTION's header with an error that says `Rec` must be
  exported because `All` is

#### Scenario: An exported list variable
- **WHEN** module `Words` exports `DIM SHARED seen AS LIST OF STRING`, and a program holds
  `Words.seen.Add "x"` and `PRINT Words.seen.Count`
- **THEN** it prints ` 1`
