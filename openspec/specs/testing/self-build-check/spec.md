# testing/self-build-check Specification

## Purpose
Checks that the new compiler builds the old compiler's own source, its largest real program, and that the result
works as the original does.

## Requirements

### Requirement: The old compiler built by the new one
The self-build check SHALL build the reference clone's `source/qb64pe.bas` with the new compiler. It SHALL have the
result and the clone's own `qb64pe.exe` each translate that source to C++, and SHALL pass only when both wrote the
same files with the same bytes. The path of the folder each ran in SHALL be left out of the comparison. A
translation of fewer than 1,000 files SHALL fail.

#### Scenario: The same C++
- **WHEN** both translations hold the same files
- **THEN** the check passes and reports the number of files

#### Scenario: A line that differs
- **WHEN** one line of one file differs
- **THEN** the check fails and names the file, the line and its text on both sides

#### Scenario: The build fails
- **WHEN** the new compiler rejects the source or its C++ does not compile
- **THEN** the check fails and shows the errors

#### Scenario: Nothing written
- **WHEN** neither translation wrote a file
- **THEN** the check fails

### Requirement: The clone is only read
The check SHALL write only into a scratch folder outside the repository and the clone, SHALL remove it at the end
unless asked to keep it, and its verdict SHALL hold no path of that folder.

#### Scenario: Clean trees
- **WHEN** the check has run
- **THEN** `git status --porcelain` prints the same as before in this repository and in the reference clone
