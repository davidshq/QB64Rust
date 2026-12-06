# Spec Delta

## ADDED Requirements

### Requirement: A document's extensions
The server SHALL read each document with the extensions its program's build would read it with (spec
`compiler/extensions`): the document's own `$EXTENSIONS` lines over the `[extensions]` table of the settings
file that covers it. A change of that table SHALL be taken up as a change of the settings file is (the
requirement "Settings file changed").

#### Scenario: A project default
- **WHEN** `qb64rust.toml` holds `[extensions]` and `enum = true`, and a document in its folder holds an
  `ENUM` block and no `$EXTENSIONS` line
- **THEN** the document gets no diagnostic for the block

### Requirement: Enums in the outline and in folding
The server SHALL answer `textDocument/documentSymbol` with every enum, its members as children, and
`textDocument/foldingRange` with a range for every multi-line `ENUM` block and `FOR EACH` loop.

#### Scenario: Outline of an enum
- **WHEN** a document has `ENUM Hue` with the members `Red` and `Green`
- **THEN** the symbols hold `Hue` with the children `Red` and `Green`

### Requirement: Enums in hover, definition and references
Hover on a member SHALL show its qualified name and its value. Hover on an enum's name SHALL show its
members with their values. Hover on a variable of an enum SHALL name the enum as its type. Go to definition
and find references SHALL work for a member from the part after the dot of a qualified name and from its
bare name in a later member's value in its block, and for an enum from every place its name is written.

#### Scenario: A member named in another member's value
- **WHEN** `ENUM Level` holds `Low`, `High = Low + 16` and `Top = High * 2`, and a line is `x = Level.Low`
- **THEN** find references on `Low` gives its line in the block, `Low` in `High = Low + 16`, and
  `Level.Low`; go to definition from `Low` in `High = Low + 16` gives the line of `Low`

#### Scenario: Every place an enum's name is written
- **WHEN** a program holds `DIM s AS Side`, `DIM cash(Side) AS LONG`, `SUB Total (a(Side) AS LONG)`,
  `FUNCTION Other (x AS Side) AS Side`, `s = Side.Union`, `s = Side(n)`, `ENUMVALID(Side, n)` and
  `FOR EACH s IN Side`
- **THEN** find references on `Side` gives its block and each of these places, counting both in the
  `FUNCTION` line, and go to definition from any of them gives the block

#### Scenario: Hover on a member
- **WHEN** `ENUM Hue` has `Red`, `Green` and `Blue = 10`, and the cursor is on `Blue` in `c = Hue.Blue`
- **THEN** the hover shows `Hue.Blue = 10`

#### Scenario: References of an enum
- **WHEN** a program holds `DIM c AS Hue`, `c = Hue.Red` and `c = Hue(n)`
- **THEN** find references on `Hue` gives its block and the three uses

### Requirement: Renaming an enum or a member
Rename of a member SHALL change its line in the block, each bare use of it in a later member's value, and
the part after the dot of each use. Rename of an
enum SHALL change its block's header and every place its name is written: after `AS`, as a dimension of an
array or of an array parameter, as a `FUNCTION`'s result, in a conversion, in `ENUMVALID`, in `FOR EACH`,
and before the dot of each member.

#### Scenario: A member
- **WHEN** the member `Red` of `ENUM Hue` is renamed to `Crimson`, and the program holds `c = Hue.Red`
- **THEN** the line becomes `c = Hue.Crimson`

#### Scenario: An enum
- **WHEN** `Hue` is renamed to `Tint`, and the program holds `DIM c AS Hue` and `c = Hue.Red`
- **THEN** the lines become `DIM c AS Tint` and `c = Tint.Red`

#### Scenario: A member named in another member's value
- **WHEN** the member `Low` of `ENUM Level` is renamed to `Base`, and the block holds `High = Low + 16`
- **THEN** that line becomes `High = Base + 16`

#### Scenario: An enum that declares arrays
- **WHEN** `Side` is renamed to `Army`, and the program holds `DIM cash(Side) AS LONG` and
  `SUB Total (a(Side) AS LONG)`
- **THEN** the lines become `DIM cash(Army) AS LONG` and `SUB Total (a(Army) AS LONG)`

### Requirement: Enums in completion
Completion SHALL offer each enum's name, and after an enum's name and a dot its members, each with its
value. Where a value of one enum is expected (after `=` of a variable of that enum, in a `CASE` of a
`SELECT CASE` over it, as an index of an array declared by it), that enum's members SHALL come first. The
feature's words SHALL be offered only in a document that has the feature on, and in that document's
spelling: `ENUM`, `ENUMNAME$` and `ENUMVALID`, or the three with an underscore.

#### Scenario: After the enum's name and a dot
- **WHEN** `ENUM Hue` has `Red` and `Green`, and the user has typed `c = Hue.`
- **THEN** `Red` and `Green` are the items

#### Scenario: In a CASE
- **WHEN** `c` is declared `AS Hue` and the user has typed `CASE ` inside `SELECT CASE c`
- **THEN** `Hue.Red` and `Hue.Green` are the first items

#### Scenario: The words in the underscore spelling
- **WHEN** a document holds `$EXTENSIONS:_ENUM`
- **THEN** `_ENUM`, `_ENUMNAME$` and `_ENUMVALID` are among the items, and `ENUM` is not a keyword item

#### Scenario: The keyword with the feature off
- **WHEN** a document has no `$EXTENSIONS` line and no `[extensions]` table covers it
- **THEN** `ENUM` is not among the keyword items
