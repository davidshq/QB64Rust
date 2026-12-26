# testing/check-workflow Specification

## Purpose
The one entry point for testing the project: its three layers, what makes a recorded result valid, the order the
runs go in, and the tests that keep the entry point's own cost from growing.

## Requirements

### Requirement: Three layers behind one command
The project SHALL have one command, `check`, with three forms. `check quick` SHALL run the formatting check,
the lints, the workspace's Rust tests, the tests of the Python tools, the check of every file for local paths and
stray control bytes, libqb's C++ unit tests and the slice list. `check full` SHALL run
every suite the project has, the Linux and sandbox families included. `check <path-or-name>` SHALL run only the
tests of the named crate, folder, suite, list or program, with one syntax for every suite.

#### Scenario: The quick layer
- **WHEN** `check quick` runs on a warm build with nothing changed since the last run
- **THEN** it finishes in under 5 minutes and prints each step with its result and its time

#### Scenario: One program by name
- **WHEN** `check v66_a01_varptr_dynamic_owner` runs
- **THEN** only that verification program is compared, and nothing else runs

#### Scenario: One crate
- **WHEN** `check crates/sema` runs
- **THEN** only that crate's tests run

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

### Requirement: Programs that cannot be cached
A program whose result depends on the clock, a device, the network, sound or the desktop SHALL be marked so, and
SHALL run on every `check` that reaches it, never served from a cache.

#### Scenario: A sound program
- **WHEN** a slice program marked as depending on a sound device passed, and the slice list runs again with nothing
  changed
- **THEN** the program runs again

### Requirement: Failures first, then longest first
Every runner of the project SHALL keep a file of each test's last duration and result, and SHALL run the tests
that failed last time first, then the rest by their last duration, longest first.

#### Scenario: A failure is seen early
- **WHEN** a slice program failed on the last run and the list runs again
- **THEN** it is the first program started

### Requirement: Nothing waits on a run
`check` SHALL start a run that takes longer than a minute in the background with its output in a log file under
`target/check/`, and SHALL print where the log is. No hook, gate or tool of the project SHALL refuse a command or
keep a session going because a run has not happened.

#### Scenario: A long run
- **WHEN** `check full` starts
- **THEN** the command returns at once with the log's path, and the runs go on in the background

### Requirement: One run of steps at a time
In one tree, `check` SHALL run steps for one command at a time. A run SHALL hold the lock
`target/check/run.lock`, naming its process, what it runs and when it started. A run in the background SHALL take
the lock over from the command that started it. A second `check` that would run steps SHALL refuse, naming the
run that holds the lock. A lock whose process has ended SHALL be taken over. The refusal is because a run is
going, so it does not conflict with "Nothing waits on a run".

#### Scenario: A second run while one goes
- **WHEN** `check quick` runs in the background and a second `check quick` starts
- **THEN** the second refuses with a line naming the first run's process and start, and the first goes on

#### Scenario: Reading while a run goes
- **WHEN** a run holds the lock and `check status`, `check history` or `check quick --plan` is given
- **THEN** it is not refused, and `status` names the run that holds the lock

#### Scenario: A lock left by a run that ended
- **WHEN** `target/check/run.lock` names a process that has ended, or a process that started after the lock was
  written
- **THEN** the next run takes the lock over, with a line saying so

### Requirement: A failed step's log is kept
Since each step's log is made again by its next run, when a step fails `check` SHALL also copy its log to
`target/check/logs/failed/<step>-<date>_<time>.log`, keep the last 5 of each step, and name the copy under `kept`
in the run's line of `history.jsonl`.

#### Scenario: A step fails and runs again
- **WHEN** a step fails and then passes on the next run
- **THEN** the failed run's log is still in `target/check/logs/failed/`, and the run's history line names it

### Requirement: A running build does not block cargo
On Windows, before each cargo command on the host, `check` SHALL rename each `.exe` of `target/debug` and
`target/release` that a running program holds to `<name>.in-use-<n>` beside it, name it in the step's log, and
copy it back to its own name with its time, so that cargo can replace the copy and a command that builds nothing
leaves the path as it was. It SHALL delete the files renamed before whose program has ended.

