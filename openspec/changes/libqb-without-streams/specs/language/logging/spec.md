# Spec Delta

## ADDED Requirements

### Requirement: The stack trace of a log entry
The stack trace the runtime writes after an error entry SHALL name each procedure of the program by its name in
capitals followed by ` (QB64)`, with no C++ types, and the main module as `Main QB64 code`. This SHALL hold on every
system where the runtime can read the program's symbols.

#### Scenario: A FUNCTION called from a SUB
- **WHEN** `FUNCTION Inner% (k AS INTEGER, s AS STRING)`, called from `SUB Outer`, runs `_LOGERROR "here"` in a
  build that keeps its symbols
- **THEN** the trace's first three rows name `INNER (QB64)`, `OUTER (QB64)` and `Main QB64 code`

#### Scenario: A name the runtime cannot read
- **WHEN** a row of the trace is a C++ function whose name the runtime does not decode
- **THEN** the row shows the name as the linker holds it, and the trace goes on
