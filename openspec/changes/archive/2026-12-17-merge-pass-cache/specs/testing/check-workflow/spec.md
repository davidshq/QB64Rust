# Spec Delta

## MODIFIED Requirements

### Requirement: The merge into main
`check merge` SHALL run, with the pass cache, every step of `check full` but the pass lists that its whole
suites stand for, and the steps of the merge: the known lists and the old wording table regenerated before the
build, the wording held to its recordings, the corpus, compile and verification suites run whole with their
coverage records written, each pass list held to its whole suite's results, the built-ins' list held to the
records, the demand reports, the count blocks (failing when one is left as it is) and the three suites whole on
Linux, in a copy brought up to date by content at the tree's first merge and under `--force`, and from the files
git reports changed once an earlier merge's sync of that tree passed. A step's result SHALL stand for a later `check merge` only when it
passed in an earlier `check merge` and its fingerprint is unchanged; a whole suite of an earlier `check merge`
whose inputs differ only in the known lists SHALL be re-judged. Like `check full`, it SHALL refuse a checkout with
uncommitted changes under `crates/`, `libqb/` or `tests/`.

#### Scenario: The coverage records are of the merge
- **WHEN** `check merge` passes
- **THEN** `target/coverage/merge` holds the records of the three whole suites of that commit, which `check
  quick`'s libqb narrowing reads, the records of the programs served from the pass cache included

#### Scenario: A change that leaves most programs' C++ as it was
- **WHEN** `check merge` passed, a fix under `crates/` changes the C++ of 3 programs of the verification suite, and
  `check merge` runs at the fix's commit
- **THEN** the whole verification suite is planned, those 3 programs and the `.external` ones are built and run,
  and the others are reported as passed before

#### Scenario: The exact copy
- **WHEN** `check --force` runs the Linux sync, or `check merge` runs it in a tree with no passed sync of an earlier
  merge
- **THEN** every file of the copy is compared by content, whatever its size and time

#### Scenario: The copy after an earlier merge
- **WHEN** `check merge` runs the Linux sync in a tree whose earlier merge's sync passed
- **THEN** the sync copies the files git reports changed since, in seconds

#### Scenario: A merge again after a fix to its lists
- **WHEN** `check merge` failed on a whole suite, the fix adds rows to a known list and is committed, and `check
  merge` runs in the worktree at the new commit
- **THEN** the steps that passed in the first `check merge` with unchanged fingerprints stand, the failed suite is
  re-judged, and the count blocks are written again

### Requirement: A result is valid by its inputs
Each step SHALL record, with its result, a fingerprint of every input the step reads: the compiler binary, libqb's
sources and edits, the toolchain, the runner, the lists and the files of the suite. The result SHALL stand while
every input's fingerprint matches, whatever commit, branch or working-tree state the repository is in. A failed
result SHALL never stand for a later run. `check --force` SHALL run every step again, and every program of a step
that uses the pass cache, on Windows and on Linux.

#### Scenario: A commit changes nothing
- **WHEN** every step of `check quick` passed, then the user commits, and `check quick` runs again
- **THEN** no step runs again, and each is reported as standing with the time of its last run

#### Scenario: An input changed
- **WHEN** a file under `crates/sema` changes after `check quick` passed
- **THEN** the next `check quick` runs the lints and the Rust tests again, and the slice list, and reports which
  input changed

#### Scenario: A failure never stands
- **WHEN** a step failed and `check quick` runs again with nothing changed
- **THEN** the step runs again

#### Scenario: A forced run on Linux
- **WHEN** the Linux slice passed with the pass cache and `check full --force` runs with nothing changed
- **THEN** every program of the Linux slice is built and run

## ADDED Requirements

### Requirement: The date of the last uncached run
`check` SHALL record, for each whole suite, when it last ran every program to the end, with failures or without.
`check merge`, and `check status` in a tree where a merge ran, SHALL print the oldest of those dates for the tree. When a whole suite has none, or its date is more than
30 days old, the line SHALL say that an uncached run is due and name the command. It SHALL NOT refuse a run or
change what is planned.

#### Scenario: An uncached run is due
- **WHEN** `check merge` starts and `linux-verification` last ran every program 34 days ago
- **THEN** a line gives that date, says an uncached run is due and names `just merge --force`, and the merge goes on

#### Scenario: A merge that used the cache
- **WHEN** `check merge` passes and served programs from the pass cache
- **THEN** the dates are as they were before it

#### Scenario: A forced merge with a failure
- **WHEN** `check merge --force` runs every program of `corpus-whole` and one fails
- **THEN** the step fails, its date is the start of that run, and the next merge runs the failed program again

### Requirement: A need that only orders steps
A step MAY name a need that only orders it: it SHALL run after that need, and SHALL not run when the need failed,
but the need's fingerprint SHALL NOT be part of its own. The Linux sync SHALL be such a need of every Linux step.
A test SHALL hold each input of a Linux step to be an input of the sync, so that a changed file is copied before
the step reads it.

#### Scenario: A known list for Linux changed
- **WHEN** a merge's only failure was `linux-verification`, and the fix changes
  `tests/verification/known.linux.list` alone
- **THEN** the next `check merge` runs the sync, re-judges `linux-verification`, and `linux-corpus` and
  `linux-upstream` stand

#### Scenario: A file the sync does not name
- **WHEN** a file outside the sync's inputs is added to the inputs of `linux-tier1`
- **THEN** a test of `check` fails, naming the step and the file

### Requirement: A snapshot runs only the tests that read it
A change of a snapshot of the Rust tests SHALL NOT plan a step that runs only ignored tests. A test SHALL fail
when a snapshot's `source:` line is missing, or names a test file that holds an ignored test.

#### Scenario: A snapshot of the front end's tests
- **WHEN** only `crates/driver/tests/it/snapshots/strings_in_if_errors.check-fail.snap` changed after a merge passed
- **THEN** the next `check merge` runs `nextest`, and `cli` and `format-rewrites` stand

#### Scenario: A snapshot in a file with ignored tests
- **WHEN** a snapshot is added whose `source:` line names `crates/driver/tests/it/cli.rs`
- **THEN** a test of `check` fails and names the snapshot

### Requirement: A failed test of the CLI step runs once more
When the step `cli` fails with at most three failed tests named in its log, `check` SHALL run those tests
once more, in the same place. The step SHALL pass when they pass, and its record and report line SHALL name
them. It SHALL fail when one fails again, when more than three failed, or when its log names no failed test.

#### Scenario: A debugger test that failed under load
- **WHEN** `cli` fails in a merge on `cli::collection_program_other_builds` alone, and that test passes when
  run again
- **THEN** the step passes, and its report line names `cli::collection_program_other_builds` as run again

#### Scenario: A test that fails twice
- **WHEN** a failed test of `cli` fails again when run once more
- **THEN** the step fails

#### Scenario: Many failures
- **WHEN** `cli` fails with four failed tests
- **THEN** nothing runs again and the step fails
