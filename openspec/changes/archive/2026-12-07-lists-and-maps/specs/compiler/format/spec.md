# Spec Delta

## ADDED Requirements

### Requirement: Layout of a list or map type
In a file with `COLLECTIONS` on (spec `compiler/extensions`), the words `LIST`, `MAP`, `OF` and `TO` of a
type after `AS` SHALL follow the keyword settings, written `List`, `Map`, `Of` and `To` in CamelCase, with
one blank between the words. Where the words are names, they SHALL be written as names.

#### Scenario: A declaration with the defaults
- **WHEN** a file holds `dim ages as map  of string to long` and is formatted with no setting
- **THEN** the line is `Dim ages As Map Of String To Long`

#### Scenario: A FUNCTION's result
- **WHEN** a file holds `function pair (a as string) as list of string`
- **THEN** the line is `Function pair (a As String) As List Of String`

#### Scenario: A variable named map
- **WHEN** the file also holds `of = 3` and `Dim Map(5) As Integer`
- **THEN** `of` and `Map` are written as the names' declarations spell them, not as keywords

### Requirement: Layout of items and list literals
An item's square brackets SHALL stand with no blank before `[`, after `[` or before `]`. In a list
literal, a comma SHALL be followed by one blank, and no blank SHALL stand after `[` or before `]`.

#### Scenario: An item and a literal
- **WHEN** a file with `COLLECTIONS` on holds `x = grid [ 0 ] [i+1]` and `names = [ "a" ,"b" ]`
- **THEN** the lines are `x = grid[0][i + 1]` and `names = ["a", "b"]`

### Requirement: Operations spelled as the language names them
An operation after a list or map place SHALL be written in the spelling the language reference gives it:
`Add`, `Insert`, `Remove`, `Clear`, `Count`, `Find`, `Has`, `Sort`, `Reverse`, `ToArray`, `FromArray`, `Keys`
and `Values`. The place before the dot SHALL be spelled as its declaration spells it.

#### Scenario: An operation in another case
- **WHEN** `Names` is declared a list, and a file holds `names.ADD "x"` and `n = NAMES.count`
- **THEN** the lines are `Names.Add "x"` and `n = Names.Count`

#### Scenario: A record's member of the same name
- **WHEN** `TYPE Box` has a member `count`, `b` is a `Box`, and a file holds `b.COUNT = 1`
- **THEN** the line is `b.count = 1`: the member's spelling, not the operation's
