# Spec Delta

## ADDED Requirements

### Requirement: A test file's $STRINGS line
A `$STRINGS` line at the head of a test file SHALL choose what the test program's strings hold, as it does for a
build of the test file. The line SHALL move to the entry point, which is the program's main file, as the head's
`IMPORT` lines do; the test file keeps its other lines and columns.

#### Scenario: A UTF-8 test file
- **WHEN** a test file starts with `$STRINGS:UTF8`, and a test asserts that `Text.Count("café")` is 4
- **THEN** the test passes, and no error says that a `$STRINGS` line stands only in the main file
