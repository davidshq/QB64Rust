# Tasks

Standing rules: AGENTS.md. The large run is not a task here: it is the `just merge` of the release cycle.

## 1. The Makefile builds into `OBJ_C`

- [x] 1.1 Settle design D2's risk first: in a scratch makefile under `target\scratch\`, run by the toolchain's
  `mingw32-make` with `SHELL := cmd`, map `$(wildcard internal\c/parts/x/*.c)` to `$(OBJ_C)/parts/x/%.o` with
  `patsubst`, as the `build.mk` files will. Verify: the printed names all start with the value given for
  `OBJ_C`. If they do not, change D2's rule form before 1.2 and note the change in `design.md`.
- [x] 1.2 Add `OBJ_C ?= $(PATH_INTERNAL_C)` and `OBJ_LIBQB := $(OBJ_C)/libqb` to `libqb\Makefile`. Move every
  object, archive and pattern-rule target in it and in the 11 `build.mk` files under `libqb\internal\c` from
  `$(PATH_INTERNAL_C)` and `$(PATH_LIBQB)` to `$(OBJ_C)` and `$(OBJ_LIBQB)`; sources keep their paths. This
  includes `QBLIB` (`libqb_make.o`), the generic `%.o: %.cpp` rule and the `CLEAN_LIST` entries. Update the
  object-line patterns of `tools\libqb\test_same.py` (`OBJECT_LINE`, `OWN_RULE`) and `same.py` if it reads
  them. Verify: `mingw32-make -pn OBJ_C=build/t/internal/c` in `libqb\` prints no rule target ending in `.o` or
  `.a` outside `build/t/` (the program's own `qbx.o` and `icon.o` aside); `python -m unittest discover -s
  tools/libqb -p "test_*.py"` passes; `check libqb-flags-out` passes.

## 2. The driver builds into `libqb\build\<key>\`

- [x] 2.1 Add `ObjectsFolder` and `objects_folder(roots)` in `crates\driver\src\build.rs` (design D1): the key
  from the platform and a hash of `objects_stamp`, `objects.stamp` and `objects.lock` in the folder,
  `QB64RUST_OBJECTS_LOCK` still taking the lock's place. Create the mirrored folders and pass `OBJ_C` to `make`
  (D2). Replace `objects_stamp_of`, `objects_current` and `refresh_objects`. Move `inputs.memo` to
  `libqb\build\`. Name objects `objects/<path>` in the pass key and raise the build cache's version string
  (D5). Record the decision in `DECISIONS.md` (the build folder inside the copy, user, 2026-12-13). Verify:
  `cargo test -p qb64rust-driver --lib` passes, with unit tests for the key (two stamps, two folders) and for
  `libqb_file` naming an object in the folder; the CLI test of "Two programs with different features"
  (`crates\driver\tests\it\cli.rs`, now reading `libqb_make.o` from the folder) passes.
- [x] 2.2 Add the CLI test of the spec scenario "Nothing written among the sources": on a fresh copy, build a
  `$CONSOLE:ONLY` program and a window program, then list every file under the copy's `internal\` and compare
  with the list before. Add a second program that names the parts only some programs link: an HTTP
  `_OPENCLIENT`, a MIDI file for `_SNDOPEN`, `_LOADIMAGE` of each image format, `_LOADFONT`. It is built, never
  run, so no network program runs on the host. Verify: both tests pass under `cargo test -p qb64rust-driver
  --test it cli::<name> -- --ignored`.
- [x] 2.3 Remove the old objects once and add `-p`'s new removal (design D6), and remove folders not used for 30
  days (D3, `remove_unused_folders`, skipping a folder whose lock is held). `source_stamps` skips `build\` by
  name. Update the CLI test of `-p` to the spec scenario "qb64pe's -p". Verify: unit tests for the 30-day rule
  (one old folder removed, one held folder kept, one recent folder kept) and for the one-time removal pass; the
  `-p` CLI test passes. In this checkout, the 590 old objects are gone after one build.

## 3. The wasm and coverage builds use their own folders

- [x] 3.1 Stop switching to a copy in `crates\driver\src\compile.rs`, and remove `sync_libqb_copy`, `wasm_libqb`,
  `coverage_libqb`, `copy_tree_in`, `Synced`, `LIBQB_WASM_ENV`, `LIBQB_COVERAGE_ENV`, `lock_objects`'
  `own_lock` and their tests (design D4). Verify: `cargo test -p qb64rust-driver --lib` passes; one wasm build
  of `tests\corpus\slice\s01_literals.bas` with `--target wasm` builds its objects in a `wasm-*` folder of
  `libqb\build\` and its output under Node equals the recorded one.
- [x] 3.2 Point the coverage records at `libqb\`: `coverage_setup` in `tools\libqb\unit_tests.py` and the
  `--libqb-coverage` setup in `tools\legacy_tests\run_legacy_tests.py` stop setting
  `QB64RUST_LIBQB_COVERAGE_ROOT`. Add `target\wasm\libqb` and `target\libqb-coverage` to a list of retired
  folders that `tools\clean\clean.py` removes. Verify: the unit tests of the three tools pass; `check
  libqb-unit-coverage` on the host gives the same `tests\libqb\unit-coverage.md` as before, apart from lines the
  change itself touched (if any). It builds the coverage objects once, a few minutes.

## 4. The extension and the documents

- [x] 4.1 Make `vscode\src\buildPlan.ts` look for a folder with `objects.stamp` in `build\` (design D7), with its
  unit test. Verify: the extension's unit tests pass (`npm test` in `vscode\`).
- [x] 4.2 Replace the git-ignore lines for `objects.stamp` and `inputs.memo` with `/libqb/build/` in
  `.gitignore`. Update `docs\LAYOUT.md` (the rows `libqb\` and `tools\coverage\`), `crates\README.md` (the
  `--libqb-coverage` paragraph, lines 153 to 155) and `docs\MANUAL.md` (line 27, where libqb's objects are
  built). The language reference needs no change: `docs\reference\coming-from-qb64pe.md` says `-p` "cleans
  build files", which stays true. Verify: `reference.py --check` passes; `git status --short --ignored libqb`
  after a build lists only `libqb/build/`.

## 5. Closing

- [x] 5.1 Check Linux before handover: in WSL (`tools\linux\run.sh`), run the CLI test of 2.2. Verify: it passes.
- [x] 5.2 Merge the delta specs into `openspec\specs\compiler\pipeline\spec.md`, `compiler\cli\spec.md` and
  `testing\coverage\spec.md`, and update `STATUS.md`'s "Next". Verify: `openspec validate libqb-build-folder`
  passes; `just quick` passes.

## Workflow follow-up

- Archive the change with `openspec-archive-change` once 5.2 is done and the user has reviewed it.
- A later change may let the extension build from its bundle with a build folder in its storage, and a
  download build under `Program Files` with a per-user build folder (design, Non-Goals).
