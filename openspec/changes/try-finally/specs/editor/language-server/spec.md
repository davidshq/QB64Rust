# Spec Delta

## MODIFIED Requirements

### Requirement: TRY blocks in the editor
In a file with `TRYCATCH` or `_TRYCATCH` on, each part of a `TRY` block SHALL be a folding range, a hover on `TRY`,
`CATCH` or `FINALLY` SHALL show the word's reference text, and completion SHALL offer the block's words in the file's spelling. With the
extension off, completion SHALL NOT offer them.

#### Scenario: Folding
- **WHEN** a file with `$EXTENSIONS:TRYCATCH` holds a `TRY` block with two statements in each part
- **THEN** each part can be folded

#### Scenario: A hover
- **WHEN** the pointer is on the `CATCH` of that block
- **THEN** the hover shows the reference's text on `CATCH`

#### Scenario: A FINALLY part
- **WHEN** the block has a `FINALLY` part of two statements, and the pointer is on `FINALLY`
- **THEN** the part can be folded, and the hover shows the reference's text on `FINALLY`
