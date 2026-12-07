# Spec Delta

## ADDED Requirements

### Requirement: Collections in completion
After a list or map place and a dot, completion SHALL offer the operations of its type and nothing else,
each with its form. After `AS` in a document that has `COLLECTIONS` on, `LIST OF` and `MAP OF` SHALL be
among the items; in a document that has it off they SHALL NOT be.

#### Scenario: After a list variable and a dot
- **WHEN** `names` is declared `AS LIST OF STRING` and the user has typed `names.`
- **THEN** the items are `Add`, `Insert`, `Remove`, `Clear`, `Count`, `Find`, `Has`, `Sort`, `Reverse`,
  `ToArray` and `FromArray`, and the item `Insert` shows `Insert index, value`

#### Scenario: After a map variable and a dot
- **WHEN** `ages` is declared `AS MAP OF STRING TO LONG` and the user has typed `ages.`
- **THEN** the items are `Has`, `Remove`, `Clear`, `Count`, `Keys` and `Values`

#### Scenario: After a member that is a list
- **WHEN** `TYPE Team` has `members AS LIST OF STRING`, `t` is a `Team`, and the user has typed `t.members.`
- **THEN** the items are a list's operations

#### Scenario: The type words with the feature off
- **WHEN** a document has no `$EXTENSIONS` line, no `[extensions]` table covers it, and the user has typed
  `DIM a AS `
- **THEN** `LIST OF` is not among the items

### Requirement: Collections in hover
Hover on a list or map variable SHALL show its type as the program may write it. Hover on an operation
SHALL show its form, with the item's type in place of `value`, and one line on what it does.

#### Scenario: A variable
- **WHEN** `ages` is declared `AS MAP OF STRING TO LONG` and the pointer is on a use of `ages`
- **THEN** the hover shows `ages AS MAP OF STRING TO LONG`

#### Scenario: An operation
- **WHEN** `names` is a `LIST OF STRING` and the pointer is on `Insert` in `names.Insert 0, "a"`
- **THEN** the hover shows `Insert index, value AS STRING` and says that the value is put before the item
  at `index`

### Requirement: Collection variables in definition, references and rename
Go to definition, find references and rename SHALL treat the part before the dot of `names.Add` as a use
of the variable `names`. An operation SHALL have no definition, and a rename at an operation SHALL be
refused.

#### Scenario: Rename of a list variable
- **WHEN** `names` is a list used as `names.Add "x"` and `names[0]`, and the user renames it to `people`
- **THEN** the lines become `people.Add "x"` and `people[0]`

#### Scenario: Rename at an operation
- **WHEN** the user asks to rename `Add` in `names.Add "x"`
- **THEN** the rename is refused with a message that says `Add` is an operation of the language
