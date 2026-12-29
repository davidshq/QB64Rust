# language/logging Specification

## Purpose
The program's own entries in the runtime's log: the statements `_LOGTRACE`, `_LOGINFO`, `_LOGWARN` and
`_LOGERROR`, and the function `_LOGMINLEVEL`, as the old compiler writes them (`verification\v50_*`).

## Requirements

### Requirement: Log statements
`_LOGTRACE msg$`, `_LOGINFO msg$`, `_LOGWARN msg$` and `_LOGERROR msg$` SHALL add an entry to the runtime's log
at their level, with the message. Which entries are written and where SHALL be the runtime's, set by
`QB64PE_LOG_*`.

#### Scenario: Four levels at the default level
- **WHEN** `logging/commands` is run as the runner runs it
- **THEN** it prints nothing, and its log holds the error, warning and information entries with lines 3, 4 and 5
  and not the trace entry

### Requirement: The place of a log entry
A log entry SHALL name the file, the procedure and the line of the statement as the old compiler names them: the
source file's path, with the working folder before a name given relative to it, or the included file's path, the
includer's folder followed by the path as written; the procedure's C name, or `Main QB64 Code`; the line within
that file.

#### Scenario: In a SUB and an included file
- **WHEN** `_LOGINFO "x"` stands in a `SUB s` and in a file included by the main module
- **THEN** the log's entries name the procedure and the file and line as the old compiler's build does (`v50`)

### Requirement: The log statements' errors
A log statement whose argument is not a string, that has no argument or more than one, or that is used as a
function, SHALL be a compile error, as in the old compiler. A string argument in parentheses SHALL be accepted.

#### Scenario: A number
- **WHEN** `_LOGINFO 5` is compiled
- **THEN** it is a compile error, as in the old compiler (`v50`)

### Requirement: The minimum level
`_LOGMINLEVEL` SHALL return the runtime's minimum level of the log as a LONG, as the old compiler's build does.

#### Scenario: Default level
- **WHEN** `PRINT _LOGMINLEVEL` runs with `QB64PE_LOG_LEVEL` not set and the log written to a file
- **THEN** it prints ` 2 `, as the old compiler's build does (`v50_b_log`)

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
