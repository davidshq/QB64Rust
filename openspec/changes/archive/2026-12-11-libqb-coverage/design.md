# Design

## Context

See `proposal.md` for why. What exists:

- **libqb is built by its `Makefile`**, run by the driver (`make_command` in `crates\driver\src\build.rs`). The
  driver passes `CXXFLAGS_EXTRA` and `CFLAGS_EXTRA` itself (`toolchain_make_args`: `WINDOWS_REPRO_FLAGS` on
  Windows). Objects are built once per copy of libqb and per set of make flags, and `objects.stamp` says what
  they were built with (`objects_stamp`). The `Makefile` compiles every object and links the executable with
  `$(CXXFLAGS)`, so a flag added there reaches libqb, the program's `qbx.cpp`, and the link.
- **A second copy of libqb already exists for the wasm target**: `sync_wasm_libqb` keeps `target\wasm\libqb` in
  step with `libqb\`, copying changed sources and keeping its own objects.
- **The BASIC coverage** (`--coverage`, `codegen-cpp\src\coverage.rs`) writes counters into the generated C++.
  The runner sets `QB64RUST_COVERAGE` per run and appends the run's counts to one file under a lock
  (`coverage_env` and the code after it in `tools\legacy_tests\run_legacy_tests.py`).

Measured on 2026-12-10, in a scratch copy of libqb whose `Makefile` added
`-fprofile-instr-generate -fcoverage-mapping`:

- The llvm-mingw toolchain the compiler installs (LLVM 23.1.2) holds `llvm-profdata.exe`, `llvm-cov.exe` and
  `lib\clang\23\lib\windows\libclang_rt.profile-x86_64.a`. Nothing more needs installing.
- `tests\corpus\slice\s01_literals.bas` built against it in 1 minute 25 seconds, libqb's objects included. Its
  output equaled its recording. It wrote a 386 KB raw counts file.
- `llvm-profdata merge -sparse` of that file took 0.5 seconds, and `llvm-cov export -format=lcov` took 0.5
  seconds. The export covered 121 source files with 52,788 lines; 3,220 of them ran.
- `llvm-cov` read the mapping from libqb's object files as well as from the executable.
- The export names files by absolute path (`C:/…/libqb/internal/c/libqb-cpp/colors.cpp`).
- libqb ends a program with `exit()`, which writes the counts. The only `_exit` calls are in a forked child of
  `SHELL` on POSIX systems (`shell.cpp`).

From clang's documentation ([Source-based Code Coverage](https://clang.llvm.org/docs/SourceBasedCodeCoverage.html)):
`%p` in `LLVM_PROFILE_FILE` names the file by process id, so processes do not overwrite each other's counts.
From the [Clang User's Manual](https://clang.llvm.org/docs/UsersManual.html): the default counter update is not
atomic, so counts can be wrong under thread contention. From the
[llvm-cov guide](https://llvm.org/docs/CommandGuide/llvm-cov.html): further binaries go with `-object`. A
[thread on the LLVM forum](https://discourse.llvm.org/t/coverage-from-multiple-test-executables/81024) reports
that with several binaries in one call, functions in headers could show as not run depending on their order,
and advises exporting lcov per binary and merging that. Whether raw counts of different binaries can be merged
by `llvm-profdata` is not documented in what was found; this design does not need it (D3).

## Goals / Non-Goals

**Goals:**
- Know, per libqb file, function, line and branch, what the three suites run.
- Leave ordinary builds, the build cache and the pass cache exactly as they are.

**Non-Goals:**
- Linux and macOS. Code under their `#ifdef`s is not compiled on Windows, so it has no mapping and is not
  counted. A Linux run can come later through `tools\linux\` if wanted.
- A threshold, or a gate in `merge`.
- The wasm target, the `community` family and the game ports.
- How many times a line ran. Only run or not run is reported (counts are not atomic, above).

## Decisions

### D1. clang's source-based coverage, not gcov

The toolchain is llvm-mingw's clang, which ships everything source-based coverage needs (Context). Its
regions and branches map to the source as written, macros included. gcov needs a GCC toolchain this project
does not use on Windows.

*Where:* the flags in `crates\driver\src\build.rs` (`toolchain_make_args` takes whether the build counts).

### D2. A copy of libqb of its own, `target\libqb-coverage\`

The coverage build needs libqb's objects compiled with the coverage flags. In `libqb\` they would replace the
usual objects, and every switch between a coverage build and an ordinary one would rebuild all of libqb. So the
coverage build gets its own copy, kept as the wasm tree is: `sync_wasm_libqb` becomes `sync_libqb_copy`, used
by both, and the copy is `target\libqb-coverage\` of the checkout, or `QB64RUST_LIBQB_COVERAGE_ROOT` when set.

`objects_stamp` gets a first line of its own for the copy (`qb64rust libqb objects 1: coverage …`). The build
key reads the stamp of the copy it builds in, so a coverage build never takes an ordinary build's executable
from the build cache, nor the other way round. A test beside the `build_key_follows_*` tests holds that.

*Alternative:* a make variable that names the objects differently inside `libqb\`. It touches the `Makefile`'s
object rules and every name derived from them; a separate copy touches nothing of the ordinary build.

*Where:* `crates\driver\src\build.rs` (`sync_libqb_copy`, `objects_stamp`, `Roots`), `compile.rs` (choosing the
copy), `main.rs` (the option, Windows only).

### D3. Each run is turned into a record by itself

After each run the runner calls `llvm-profdata merge -sparse` on the run's raw files (one per process, `%p`) and
`llvm-cov export -format=lcov` against the run's own executable. From the lcov it keeps the files under the
copy's `internal/c/` that are not third-party code, cuts each path to start at `internal/c/`, and appends a
record: the program, and per file the lines, branches and functions that ran. The raw files are then removed.

Third-party code is named by one list in the lcov reader's module, which the runner and the report both read.
`parts\` is not third-party as a whole: it mixes QB64pe's own files, such as `video\font\font.cpp` (where
D-095 and `utf8-screen` changed libqb), `video\image\image.cpp`, `audio\audio.cpp`, `gui\gui.cpp` and
`data\compression.cpp`, with the libraries vendored beside them. The list names those libraries' folders and
files, taken from the components `libqb\licenses\README.md` lists: for example `audio\miniaudio\`,
`audio\extras\*\`, `core\glfw\`, `core\glad\`, `video\font\freetype\`, `video\image\stb\`, and single files
such as `data\miniz.c` and `gui\tinyfiledialogs.c`. A test holds that every folder of the list exists, so a
library that moves cannot drop out of the list silently.

A record also holds the file's lines and branches that did not run, but only the first time a set of them is
seen: the runner hashes the set of counted lines of each file and writes the set once per hash. libqb is built
in several variants (`libqb_make_<flags>.o`, one per set of `DEPENDENCY_*` flags), and the hash keeps the
record small while the report still knows every variant's lines.

*Alternative:* merge all raw files of a suite into one `.profdata` and export once against the copy's objects.
It is faster, but it rests on two things not shown: that `llvm-profdata` merges raw counts of different
executables, and that `llvm-cov` with several objects counts header functions right (the forum thread above).
Per-run conversion costs about 1 second per run (Context). Over the three suites' runs, on 8 jobs, that is about
ten minutes.

`--libqb-coverage` and `--coverage` may be given together; the records go to their own files.

*Where:* `tools\legacy_tests\run_legacy_tests.py` (beside `coverage_env`, and in the compile line's flags),
with the lcov reading in a module of `tools\coverage\` that both the runner and the report import.

### D4. The report merges lcov records in Python

`tools\coverage\libqb_coverage.py` reads records, and takes a line, branch or function as run when any record
has it run. Functions come from the same per-run lcov, its `FN` and `FNDA` lines (measured 2026-12-10), so each
variant's functions are counted and no second export is needed; names are demangled with the toolchain's
`llvm-cxxfilt`. It writes the per-line report to `target\coverage\libqb\` and the summary of D5.

*Where:* `tools\coverage\libqb_lcov.py` (reading lcov, the records, the merge; its tests `test_libqb_lcov.py`),
`tools\coverage\libqb_coverage.py` (the report; its tests `test_libqb_coverage.py`).

### D5. A step on request, and a committed summary

The step `libqb-coverage` runs in the suites VM (`--where vm`, as large runs do) and is in no layer. Its first
run, on 2026-12-10, took 94 minutes: 28 for the corpus, 11 for the upstream suite, 53 for verification, and 2
to start the VM and copy the tree in. Each program took about 1.7 times as long as in an ordinary run, and the
pass cache does not apply, so every program runs. So it runs when someone wants the answer: before a batch of
the libqb cleanup, or when unit tests are planned.

`tests\libqb\coverage.md` is committed so that a session can read the answer without a run. It holds only the
summary: the commit, the number of runs and of runs without counts, and one row per file. The per-line report
stays in `target\`. When a suite's run fails, the summary is still written, and it names that suite, since its
counts may be partial.

The VM's copy of the tree has no `.git`, so `check` gives every VM step the host's commit in
`QB64RUST_TREE_COMMIT`, with "+ changes" when the tree differs from it, untracked files included.

A second step, `libqb-coverage-rerun`, runs only the programs of `tests\libqb\coverage-rerun.list` and writes no
summary: a check of what a change can touch, as `wasm-rerun` is for the wasm family.

*Where:* `tools\check\steps.py`, `tools\check\check.py` (`tree_commit`), `tools\check\README.md`.

### Panel

- **Pragmatic engineer:** run on request is right. A gate on a number would push people to write tests for
  the number.
- **QB64 engineer:** most of what a refactor can break silently is the screen and graphics code, which the
  screen programs reach. The report will show that they do, and where they do not.
- **Compiler/languages engineer:** the per-variant hash matters: `libqb.cpp` compiled with and without
  `DEPENDENCY_CONSOLE_ONLY` has different lines, and a report from one variant would call the other's lines
  unreachable.
- **Rust engineer:** sharing `sync_wasm_libqb` as `sync_libqb_copy` keeps one copying routine with its tests.
- **Test engineer:** the build-key test of D2 is the one that matters. A coverage executable served to an
  ordinary run would change no output, but it would write counts files into programs' folders.

## Risks / Trade-offs

- [A window program may not reach `exit()`] → measured in task 3.1: five `tests\corpus\screen` programs and five
  verification window programs each wrote counts, on the host and in the VM. A run that writes none still gets
  a record that says so (the spec).
- [Counting makes programs slower and some miss their timeout] → measured in task 3.1 on the same ten programs,
  on the host with warm build caches: 13.6 s with counting, 13.9 s without, the conversion included. The cost is
  the first build of each libqb variant with the coverage flags, about 30 s to 1.5 min each. In the VM every run
  pays it again for every variant, since the coverage copy is under `target\`, which is not copied in.
- [A program's own folder gets `default.profraw`] → cannot come from a test run: the runner gives every run
  `LLVM_PROFILE_FILE`, and a process the program starts inherits it. A coverage build run by hand without it
  would write one; nothing checks for it.
- [Raw files fill the disk] → each run's files are removed once its record is written.

## Migration Plan

Nothing to migrate: new option, new step. Removal is deleting them.
