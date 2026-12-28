## ADDED Requirements

### Requirement: A block's variables in completion
In a program of the edition `next`, `textDocument/completion` SHALL offer a variable that a block declares only while the
cursor is in that block. The variable that a `FOR` or `FOR EACH` line declares SHALL be offered only in its loop, in either
edition.

#### Scenario: Two blocks
- **WHEN** one loop declares `DIM first AS LONG`, a second loop `DIM second AS LONG`, and the cursor is in the second
- **THEN** `second` is offered and `first` is not

#### Scenario: A declared counter
- **WHEN** the cursor is below a loop `FOR i AS LONG = 1 TO 3 … NEXT`
- **THEN** `i` is not offered
