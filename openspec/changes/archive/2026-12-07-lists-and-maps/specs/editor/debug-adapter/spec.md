# Spec Delta

## ADDED Requirements

### Requirement: A list or a map in the variables view
A list or map variable, and a record's member that is one, SHALL be listed in `variables` with its type as
BASIC spells it and its count as its value, and SHALL have no children. `evaluate` of its name SHALL
answer the same. Neither SHALL be an error, also before the variable's storage is made.

#### Scenario: A list and a map
- **WHEN** the program is stopped where `names`, a `LIST OF STRING`, holds two items and `ages`, a
  `MAP OF STRING TO LONG`, holds none
- **THEN** `NAMES` shows the type `LIST OF STRING` and the value `2 items`, and `AGES` shows
  `MAP OF STRING TO LONG` and `0 items`

#### Scenario: A member of a record
- **WHEN** `t` is a `Team` whose member `members` is a list of one item, and the client expands `T`
- **THEN** the child `MEMBERS` shows `1 item` and cannot be expanded
