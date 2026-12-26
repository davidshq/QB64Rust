## MODIFIED Requirements

### Requirement: The closing line of a block
The server SHALL answer `textDocument/onTypeFormatting` for the character `\n`. When the line above the position is
the first line of a block (`FOR`, `DO`, `WHILE`, a block `IF`, `SELECT CASE`, `SUB`, `FUNCTION`, `TYPE`, `ENUM`,
`DECLARE LIBRARY`, `DEF FN`, `TRY` or `$IF`), the position's line is blank, and the parser reports fewer errors with the
closing line than without, the answer SHALL add the closing line below the position's line, with the indent and the
letter case of the block's first line, and SHALL indent the position's line one level deeper. For `TRY` it SHALL add two
lines, `CATCH` and `END TRY`, in the spelling of the block's first line. Otherwise the answer
SHALL be empty. The document is parsed by itself, without its include files. Other requests SHALL be answered while the
closing line is worked out. When several are asked for meanwhile, all but the newest MAY get an empty answer.

#### Scenario: A loop
- **WHEN** the text is `for i = 1 to 3` and a blank line, and the position is in the blank line
- **THEN** the answer indents that line and adds `next` below it

#### Scenario: A closed block
- **WHEN** the same loop has its `NEXT`
- **THEN** the answer is empty

#### Scenario: A TRY block
- **WHEN** the text is `$EXTENSIONS:TRYCATCH`, `Try` and a blank line, and the position is in the blank line
- **THEN** the answer indents that line and adds `Catch` and `End Try` below it

## ADDED Requirements

### Requirement: TRY blocks in the editor
In a file with `TRYCATCH` or `_TRYCATCH` on, each part of a `TRY` block SHALL be a folding range, a hover on `TRY` or
`CATCH` SHALL show the word's reference text, and completion SHALL offer the block's words in the file's spelling. With the
extension off, completion SHALL NOT offer them.

#### Scenario: Folding
- **WHEN** a file with `$EXTENSIONS:TRYCATCH` holds a `TRY` block with two statements in each part
- **THEN** each part can be folded

#### Scenario: A hover
- **WHEN** the pointer is on the `CATCH` of that block
- **THEN** the hover shows the reference's text on `CATCH`
