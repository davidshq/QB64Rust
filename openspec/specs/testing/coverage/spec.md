# testing/coverage Specification

## Purpose
How much of a program its test runs execute, line by line, measured with the new compiler's coverage builds, and a
check that every line with a statement either ran in full or is listed with the reason it cannot run.

## Requirements

### Requirement: Coverage of a set of runs
`tools\coverage\coverage.py` SHALL merge the counts files of any number of runs of one program. For each line of
a source file it SHALL report one of: run (every statement that starts on the line ran at least once), partly run
(some did), not run (none did), no statement. It SHALL print the totals and the lines not run in full, with the
statements of a partly run line that did not run. It SHALL read the records of both versions of the counts
format, the first and the one that names each statement's built-ins.

#### Scenario: A line with two statements
- **WHEN** `IF a THEN b = 1` stands on line 10 and the runs took the IF but never its THEN
- **THEN** line 10 is reported as partly run, naming the assignment as the statement that did not run

#### Scenario: Two runs merged
- **WHEN** one run covers line 10 and another covers line 11
- **THEN** the merged report has both lines as run

#### Scenario: Counts of another program
- **WHEN** a counts file names a source whose text differs from the one the report reads
- **THEN** the tool stops with a message naming the file, and reports nothing

#### Scenario: Counts of both versions
- **WHEN** one counts file holds a record of the first version and another a record that names built-ins
- **THEN** the merged report is the one the two records give, line by line

### Requirement: The list of unreached lines
A program held to its coverage SHALL have a list of the lines its scripts do not run, one per line, as
`<line>\t<reason>` (for a partly run line, the column of each statement that does not run, after the line
number). The reason SHALL be one of a fixed set: removed by an edit of the copy, a file the program does not
ship, unreachable code, input the screen-state check cannot give, a bug of the program that ends it, or a state of
the program that no script creates (with a note naming that state).

#### Scenario: A reason outside the set
- **WHEN** a line of the list gives a reason that is not one of the set
- **THEN** the check fails, naming the line of the list

### Requirement: The coverage check
`coverage.py --check` SHALL build the program with `--coverage`, run each of its scripts as the corpus runner
runs them, merge the counts, and fail when a line with a statement is not run in full and not in the list. It
SHALL also fail when the list names a line that ran in full, so the list only shrinks. It prints what it found
either way.

#### Scenario: A new script covers a listed line
- **WHEN** a script added to the game runs a line the list gives as unreachable code
- **THEN** the check fails, naming that line as listed but run, until the line is taken out of the list

#### Scenario: A line no script reaches
- **WHEN** an edit of the game's copy adds a statement no script runs
- **THEN** the check fails, naming the line

### Requirement: Built-ins named in the counts
A coverage build SHALL name, for each counted statement, every built-in function and statement that the
statement calls, as written with its suffix, in the record it writes at exit. A statement that calls no built-in
SHALL name none. A built-in in an argument of another SHALL be named for the statement that holds both.

#### Scenario: Two built-ins in one statement
- **WHEN** `PRINT LEFT$(a$, LEN(b$))` is built with `--coverage` and run
- **THEN** the record's entry for that statement names `LEFT$` and `LEN`, with its count

#### Scenario: A statement that is never reached
- **WHEN** `_TITLE "x"` stands after `SYSTEM`
- **THEN** its entry names `_TITLE` with the count 0

### Requirement: Built-ins reached by the test runs
`tools\coverage\builtin_runs.py` SHALL merge the counts of runs of any programs of the test suites and report each
built-in that the records name as run (a statement naming it ran at least once) or not run, with the programs
that hold it. The test runner SHALL take `--coverage` for the corpus, verification and upstream suites.

#### Scenario: Run in one program, unreached in another
- **WHEN** `LEN` stands after `SYSTEM` in one program and runs in another
- **THEN** the report gives `LEN` as run

#### Scenario: Only in unreached code
- **WHEN** every statement that names `_TITLE` has the count 0
- **THEN** the report gives `_TITLE` as not run and names the programs that hold it

### Requirement: The list of built-ins no test runs
`tests\never_run.list` SHALL hold each built-in that no test runs, one per line as `<name>\t<reason>[ <note>]`,
with a reason from a fixed set: the desktop, the clipboard or a console the program shares; a printer; the
machine's keyboard state or bell; a person must answer; another compiler; run only in the sandbox family
(`sandbox`). `#` SHALL start a comment line. A built-in listed as `sandbox` is held by the sandbox family
(spec `testing/desktop-sandbox`) and is, for the suites run on the host, a built-in no test runs.

