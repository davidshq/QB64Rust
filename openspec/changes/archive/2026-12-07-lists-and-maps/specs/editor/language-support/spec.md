# Spec Delta

## MODIFIED Requirements

### Requirement: Highlighting of extension words
The grammar SHALL scope `$EXTENSIONS` as a metacommand, and `ENUM`, `_ENUM`, `END ENUM`, `END _ENUM`,
`MODULE`, `_MODULE`, `EXPORT`, `_EXPORT`, `IMPORT` and `_IMPORT` at the start of a statement as keywords, in
any letter case. In an `IMPORT` line, `AS` and `FROM` SHALL be scoped as keywords. After `AS`, `LIST OF` and
`MAP OF` SHALL be scoped as keywords, and so SHALL each `LIST OF` and `MAP OF` that follows an `OF` or a
`TO` of such a type. The grammar SHALL NOT read the extensions switch: the words SHALL be scoped the same in
every file.

#### Scenario: A block
- **WHEN** a file holds `$EXTENSIONS:ENUM`, `Enum Hue`, `Red` and `End Enum`
- **THEN** `$EXTENSIONS:ENUM` is scoped as a metacommand, and `Enum` and `End Enum` as keywords

#### Scenario: A variable named enum
- **WHEN** a line is `x = enum + 1`
- **THEN** `enum` is not scoped as a keyword

#### Scenario: A module's head
- **WHEN** a file holds `Module Words`, `Export Tidy, Pad` and `Import Lists As L`
- **THEN** `Module`, `Export`, `Import` and `As` are scoped as keywords

#### Scenario: A variable named import
- **WHEN** a line is `x = import + 1`
- **THEN** `import` is not scoped as a keyword

#### Scenario: A list and a map type
- **WHEN** a file holds `Dim names As List Of String` and `Dim index As Map Of String To List Of Long`
- **THEN** `List Of`, `Map Of` and the second `List Of` are scoped as keywords

#### Scenario: An array named map
- **WHEN** a line is `map(1, 2) = list + 1`
- **THEN** neither `map` nor `list` is scoped as a keyword
