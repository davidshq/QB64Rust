# Proposal

## Why

libqb is this project's own code since the OpenSpec change `own-libqb` (2026-12-10). What it does is held by
the suites alone: 4,762 verification programs, 518 corpus programs and the upstream suite, each compared with
QB64pe's recorded output. Nothing says which parts of libqb those programs reach. The existing coverage
(`tools\coverage\`) counts BASIC statements and the built-ins they name, not libqb's C++ lines.

The libqb cleanup in `TODO.md` is about to move code into new units and remove `static` locals and `goto`s.
A move into a new `.cpp` is never a pure move, so it rests on the suites. Before the cleanup, and before
writing more libqb unit tests, we need to know which of libqb's functions, lines and branches the suites never
run. Those are the places where a refactor can break something unseen, and where a unit test pays.

This is step 1 of three for libqb's tests. The harness exists already: the `check` step `libqb-unit` runs
QB64pe's buffer test (`tests\libqb\`). Step 2 is unit tests where this coverage shows gaps, in the parts the
cleanup moves next. Step 3
is sanitizers and fuzzing of libqb's parsers. Each comes later as a change of its own.

## What Changes

- **A coverage build of libqb.** The compiler takes a new option, `--libqb-coverage`. It builds the program
  against a copy of libqb of its own, compiled with clang's source-based coverage
  (`-fprofile-instr-generate -fcoverage-mapping`). The usual `libqb\` objects, the build cache and the pass
  cache are not touched. Windows only, with the llvm-mingw toolchain, which ships `llvm-profdata`,
  `llvm-cov` and the profile runtime (measured 2026-12-10).
- **The test runner collects libqb's counts.** `run_legacy_tests.py` takes `--libqb-coverage <file>` for the
  corpus, verification and upstream suites. Each run writes raw counts. After the run they are turned into a
  record of the libqb lines and branches that ran, which is appended to the file.
- **A report.** A new tool, `tools\coverage\libqb_coverage.py`, merges the records of any number of runs. It
  reports, for each of libqb's own source files, the lines, branches and functions run and not run, and lists
  the functions no program runs. "Own" means QB64pe's code and this project's, `parts\` included
  (`font.cpp`, `image.cpp`, `audio.cpp`); the third-party libraries vendored there (miniaudio, GLFW,
  FreeType, …) are left out.
- **A `check` step, `libqb-coverage`, run in the suites VM on request.** It runs the three whole suites with
  the coverage build and writes the report. It is not part of `quick`, `full` or `merge`, and it fails only
  when the suites fail or a record cannot be read. There is no threshold.
- **A committed summary.** The step writes `tests\libqb\coverage.md`: the commit it measured, and per file
  the share of lines, branches and functions run. The per-line report stays in `target\`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `testing/coverage`: new requirements for the coverage build of libqb, the runner's `--libqb-coverage`,
  the report of libqb's coverage, and the `libqb-coverage` step and its summary.

## Impact

- **Driver:** `crates\driver\src\main.rs` (the option), `crates\driver\src\compile.rs` and
  `crates\driver\src\build.rs` (the coverage copy of libqb, its objects stamp, its make flags, its build key).
- **Tools:** `tools\legacy_tests\run_legacy_tests.py` (the option and the record of each run), new
  `tools\coverage\libqb_coverage.py` with its tests, `tools\check\steps.py` (the step),
  `tools\check\test_check.py`.
- **Documents:** `tools\coverage\README.md`, `tools\check\README.md`, `docs\LAYOUT.md`, `crates\README.md`
  (the option, in the test commands), and the new `tests\libqb\coverage.md`.
- **Machine time:** one run of the step is the three whole suites of a merge plus about 1 second per run to
  turn its counts into a record, in the VM. It runs only when asked.
- No change to programs, to the generated C++ or to the language reference: the coverage build is a test
  tool, and no BASIC word changes.