#### Scenario: A server left running from target/debug
- **WHEN** `target/debug/qb64rust.exe` runs as a server and `check` runs a cargo step
- **THEN** the file is renamed and the step's log says so, a copy that nothing holds takes its place, cargo can
  write a new `qb64rust.exe`, and the server goes on running; once it has ended, the next cargo step deletes the
  renamed file

#### Scenario: A step that builds nothing
- **WHEN** the same server runs and `check` runs `cargo clippy`
- **THEN** `target/debug/qb64rust.exe` is still there afterwards, the same bytes and time as before

### Requirement: The cost of a check is held by tests
The tests of `check` SHALL assert the set of steps it plans for standard changes: a change of any file plans
the check for local paths; a change of documents alone plans no other step; a change of a suite's list or
recordings plans that suite's new or changed programs only; a change under
one crate plans the quick layer and nothing else; a change of libqb run with `--builtins` plans the programs that
run those built-ins, the lints and Rust tests, and libqb's unit tests; a change to a Python tool outside `tools/check` and the folders
`check`'s tests read plans the Python tools' tests without `check`'s own. A change that makes any of these plan more
SHALL fail a test.

#### Scenario: A tool changed
- **WHEN** the working tree differs from the last passing check only in `tools/diagnostics/old_wording.py`
- **THEN** `check quick` plans `tools` and not `tools-check`

#### Scenario: Documents only
- **WHEN** the working tree differs from the last passing check only under `docs/`
- **THEN** `check quick` plans the check for local paths and nothing else

#### Scenario: Recordings only
- **WHEN** the working tree adds verification programs and their recordings and changes the two lists
- **THEN** `check quick` plans the compare of the new programs, the list check and the check for local paths, and
  nothing else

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

### Requirement: One Linux copy per source tree
The Linux steps SHALL run in a WSL copy that follows one Windows source tree, named from that tree's folder, so
that the checkout and a worktree each have their own. The copy SHALL be brought up to date from the files git
reports changed since the last sync, without a scan of the tree, and from every file compared by content when the
run is forced.

The Linux steps SHALL show nothing on the host's desktop and play nothing on its speakers. Each SHALL run on a
virtual display of its own (Xvfb), with WSLg's Wayland and PulseAudio servers out of reach.

#### Scenario: A window program in a Linux step
- **WHEN** a Linux step runs a program that opens a window or plays a sound
- **THEN** the window opens on the step's virtual display, the host's desktop shows nothing, and the host's
  speakers play nothing

#### Scenario: A worktree's run
- **WHEN** `check full` runs in the worktree `QB64Rust-full`
- **THEN** its Linux steps sync to and run in `~/qb64rust-full`, and the checkout's `~/qb64rust` is untouched

