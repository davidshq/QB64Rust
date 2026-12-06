# Spec Delta

## ADDED Requirements

### Requirement: Highlighting of extension words
The grammar SHALL scope `$EXTENSIONS` as a metacommand, and `ENUM`, `_ENUM`, `END ENUM` and `END _ENUM` at
the start of a statement as keywords, in any letter case. The grammar SHALL NOT read the extensions switch:
the words SHALL be scoped the same in every file.

#### Scenario: A block
- **WHEN** a file holds `$EXTENSIONS:ENUM`, `Enum Hue`, `Red` and `End Enum`
- **THEN** `$EXTENSIONS:ENUM` is scoped as a metacommand, and `Enum` and `End Enum` as keywords

#### Scenario: A variable named enum
- **WHEN** a line is `x = enum + 1`
- **THEN** `enum` is not scoped as a keyword
