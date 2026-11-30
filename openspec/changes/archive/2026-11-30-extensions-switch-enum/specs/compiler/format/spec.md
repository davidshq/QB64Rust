# Spec Delta

## ADDED Requirements

### Requirement: Layout of an ENUM block
In a file with `ENUM` or `_ENUM` on (spec `compiler/extensions`), the formatter SHALL lay an `ENUM` block out
as it lays out a `TYPE` block: the members indented one level under the `ENUM` line, and `END ENUM` at the
`ENUM` line's level. The words `ENUM`, `END ENUM`, `EACH` and `IN` SHALL follow the keyword settings,
written `Enum`, `End Enum`, `Each` and `In` in CamelCase. A member's `=` SHALL have one blank on each side.

#### Scenario: A block with the defaults
- **WHEN** a file with `$EXTENSIONS:ENUM` holds `enum hue`, `red`, `blue=10`, `end enum` with no
  indentation, and is formatted with no setting
- **THEN** the lines are `Enum hue`, `    red`, `    blue = 10` and `End Enum`

#### Scenario: A loop over the members
- **WHEN** the same file holds `for each c in hue`, `print enumname$(c)` and `next`
- **THEN** the lines are `For Each c In hue`, `    Print EnumName$(c)` and `Next`

#### Scenario: The feature is off
- **WHEN** a file with no `$EXTENSIONS` line holds `enum = 3`
- **THEN** `enum` is written as the variable's name, not as a keyword

### Requirement: Enum names spelled as declared
Each use of an enum's name and of a member SHALL be spelled as its block spells it, in both parts of a
qualified name.

#### Scenario: A use spelled as declared
- **WHEN** the block declares `ENUM Hue` with the member `Red`, and a later line is `c = hue.RED`
- **THEN** the line is written `c = Hue.Red`