#### Scenario: Nothing changed
- **WHEN** the tree's copy was synced from it and no file changed
- **THEN** the sync gives rsync only the files `git status` reports (the tree's uncommitted edits), scans no
  other file, and finishes in seconds

#### Scenario: An edit undone
- **WHEN** a file was edited at the last sync and the edit is undone before this one
- **THEN** the file is copied again, as it was at the last sync's status list

### Requirement: A run judged again when only the known lists changed
A whole-suite step whose last run, passed or failed, differs from now only in the lists that mark failures as known
(`tools/legacy_tests/known_failures.txt`, a suite's `known.list` or `known.linux.list`) SHALL be planned as a
re-judge of that run's results, not as a run: no program is built or run, and the step's result is the verdict of
the stored results under the lists as they are now. A change of any other input of the step SHALL plan a run.

#### Scenario: A failure made known
- **WHEN** the whole upstream suite failed on two programs, and a row for each is added to `known_failures.txt`
  with nothing else changed
- **THEN** the next `check` plans the step as a re-judge, which passes in seconds without running a program

#### Scenario: Another input changed too
- **WHEN** a known list and a file under `crates/` changed since the step's last run
- **THEN** the step is planned as a run

### Requirement: A step has a place
Each step SHALL run on the host or in the suites VM. A step that builds and runs programs (a list or whole suite of
the runner, the call-site check, the self-build check, the coverage check, the CLI tests) SHALL be able to run in either. Every other
step SHALL run on the host. `--where host` or `--where vm` SHALL choose the place of every step that has a choice.

#### Scenario: One step in the VM
- **WHEN** `check verification --where vm` runs
- **THEN** the build runs on the host and the verification list runs in the suites VM

#### Scenario: A host-only step
- **WHEN** `check quick --where vm` runs
- **THEN** `fmt`, `build`, `clippy`, `clippy-linux`, `nextest`, `lists`, `doc`, `tools`, `tools-check`, `ruff`,
  `repo-check` and `citations` run on the host, and `slice` and `libqb-unit` run in the VM

### Requirement: The place by default
Without `--where`, `check quick` and a step or program named alone SHALL run on the host, and `check full` and
`check merge` SHALL run their steps that have a choice in the suites VM. When the suites VM cannot be used,
`full` and `merge` SHALL run those steps on the host and print one line naming why. With `--where vm` they
SHALL instead fail those steps with that reason.

#### Scenario: A full run on a machine with the VM
- **WHEN** `check full` runs where the suites VM exists
- **THEN** the steps that run programs run in the VM, and no window of theirs appears on the host's screen

#### Scenario: A full run without Hyper-V
- **WHEN** `check full` runs on a machine without Hyper-V
- **THEN** every step runs on the host, and the run's report says once that the suites VM could not be used and why

#### Scenario: The VM asked for but missing
- **WHEN** `check full --where vm` runs where the suites VM was never made
- **THEN** the steps that run programs fail, naming the script that makes the VM, and the host-only steps run

### Requirement: The place is part of a result
A step's record SHALL hold the place it ran in, and its fingerprint SHALL include it. A pass in one place SHALL NOT
stand for a run planned in the other.

#### Scenario: A host pass, then a VM run
- **WHEN** `slice` passed on the host and `check slice --where vm` runs with nothing changed
- **THEN** `slice` runs in the VM

#### Scenario: The status of a step
- **WHEN** `check status` lists a step whose last pass was in the VM
- **THEN** its line says the pass was in the VM

### Requirement: A full run on uncommitted changes
`check full --uncommitted` SHALL run where `check full` would refuse uncommitted changes under `crates/`, `libqb/`
or `tests/`, and its report SHALL say once that it ran on uncommitted changes. `check merge` SHALL refuse the
switch.

#### Scenario: A change tested whole before its commit
- **WHEN** `check full --uncommitted` runs in a tree with an uncommitted change under `crates/`
- **THEN** the run's steps are planned and run, and the report has one line saying the run is on uncommitted changes

#### Scenario: A merge with the switch
- **WHEN** `check merge --uncommitted` runs
- **THEN** it refuses, saying the switch is for `check full` only

### Requirement: A run on the last passing build
`check --keep-build` SHALL keep the build's last pass in place of a new build when the compiler's sources changed
since, and SHALL run the steps that need the build without recording their results. A passing build SHALL record
the SHA-256 of the binary it made, and a failed build SHALL keep the last pass in its record. The switch SHALL
refuse when no pass is recorded with its binary, when the binary is not the one that pass made, and with
`check full`, `check merge`, `--force` and `check build`, which asks for a build.

#### Scenario: Another session's code does not compile
- **WHEN** `check community/<name> --keep-build` runs after the build failed, and the binary is the one the last
  passing build made
- **THEN** the build does not run, the community step runs on that binary, and its record is left as it was

#### Scenario: A binary built since by something else
- **WHEN** the binary's SHA-256 differs from the one the last passing build recorded
- **THEN** the run refuses, saying the binary is not the one that build made

### Requirement: The toolchain fallback is reported
When a `check` run has a step on the host that builds programs, and `qb64rust` there would build with the QB64pe
clone's toolchain rather than an installed one, the run's report SHALL say so in one line naming
`qb64rust toolchain install`. The run SHALL go on.

#### Scenario: A host without the installed toolchain
- **WHEN** `check quick` runs the slice list on a host where `qb64rust toolchain path` names the clone's toolchain
- **THEN** the report has one line saying the builds use the clone's toolchain and how to install the toolchain,
  and the slice list runs

### Requirement: The wasm steps
`check` SHALL have three steps for the wasm target. `wasm-slice` runs `tests\wasm\slice.list` with
`--platform wasm` on the host, in the `full` and `merge` layers. `wasm-verification` runs the verification
suite with `--platform wasm` in the suites VM, in no layer: it runs only when named (user, `DECISIONS.md`
2026-11-20). `wasm-rerun` runs the verification programs named in `tests\wasm\rerun.list` the same way, also
only when named; the list is empty in the repository. Their inputs are the release build's sources, libqb's
copy and edits, the runner and the lists.

#### Scenario: The whole family goes to the VM
- **WHEN** `check wasm-verification --where vm` runs
- **THEN** the suite runs in the suites VM with the SDK found there, and the step's record says `vm`

#### Scenario: Not in the quick layer
- **WHEN** `just quick` plans its steps after a change to a crate
- **THEN** no wasm step is planned

#### Scenario: A list of programs goes to the VM
- **WHEN** `tests\wasm\rerun.list` names 270 programs and `check wasm-rerun --where vm` runs
- **THEN** those 270 programs run for the wasm platform in the suites VM, and no other program runs

#### Scenario: The whole family only when named
- **WHEN** `just full` or `just merge` plans its steps after a change to libqb's copy
- **THEN** `wasm-slice` is planned and `wasm-verification` is not

### Requirement: A wasm step without the SDK
When the Emscripten SDK is not found where a wasm step would run, the step SHALL be reported as not run, with
the reason in one line, and SHALL NOT fail the run. In a `merge` run it SHALL fail.

#### Scenario: A full run on a machine without the SDK
- **WHEN** `just full` runs and `QB64RUST_EMSDK_ROOT` is not set
- **THEN** the report lists `wasm-slice` as not run, with the reason, and the run's result does not depend
  on it

#### Scenario: A merge without the SDK
- **WHEN** `just merge` runs and the SDK is not found
- **THEN** `wasm-slice` fails with the reason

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

### Requirement: A word when the runner changed and its pass version did not
`check` SHALL record, with the date of a whole suite's last uncached run, the hash of `run_legacy_tests.py` and
the value of its `RUNNER_PASS_VERSION`. When the file differs from the one recorded and the version is the same,
the line of the last uncached run SHALL say so, and say to raise the version if the change alters how a program is
built, run or judged. It SHALL say nothing when the version was raised. It SHALL NOT refuse a run or change what
is planned.

#### Scenario: The runner was edited after the uncached run
- **WHEN** `check merge` starts, and `run_legacy_tests.py` changed since `corpus-whole` last ran every program,
  with `RUNNER_PASS_VERSION` as it was
- **THEN** the line names the runner and the version, and the merge goes on with the pass cache

#### Scenario: The version was raised
- **WHEN** `check merge` starts after `RUNNER_PASS_VERSION` was raised
- **THEN** the line says nothing of the runner, since no pass the old runner gave is served

### Requirement: The sanitizer step
The full layer SHALL have a step `sanitize` that runs, in the suites VM, every verification program whose
`.divergences` sidecar names D-085, the programs that run with a language extension on, each built with
`qb64rust --sanitize address`. The runner SHALL select them with `--divergence D-085`, so a new such program
joins the step with no list to edit. A program SHALL give its expected output, and the step SHALL fail when
AddressSanitizer reports anything, also for a program whose output was as expected. Each report SHALL be kept
as a file `sanitizer.<process>` in the step's results folder, and the step's log SHALL name each with its
error and hold its whole text, since the VM's copy of the file stays there. The step SHALL not use the pass
cache, and its results SHALL not stand for a run of a pass list.

#### Scenario: A list item is used after it was freed
- **WHEN** the code generator writes C++ that reads a list item's memory after the list freed it, and a
  program of the step runs that statement
- **THEN** the step fails, and its log names the report file and `heap-use-after-free`

#### Scenario: A new extension program
- **WHEN** a verification program with a `$EXTENSIONS` line and its D-085 sidecar is added
- **THEN** the next run of `sanitize` builds and runs it with no other edit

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
