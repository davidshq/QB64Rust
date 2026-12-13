# Tasks

Standing rules: AGENTS.md. No libqb code changes in this change: only comments (design D2), so every step
but the comments leaves libqb's sources as they are.

## 1. The determinism test (design D6)

- [x] 1.1 Build `libqb.cpp`'s object twice, in two scratch copies of `libqb\` under `target\scratch\`, with
  the toolchain and the flags of a plain program's build, and compare the bytes. Do the same for the objects
  of `libqb\src` and for one `parts\` archive. Then change only a comment in `libqb.cpp` in one copy and
  compare again. Verify: the objects and the archive are the same bytes each time, and the result is written
  into design D6. If any differ, stop and put D6 to the user again before going on. (They differed in the
  COFF time stamp; the user chose `-mno-incremental-linker-compatible`, which the driver now passes on
  Windows, and then all 76 were the same; `make_line_of_each_platform` tests the flag.)

## 2. The reasons of the edit files (design D2)

- [x] 2.1 Read the header of each of the 124 files of `tools\libqb\edits\`. For each, or each group with one
  reason (such as `atomic-thread-flags-*`), find the record that already says why: a
  `DIVERGENCES-QB64PE.md` row, a `DECISIONS.md` row or an `UPSTREAM.md` entry. Where there is none, write a
  comment of one to three lines starting `QB64Rust:` at the edited place in `libqb\`. Write the table of
  edits and where each reason went into a scratch file under `target\scratch\`, for task 2.2. Verify: every
  edit file is in the table, with a record or a comment.
- [x] 2.2 Rewrite each reference to an edit file by name so that it names the libqb file and function:
  `DIVERGENCES-QB64PE.md` (22), `UPSTREAM.md` (15), `tools\screen\README.md`,
  `crates\codegen-cpp\src\call_trace.rs` (a comment), and the reference pages `_fullscreen.md`, `_os-str.md`,
  `_windowhasfocus.md` and the chapter `wasm-target.md`; then `tools\reference\reference.py render` and
  `--check`. The archived documents under `docs\archived\` and `studies\archive\` stay as they are. Verify: a
  search for `tools\libqb\edits` and `tools/libqb/edits` finds only archived files and this change.

## 3. Removing the copy (design D1, D3, D4, D8)

- [x] 3.1 Remove `tools\libqb\copy_libqb.py`, `test_copy_libqb.py`, `edits\` and `own\` with `git rm` (ask
  first: it touches the index). Remove the `libqb-copy` step and the `tools/libqb/edits/**` and
  `tools/libqb/own/**` inputs from `tools\check\steps.py`, and update `tools\check\test_check.py`. Point the
  test `the_libqb_table_is_the_one_of_cp437` in `crates\codegen-cpp\src\text.rs` at
  `libqb\internal\c\libqb\src\qb64rust-utf8.cpp`. Verify: `python -m pytest tools/check` passes;
  `cargo test -p qb64rust-codegen-cpp`; the plan of `check quick` lists no `libqb-copy`.
- [x] 3.2 Rewrite `libqb\SOURCE.md` as design D3 says. Update `crates\README.md`'s sentence about
  `copy_libqb.py`. Verify: `SOURCE.md` names `16f629784e` and `COPYING.txt`, and lists no edit file.
- [x] 3.3 Turn `d086-macos-software-renderer.edit` into `tools\macos\d086-macos-software-renderer.patch`,
  apply it in `tools\macos\build_qb64pe.sh` with `git apply`, remove `tools\macos\apply_edits.py`, and fix
  the comment in `.github\workflows\rust.yml`. Verify: `git apply --check` of the patch on a fresh checkout
  of `..\QB64pe` at `16f629784e`, in a scratch worktree, passes.
- [x] 3.4 Take `libqb\*` out of `THIRD_PARTY` in `tools\repo_check\check_repo.py`. Run it, and list each
  finding in QB64pe's text as a known finding, one line each. Verify: `check_repo.py` passes, and its tests
  have a case where a new private path under `libqb\` fails.
- [x] 3.5 Record in `DECISIONS.md` that the edit files, `copy_libqb.py` and its check are removed and libqb is
  edited directly, and that the pass cache keys on the compiled libqb (this change, user 2026-12-09). Update
  `docs\LAYOUT.md`'s rows for `libqb\`, `tools\libqb\` and `tools\macos\`. Verify: `check_repo.py` passes.

## 4. The pass cache keys on the compiled libqb (design D6)

- [x] 4.1 In `crates\driver\src\build.rs`, make `--print-build-inputs` print a second line: the hash of the
  libqb objects and archives the program's link takes for its make flags (built when missing, as its own
  build would), of `qbx.cpp` and the libqb headers it includes for those flags (the compiler's `-MM` list),
  and of libqb's makefiles. Verify: driver tests beside the `build_key_follows_*` ones: the hash is the same
  after a comment in `libqb.cpp`, and differs after a changed constant in `libqb.cpp`, a comment in a header
  `qbx.cpp` includes, a change in `libqb\Makefile`, and a change in a `parts\` source for a program with that
  feature but not for one without it; `cargo test -p qb64rust-driver`.
- [x] 4.2 In `tools\legacy_tests\run_legacy_tests.py`, read the second line in `build_inputs` (the driver
  remembers it, design D6), take `libqb_digest` out of `run_inputs`, and raise `RUNNER_PASS_VERSION`. Update
  the docstrings and `tools\legacy_tests\README.md` where they say the key takes libqb's files. Verify: the
  runner's tests; then on the host, `check slice` twice with a comment added to `libqb.cpp` between them:
  the second run serves every program from the cache, and its time is written into design D6.
- [x] 4.3 Edit the merged specs' wording through this change's deltas (`testing/golden-corpus`,
  `testing/verification-suite`); nothing else says the key takes libqb's sources. Verify: a search of
  `openspec\specs` for "libqb's sources and edits" finds nothing once the change is archived (checked at
  archive).

## 5. The quick check and `--builtins` (design D5, D7)

- [x] 5.1 Write `tools\libqb\same.py`: the units from the makefiles of both trees, the base written with
  `git archive` to `target\libqb-same\base\`, the flags from `make -n`, two feature sets, `-D__LINE__=0
  -D__FILE__="libqb" -Wno-builtin-macro-redefined -P`, `qbx.cpp` with the generated files of
  `tests\corpus\slice\s01_literals.bas`, units preprocessed in parallel, exit status 0, 1 or 2. Docstrings
  on every function. Verify: its tests in `tools\libqb\test_same.py` on a small tree of their own cover an
  array moved into a header (same), a function moved into a new unit (different), a changed constant
  (different, naming the unit and line), a changed comment (same), a new log call (different), and a missing
  toolchain (status 2); run against `HEAD` on the comments of task 2.1, it says "same".
- [x] 5.2 Make `same.py` run in WSL on the Linux steps' copy of the tree, through the same entry that
  `check`'s Linux steps use. Verify: a change inside `#ifdef QB64_LINUX` of a test tree is "same" on Windows
  and "different" in WSL.
- [x] 5.3 In `tools\check\check.py`, replace `libqb_builtins`'s reading of edit files with
  `--builtins "<names>"`. Update `tools\check\README.md`'s paragraph on narrowing. Verify: tests in
  `tools\check\test_check.py` for each case of the delta spec `testing/check-workflow`: `--builtins PRINT`
  plans the programs holding `PRINT`, a libqb change without it plans the whole slice, and `--builtins` with
  no coverage records says it is ignored.

## 6. `utf8-screen` (design D9)

- [x] 6.1 Rewrite the parts of `openspec\changes\utf8-screen\` that say libqb changes are edit files: the
  header of `tasks.md`, task 2.1's wording where it is not yet done, design D8 and the line in its "Context",
  its proposal, and its delta spec of `compiler/pipeline`. Verify: `openspec validate utf8-screen` passes, and
  a search of that change for `edit file` and `copy_libqb` finds only what describes the done task 2.1.

## 7. Closing

- [x] 7.1 Remove option C's item from `TODO.md`, and update `STATUS.md`'s "Next". Run `just quick`. Verify:
  it passes.
- [x] 7.2 Run `verification` once in the suites VM (`check verification --where vm`), since the switch is
  the base of every later libqb refactor. Verify: it passes, or each failure is shown to pass when run alone.
  (Left to `just merge`, which runs `verification` whole before the next merge into `main`; the user agreed
  on 2026-12-09, since a run now would only move the same 44 minutes of the suites VM earlier.)
