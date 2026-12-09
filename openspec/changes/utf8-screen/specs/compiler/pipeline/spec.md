# Spec Delta

## MODIFIED Requirements

### Requirement: The copy of libqb equals the reference commit
This repo SHALL hold a copy of QB64pe's `Makefile`, `internal\c` (without the toolchain), `licenses` and
`COPYING.txt`, each file byte for byte as at the commit its `SOURCE.md` names, which SHALL be the reference
clone's commit, but for the copy's own edits and own files. Each edit SHALL be a file of `tools\libqb\edits` that
names its target file and the exact lines it replaces, and `SOURCE.md` SHALL list the edits. Each own file SHALL be
a file of `tools\libqb\own` that this project adds to the copy (its own code, or QB64pe code moved out of
QB64pe's files), copied byte for byte
under its path relative to that folder; that path SHALL be under one of the copied paths and SHALL NOT be a file
of the commit, and `SOURCE.md` SHALL list the own files. An edit SHALL NOT target an own file. A tool SHALL write
the copy from the clone, its own files and its edits and SHALL say, with `--check`, which files differ from the
commit's with the own files added and the edits applied, are missing or are extra; an edit whose lines do not
occur exactly once in its target, an edit of an own file, and an own file outside the copied paths or named as a
file of the commit SHALL stop the tool.

#### Scenario: A file edited by hand
- **WHEN** a file of the copy is edited and the check is run
- **THEN** it exits with status 1 and names the file

#### Scenario: The copy as written
- **WHEN** the copy has just been written by the tool and the check is run
- **THEN** it exits with status 0

#### Scenario: An edit of the copy
- **WHEN** an edit file names a file of the copy and lines it holds once, and the tool writes the copy
- **THEN** that file holds the edit's new lines, `SOURCE.md` names the edit, and the check exits with status 0

#### Scenario: An edit that does not fit
- **WHEN** an edit's old lines do not occur in its target, or occur twice
- **THEN** the tool stops with status 1 and writes nothing

#### Scenario: An own file
- **WHEN** `tools\libqb\own\internal\c\libqb\src\x.cpp` exists and the tool writes the copy
- **THEN** `libqb\internal\c\libqb\src\x.cpp` holds its bytes, `SOURCE.md` names it, and the check exits with
  status 0

#### Scenario: An own file that does not fit
- **WHEN** an own file's path is outside the copied paths, or is the path of a file of the commit, or an edit
  file names an own file as its target
- **THEN** the tool stops with status 1 and writes nothing
