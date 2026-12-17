# Spec Delta

## ADDED Requirements

### Requirement: Coverage records in the pass cache
`--coverage` SHALL combine with `--pass-cache` in the corpus, compile and verification suites. A pass SHALL then
be remembered with the coverage record of its run. A program served from the cache SHALL add that record to the
`--coverage` file. A coverage build and an ordinary build of one program SHALL never share a pass.
`--libqb-coverage`, `--trace-values` and `--call-trace` SHALL still not combine with `--pass-cache`.

#### Scenario: A served program's record
- **WHEN** the corpus suite passes with `--coverage` and `--pass-cache`, and runs again with nothing changed and a
  new `--coverage` file
- **THEN** the new file holds the same set of records as the first

#### Scenario: A pass without coverage
- **WHEN** a program passed with `--pass-cache` alone and then runs with `--coverage` too
- **THEN** it is built and run

### Requirement: The pass cache refreshed
With `--pass-cache-refresh`, a run SHALL build and run every program, serving none from the pass cache. It SHALL
remember each pass as a usual run does, and SHALL remove the remembered pass of a program that fails.

#### Scenario: A stale pass
- **WHEN** the cache holds a pass of a program, the program fails in a run with `--pass-cache-refresh`, and the
  list then runs with `--pass-cache` alone
- **THEN** the program is built and run in the second run too

#### Scenario: The cache after a refresh
- **WHEN** every program passes in a run with `--pass-cache-refresh` and the list runs again with `--pass-cache`
- **THEN** no program but the `.external` ones is built or run

### Requirement: A pass list judged from a run with the pass cache
`--check-list` and the count blocks SHALL accept a whole run that used the pass cache, and SHALL count a program
served from it as passed. The count block SHALL say how many programs were not run.

#### Scenario: A served program on the pass list
- **WHEN** a whole verification run served `v01_numeric` from the pass cache and `--check-list` judges
  `pass.list` from its results
- **THEN** `v01_numeric` counts as passed

### Requirement: The system toolchain in a pass key
Where the toolchain is the system's, as on Linux, the toolchain part of a pass key SHALL change when the C++
compiler, `make` or the C library is upgraded.

#### Scenario: g++ upgraded in WSL
- **WHEN** the Linux slice passed with `--pass-cache` and `g++` is then upgraded to another version
- **THEN** the next run builds and runs every program of the list