#### Scenario: A reason outside the set
- **WHEN** a line of the list gives a reason that is not one of the set
- **THEN** the check fails, naming the line of the list

#### Scenario: A built-in run in the sandbox
- **WHEN** `_SCREENMOVE` is listed as `sandbox` and no program of the corpus, upstream or verification suites runs it
- **THEN** `builtin_runs.py --check` on those suites' counts passes for `_SCREENMOVE`

### Requirement: The check of the built-ins reached
`builtin_runs.py --check` SHALL fail when a built-in named in the counts is not run and not in
`tests\never_run.list`, when a listed built-in ran, and when a listed built-in, or any built-in `sema` compiles,
is named in no record. It SHALL print what it found either way. It SHALL run in the full set at a merge into
`main`.

#### Scenario: A built-in no record names
- **WHEN** a built-in `sema` compiles stands only where no statement is counted (a `CONST`)
- **THEN** the check fails, naming the built-in as named in no record

#### Scenario: A built-in reached only in unreached code
- **WHEN** a built-in's only uses in the suites stand after `SYSTEM` and it is not in the list
- **THEN** the check fails, naming the built-in and the programs that hold it

#### Scenario: A listed built-in that ran
- **WHEN** a new program runs `_TITLE` and `_TITLE` is in the list
- **THEN** the check fails, naming `_TITLE` as listed but run, until its line is taken out of the list

### Requirement: A coverage build of libqb
The compiler SHALL take `--libqb-coverage`, on Windows. A program built with it SHALL link libqb objects, built
from `libqb\`'s own sources into a folder of their own, that count each region of libqb's code that runs, and
SHALL write those counts when it exits. The program SHALL print, read and return what it does without the
option. The objects that other builds link, and the executables the build cache keeps for them, SHALL not change.
On another platform the option SHALL stop the build with a message saying that it is Windows only.

#### Scenario: Same output
- **WHEN** `tests\corpus\slice\s01_literals.bas` is built with `--libqb-coverage` and run
- **THEN** its output equals its recorded output, and a counts file is written

#### Scenario: Ordinary builds untouched
- **WHEN** a program is built with `--libqb-coverage` and then without it
- **THEN** the second build links libqb's usual objects, with no counting, and the first build's objects are not
  rebuilt by it

#### Scenario: No second copy of the sources
- **WHEN** a program is built with `--libqb-coverage` in a checkout with no `target` folder
- **THEN** no copy of libqb's sources is made, and the counts name files under `libqb\`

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
- **WHEN** one program's record runs line 10 of `libqb/src/print-using.cpp` and another's runs line 11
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
- **WHEN** no program runs `libqb/src/x86-emulator.cpp`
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

### Requirement: The coverage of libqb's unit tests
`check` SHALL have a step `libqb-unit-coverage` that builds libqb's unit tests to count the libqb code they
run, runs them, and writes `tests\libqb\unit-coverage.md`. The summary SHALL have one row for each libqb file
that a test program is written for, with the programs and the lines, branches and functions they run of it,
and no row for another file. It SHALL hold no counts of the suites. The step SHALL not be part of `quick`,
`full` or `merge`. It SHALL fail when a test fails, and never because of how much ran. It SHALL also fail, naming
the file, when a file with a row has no line counts at all, since the build then lost them. `qbx.cpp`, which is
compiled from a copy outside libqb and never counted, is left out of that check.

#### Scenario: A file with a test program
- **WHEN** the step passes
- **THEN** the row of `libqb/src/x86-emulator.cpp` names `x86_emulator` and `x86_emulator_exit` and what they
  run of it

#### Scenario: Code the tests only pass through
- **WHEN** every test program runs lines of `libqb.cpp` as it starts
- **THEN** the summary has no row for `libqb.cpp`

#### Scenario: The build loses a file's counts
- **WHEN** every test passes, but no record has a line count for `libqb/src/files.cpp`
- **THEN** the step fails and names that file

#### Scenario: The loopback checks
- **WHEN** the step runs on the host, where the network tests' loopback checks do not run
- **THEN** the summary says that they did not run
