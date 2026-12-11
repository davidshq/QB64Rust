## ADDED Requirements

### Requirement: A coverage build of libqb
The compiler SHALL take `--libqb-coverage`, on Windows. A program built with it SHALL link a copy of libqb whose
objects count each region of libqb's code that runs, and SHALL write those counts when it exits. The program
SHALL print, read and return what it does without the option. The objects of `libqb\` that other builds link,
and the executables the build cache keeps for them, SHALL not change. On another platform the option SHALL stop
the build with a message saying that it is Windows only.

#### Scenario: Same output
- **WHEN** `tests\corpus\slice\s01_literals.bas` is built with `--libqb-coverage` and run
- **THEN** its output equals its recorded output, and a counts file is written

#### Scenario: Ordinary builds untouched
- **WHEN** a program is built with `--libqb-coverage` and then without it
- **THEN** the second build links libqb's usual objects, with no counting, and the first build's objects are not
  rebuilt by it

### Requirement: The runner's counts of libqb
The test runner SHALL take `--libqb-coverage <file>` for the corpus, verification and upstream suites. It SHALL
build every program with the compiler's `--libqb-coverage`. After each run, passed or failed, it SHALL turn the
counts of every process of that run into one record and append it to `<file>`. A record SHALL name the program
and hold, for each of libqb's own source files that run, the lines and branches that ran. Its paths SHALL be
relative to `libqb\`, with no folder of the machine. A run that wrote no counts (ended by a timeout, or a crash)
SHALL give a record that says so. The option SHALL not combine with `--record` or the pass cache, as `--coverage`
does not.

#### Scenario: A program that runs SHELL
- **WHEN** a program's run starts a second process built with the coverage build
- **THEN** the counts of both processes are in the run's one record

#### Scenario: A run cut short
- **WHEN** a program is stopped at its timeout
- **THEN** its record says it wrote no counts, and the run fails as it would without the option

#### Scenario: No local paths
- **WHEN** a record is written
- **THEN** every file it names starts with `internal/c/`, relative to `libqb\`

### Requirement: The report of libqb's coverage
`tools\coverage\libqb_coverage.py` SHALL merge any number of such records. For each of libqb's own source files
(those under `libqb\internal\c\` that are not third-party code, `parts\` included) it SHALL report the lines,
branches and functions run
and not run, where a line or branch counts as run when any record has it run. It SHALL list the functions no
record runs, by file. It SHALL count the records that wrote no counts and name their programs.

#### Scenario: Two programs merged
- **WHEN** one program's record runs line 10 of `libqb-cpp/print-using.cpp` and another's runs line 11
- **THEN** the report gives both lines as run

#### Scenario: Third-party code left out
- **WHEN** a record holds lines of `parts/audio/miniaudio/miniaudio.h`
- **THEN** the report does not name that file

#### Scenario: QB64pe's own code under parts kept
- **WHEN** a record holds lines of `parts/video/font/font.cpp`
- **THEN** the report gives that file's lines

### Requirement: The libqb coverage step
`check` SHALL have a step `libqb-coverage` that runs the corpus, verification and upstream suites whole with
`--libqb-coverage` in the suites VM, and writes the report. It SHALL not be part of `quick`, `full` or `merge`.
It SHALL fail when a suite fails or when a record cannot be read, and never because of how much ran. It SHALL
write `tests\libqb\coverage.md`: the commit it measured, the number of runs, and for each of libqb's own files
the lines, branches and functions run out of those counted.

#### Scenario: The summary
- **WHEN** the step passes
- **THEN** `tests\libqb\coverage.md` names the commit and holds one row per libqb file, with no local paths

#### Scenario: Low coverage is not a failure
- **WHEN** no program runs `libqb-cpp/x86-emulator.cpp`
- **THEN** the step passes, and the file's row shows 0 lines run

### Requirement: A rerun of some programs, and the commit in the VM
`check` SHALL have a step `libqb-coverage-rerun` that runs only the programs named in
`tests\libqb\coverage-rerun.list`, which is empty in the repository, and writes the report but not the summary.
Since the VM's copy of the tree has no `.git`, `check` SHALL give each VM step the host's commit, which the summary
names.

#### Scenario: Ten programs
- **WHEN** `tests\libqb\coverage-rerun.list` names five corpus programs and five verification programs
- **THEN** `check libqb-coverage-rerun --where vm` runs those ten, writes the report, and leaves
  `tests\libqb\coverage.md` as it was

#### Scenario: The empty list
- **WHEN** the list names no program
- **THEN** the step runs nothing and passes
