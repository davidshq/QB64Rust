# Proposal

## Why

`libqb\` is a copy of QB64pe's runtime at commit `16f629784e`. `tools\libqb\copy_libqb.py` writes it, and
`--check` holds every file to QB64pe's bytes, except for the changes made through edit files
(`tools\libqb\edits\*.edit`, 124 of them) and this project's own files (`tools\libqb\own\`). On 2026-12-09
the user dropped the rule that the copy stays QB64pe's byte for byte, and chose option C: libqb becomes this
project's own C++ code, with the same ABI (`DECISIONS.md`).

An edit file has to quote the exact lines it replaces, and those lines must occur exactly once. That works
for small fixes. It does not work for splitting `libqb.cpp` (25,664 lines) into modules, removing its 892
`static` locals and 628 `goto`s, or cleaning up the shared globals that `studies\03` §9.2 lists. Moving the
two font arrays out of `libqb.cpp` took one edit file holding 1,593 quoted lines.

## What Changes

- **libqb is edited directly.** The files under `libqb\` are the source. The edit files, the own-files
  folder, `copy_libqb.py` and its `--check` are removed. The `libqb-copy` step of `check` goes with them.
- **The ABI stays the same.** The generated C++ and `qbx.cpp` call libqb as they do today, so
  `crates\codegen-cpp` does not change. Programs behave as before: the suites' recordings hold them to it.
- **Why each existing change was made stays written down.** An edit file's header says why. Before the edit
  files go, each reason is checked to be in a record (a `DIVERGENCES-QB64PE.md` row, a `DECISIONS.md` row
  or an `UPSTREAM.md` entry), or it moves into a comment at the place in libqb it explains. References to
  edit files by name in documents and code comments are rewritten to name the libqb file and function.
- **`libqb\SOURCE.md` says where libqb came from**: QB64pe's commit `16f629784e`, its MIT license, and that
  the code is this project's since this change. Its generated list of edits and own files goes.
- **The pass cache keys on the compiled libqb, not on its source files** (user, 2026-12-09). A program that
  passed is not built or run again while the libqb objects it links are the same bytes, and the files
  `qbx.cpp` reads are unchanged. A comment, a reformat or a block moved into a header no longer runs every
  program again; a change of behavior still does. This is how Bazel and Go's test cache decide too.
- **A quick check while working.** A new tool, `same.py`, runs libqb's sources through the C++ preprocessor
  before and after a change and compares the text, in seconds and before any build. It says whether a
  refactor step changed any code.
- **Narrowing by built-ins becomes a `check` option.** Today an edit file's `builtins:` line lets `check
  quick` run only the programs that use those built-ins. Without edit files, `check quick --builtins
  "PRINT _PRINTSTRING"` says the same.
- **The macOS build of QB64pe keeps its one fix as a patch file.** `tools\macos\build_qb64pe.sh` applies
  `d086-macos-software-renderer.edit` to a QB64pe checkout through `tools\macos\apply_edits.py`. That edit
  becomes a `git apply` patch, and `apply_edits.py` goes.
- **The open change `utf8-screen` edits libqb directly.** Its design says every libqb change is an edit
  file (D8); that part is rewritten.

Not in this change: the refactors themselves (splitting `libqb.cpp`, removing `static` locals and `goto`s),
and linking only the code a program reaches. Each refactor comes later, as a direct change or a change of
its own, tested with the cache key and the quick check of this one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `compiler/pipeline`: the requirement "The copy of libqb equals the reference commit" is replaced by one
  saying that libqb is this project's code, derived from QB64pe's `16f629784e`, with its origin and license
  in `SOURCE.md`.
- `testing/check-workflow`: narrowing a libqb change to the programs of some built-ins comes from the
  `--builtins` option instead of edit files.
- `testing/golden-corpus`: the pass caches of the corpus and compile suites key on the compiled libqb a
  program links, instead of libqb's sources and edits.
- `testing/verification-suite`: the compare's pass cache keys the same way.

## Impact

- **Removed:** `tools\libqb\copy_libqb.py`, `tools\libqb\test_copy_libqb.py`, `tools\libqb\edits\` (124
  files), `tools\libqb\own\` (3 files, already copied into `libqb\`), `tools\macos\apply_edits.py`.
- **Changed tools:** `tools\check\steps.py` (the `libqb-copy` step and the `LIBQB` inputs),
  `tools\check\check.py` (`libqb_builtins` and the new option), `tools\check\test_check.py`,
  `tools\legacy_tests\run_legacy_tests.py` (`run_inputs`, `build_inputs`, `libqb_digest`),
  `tools\repo_check\check_repo.py` (libqb is no longer third-party), `tools\macos\build_qb64pe.sh`.
- **New tool:** `tools\libqb\same.py` and its tests.
- **Driver:** `crates\driver\src\build.rs` prints the libqb half of a program's pass key with
  `--print-build-inputs`, building libqb's objects for the program's features when they are missing.
- **Documents:** `libqb\SOURCE.md`, `docs\LAYOUT.md`, `crates\README.md`, `tools\check\README.md`,
  `tools\screen\README.md`, `DIVERGENCES-QB64PE.md` (22 references), `UPSTREAM.md` (15),
  `.github\workflows\rust.yml` (a comment), `crates\codegen-cpp\src\call_trace.rs` (a comment), and the
  reference pages `_fullscreen.md`, `_os-str.md`, `_windowhasfocus.md` and the chapter `wasm-target.md`
  where they name an edit file.
- **The open change `utf8-screen`:** its proposal, design, delta spec and tasks.
- **Risk:** what libqb does is now held only by the suites, no longer also by being QB64pe's code
  (`studies\03` §9.2, §9.3). The switch itself changes no code, so no program can change with it.
