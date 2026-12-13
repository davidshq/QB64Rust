# Tasks

Standing rules: AGENTS.md. No libqb source changes, unless task 3.1 finds that window programs write no counts.

## 1. The coverage build (design D1, D2)

- [x] 1.1 Generalize `sync_wasm_libqb` in `crates\driver\src\build.rs` into `sync_libqb_copy`, used by the wasm
  tree and by the new coverage copy (`target\libqb-coverage\`, or `QB64RUST_LIBQB_COVERAGE_ROOT`). Verify: the
  existing sync tests pass for both, run by `cargo test -p qb64rust-driver`.
- [x] 1.2 Add the compiler option `--libqb-coverage` (`main.rs`, `compile.rs`): on Windows it builds in the
  coverage copy, with `-fprofile-instr-generate -fcoverage-mapping` added to `CXXFLAGS_EXTRA` and
  `CFLAGS_EXTRA` after `WINDOWS_REPRO_FLAGS`, and its own first line of `objects_stamp`; elsewhere it stops
  with the Windows-only message. Verify: unit tests of the make line and the stamp beside
  `make_line_of_each_platform`.
- [x] 1.3 Test that the build key of a coverage build differs from an ordinary build's of the same program,
  beside the `build_key_follows_*` tests. Verify: the test passes, and fails when the coverage copy's stamp
  is made equal to the ordinary one.
- [x] 1.4 Build and run `tests\corpus\slice\s01_literals.bas` with `--libqb-coverage` and
  `LLVM_PROFILE_FILE` set, then build it again without the option. Verify: the output equals its recording, a
  counts file is written, and the second build's executable writes none. Add the option to `crates\README.md`'s
  test commands.

## 2. The runner's records and the report (design D3, D4)

- [x] 2.1 Write the lcov reader in `tools\coverage\` (a module the runner and the report both import): keep
  `libqb/internal/c/` but not the third-party list (design D3, from `libqb\licenses\README.md`), cut paths to
  `internal/c/…`, keep lines and branches run, and the set of counted lines once per hash. With tests from a
  small lcov fixture with no local paths, and a test that every folder of the list exists. Verify: `python -m
  unittest discover -s tools/coverage -p "test_*.py"`.
- [x] 2.2 Add `--libqb-coverage <file>` to `tools\legacy_tests\run_legacy_tests.py` for the corpus,
  verification and upstream suites: the compile flag, `LLVM_PROFILE_FILE=<results>/<tag>-%p.profraw` per run,
  the conversion and the append after each run under a lock, the raw files removed, a record without counts
  for a run that wrote none, refusal with `--record` and the pass cache. Verify: the runner's tests, and a run
  of three slice programs named one by one on the host.
- [x] 2.3 Write `tools\coverage\libqb_coverage.py`: merge records (functions from their `FN` and `FNDA`
  lines, design D4), demangle the names, write the per-line report to `target\coverage\libqb\` and the summary to
  `tests\libqb\coverage.md`. With tests (`test_libqb_coverage.py`) for the spec's scenarios: two programs
  merged, third-party code left out, `parts/video/font/font.cpp` kept, a record without counts. Verify: the tests pass, and the report of task 2.2's
  three runs names no local path (`tools\repo_check\check_repo.py --untracked`).

## 3. The step and its first run (design D5)

- [x] 3.1 In the VM, run five programs of `tests\corpus\screen` and five of `verification` that use a window,
  with `--libqb-coverage`, and compare their time with an ordinary run. Verify: each writes counts and passes.
  If window programs write none, stop and bring the exit path to the user before going on (design, Risks).
- [x] 3.2 Add the step `libqb-coverage` to `tools\check\steps.py`, in no layer, VM only, and its line in
  `tools\check\README.md`. Verify: `tools\check\test_check.py`.
- [x] 3.3 Say how long the run will take, then run `check libqb-coverage --where vm`. Verify: the step passes,
  `tests\libqb\coverage.md` is written, and its numbers are read and checked against two files by hand (one
  high, one low) in the per-line report.
- [x] 3.4 Update `tools\coverage\README.md`, `docs\LAYOUT.md` (the new tool, the copy under `target\`, the
  summary), add a `DECISIONS.md` row for the step and the committed summary, and update `STATUS.md`'s "Next".
  Verify: `just quick` in the background.
