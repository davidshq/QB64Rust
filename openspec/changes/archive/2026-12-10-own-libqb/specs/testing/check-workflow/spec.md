## MODIFIED Requirements

### Requirement: The cost of a check is held by tests
The tests of `check` SHALL assert the set of steps it plans for standard changes: a change of documents alone plans
no step; a change of a suite's list or recordings plans that suite's new or changed programs only; a change under
one crate plans the quick layer and nothing else; a change of libqb run with `--builtins` plans the programs that
run those built-ins and the lints and Rust tests; a change to a Python tool outside `tools/check` and the folders
`check`'s tests read plans the Python tools' tests without `check`'s own. A change that makes any of these plan more
SHALL fail a test.

#### Scenario: A tool changed
- **WHEN** the working tree differs from the last passing check only in `tools/diagnostics/old_wording.py`
- **THEN** `check quick` plans `tools` and not `tools-check`

#### Scenario: Documents only
- **WHEN** the working tree differs from the last passing check only under `docs/`
- **THEN** `check quick` plans nothing and says so

#### Scenario: Recordings only
- **WHEN** the working tree adds verification programs and their recordings and changes the two lists
- **THEN** `check quick` plans the compare of the new programs and the list check, and nothing else

## ADDED Requirements

### Requirement: A libqb change narrowed to its built-ins
`check quick --builtins "<names>"` SHALL run, of the program suites, only the programs whose coverage records
of the last merge hold one of the named built-ins, when every change since the steps' last pass is under
`libqb/`. Without the option, or when other files changed too, a libqb change SHALL run the whole slice. With no
coverage records to read, the option SHALL be ignored and `check` SHALL say so.

#### Scenario: A fix to PRINT
- **WHEN** only `libqb/internal/c/libqb.cpp` changed and `check quick --builtins PRINT` runs
- **THEN** the slice step runs the slice programs whose coverage records hold `PRINT`, and no others

#### Scenario: No option
- **WHEN** only `libqb/internal/c/libqb.cpp` changed and `check quick` runs
- **THEN** the slice step runs every program of the slice list, and the pass cache serves those whose key is
  unchanged
