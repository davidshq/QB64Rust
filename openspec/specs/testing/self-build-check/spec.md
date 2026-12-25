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

### Requirement: The IDE driven as the original
The IDE check SHALL build the clone's `source/qb64pe.bas` with the new compiler and drive the result's IDE with keys
and mouse in the desktop VM: typing, an error, undo, the clipboard, a change of the window's size, a menu, Find,
saving, F5 and exit. After each step the window's client area SHALL become the picture recorded from the original
`qb64pe.exe`, pixel for pixel, within a time limit. The copied text, the saved source and the output of the program
that F5 built and ran SHALL be the expected ones.

#### Scenario: Every step as recorded
- **WHEN** every picture and text matches and the IDE exits with code 0
- **THEN** the check passes

#### Scenario: A picture that differs
- **WHEN** the window has not become a step's picture within the limit
- **THEN** the check fails, names the step and the area that differs, and keeps the window's picture

#### Scenario: A run that stops early
- **WHEN** the run ends with no failure logged and a recorded picture was not compared
- **THEN** the check fails and names the step

### Requirement: The IDE check runs only when asked for
The IDE check SHALL be in no layer of `check`. Its fingerprint SHALL hold the files of libqb's window, input,
clipboard, dialog and `SHELL` code, the check's own files and the clone, and no file of the compiler.

#### Scenario: A compiler change
- **WHEN** only files under `crates/` changed since its last pass
- **THEN** `check status` shows it as standing

#### Scenario: A merge
- **WHEN** `check merge` or `check full` is planned
- **THEN** the IDE check is not in the plan

### Requirement: The clone is only read
Both checks SHALL leave the clone as it was. In this repository they SHALL write only under the git-ignored `target/`
and `libqb/build/`, where the compiler keeps libqb's objects, and, when the IDE check records, the recorded pictures.
The self-build check SHALL work in a scratch folder outside the repository and the clone, SHALL remove it at the end
unless asked to keep it, and its verdict SHALL hold no path of that folder. The IDE check SHALL leave the last run's
results under `target/`.

#### Scenario: Clean trees
- **WHEN** either check has run, not recording
- **THEN** `git status --porcelain` prints the same as before in this repository and in the reference clone
