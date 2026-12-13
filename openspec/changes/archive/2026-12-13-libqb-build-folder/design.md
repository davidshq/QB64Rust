# Design

## Context

See `proposal.md` for why. What exists, read on 2026-12-13:

- **The `Makefile`.** The generic rule `%.o: %.cpp` writes each object beside its source. libqb's own list is in
  `libqb\internal\c\libqb\build.mk` (`libqb-objs-y += $(PATH_LIBQB)/src/<name>.o`). Each of the 10 other
  `build.mk` files (the parts: FreeType, curl, GLFW, libxmp, miniaudio, the image decoders and the others) has
  its own pattern rules and archive names under `$(PATH_INTERNAL_C)/parts/...`. `libqb.cpp`'s object is
  `$(PATH_INTERNAL_C)/libqb_make.o`. On Windows the recipes run under `cmd` (`SHELL := cmd`), and
  `PATH_INTERNAL_C` is written with a backslash (`internal\c`).
- **One set of objects per copy.** `objects_stamp` (`crates\driver\src\build.rs`) is a text naming the platform's
  extra flags, the coverage flags and the toolchain's executables. `lock_objects` and `refresh_objects` compare
  it with the copy's `objects.stamp`. When they differ, `remove_built` deletes every object under `internal\c`,
  and `make` builds them all again. `objects.lock` at the top of the copy, or `QB64RUST_OBJECTS_LOCK` (set by
  the test runner, the CLI tests and the extension), keeps two builds from writing objects at once.
- **The second copies.** `compile.rs` switches the build to `wasm_libqb` (`target\wasm\libqb`, or `wasm\libqb`
  under the toolchain's home) or `coverage_libqb` (`target\libqb-coverage`, or under the home), after
  `sync_libqb_copy` copies every changed source there. Each has its own lock and stamp. Their only purpose is
  objects that do not collide with the desktop ones.
- **Telling objects from sources.** `written_by_builds` (by file name: `.o`, `.a`, `.tmp`, and `qbx*` at the top
  of `internal\c`) is used by `source_stamps` (the memo key), `sources` (the copies), `remove_built` and
  `refresh_objects`. `tools\legacy_tests\run_legacy_tests.py` has its own `written_by_builds`, for the copies of
  the QB64pe clone. The clone builds in its own tree, and that does not change here.
- **The pass key.** `libqb_inputs_key_made` hashes each object `make` lists, named by `libqb_file`: its path
  relative to the copy of libqb. A file outside the copy gets `None` and is left out, which is right for the
  program's own files in its build folder.
- **`inputs.memo`** at the top of the copy remembers the last 64 pass keys by a key of the sources' sizes and
  times and the objects' stamp.
- **Coverage paths.** `tools\coverage\libqb_lcov.py` names each file relative to the copy the objects were built
  from: `target\libqb-coverage` today (`unit_tests.py` `coverage_setup`, and `run_legacy_tests.py`'s
  `--libqb-coverage`, which set `QB64RUST_LIBQB_COVERAGE_ROOT`).
- **The extension** copies the bundle's libqb into its global storage once per version, and builds there
  (`vscode\src\compiler\libqbStore.ts`). `buildPlan.ts` line 197 tells the user that libqb will be built by
  looking for a `.o` file directly in `internal\c`.

## Goals / Non-Goals

**Goals:**

- Nothing a build writes is under the copy's `internal` folder (spec `compiler/pipeline`, "Nothing written among
  the sources").
- One folder per way of building libqb, kept when another is used.
- The wasm and coverage builds read `libqb\`'s own sources.

**Non-Goals:**

- The QB64pe reference clone and its copies in the test runner still build in their own trees.
- The extension still copies libqb into its storage. Letting it build from the bundle with a writable build
  folder elsewhere is a later step.
- A per-user build folder outside the copy, so that a copy under `Program Files` works, is a later step. It fails
  today with a message, and still will.
- The program's own objects (`qbx.o`, the icon, `embedded.o`) already go into the program's build folder. They do
  not change.

## Decisions

### D1. The folder is `<copy>\build\<key>\`, and it mirrors `internal\c`

The object of `<copy>\internal\c\X.cpp` is `<copy>\build\<key>\internal\c\X.o`, and archives move the same way.
Mirroring keeps every name unique, as now, and makes the `Makefile` change mechanical: an object's path changes
its prefix and nothing else.

`<key>` is the platform's name and 16 hex digits of a hash of the stamp text, for example
`windows-3f2a9c1e5b7d0a46`. The stamp text is written whole into the folder as `objects.stamp`, so a person can
see what the folder holds. The lock is `objects.lock` in the folder. `QB64RUST_OBJECTS_LOCK`, when set, still
takes its place.

`inputs.memo` moves to `<copy>\build\inputs.memo`. Its keys already include the stamp, so one memo serves every
folder.

*Alternatives.* `target\libqb\<key>\` in a checkout and the toolchain's home for a download, as the wasm and
coverage copies do now. That would let a read-only copy build, but it splits one rule into three cases and leaves
a download's objects far from its copy. The user chose the folder inside the copy (2026-12-13). A flat folder of
objects named by their path, such as `libqb-src-qbs.o`, would need a rule per object.

Code: `crates\driver\src\build.rs`: a new `ObjectsFolder` with its path, stamp and lock, made from `Roots`
by `objects_folder(roots)`. `objects_stamp_of` stays, and gives the text the key is hashed from;
`objects_current` and `refresh_objects` take an `ObjectsFolder` and work on that folder only.

### D2. The `Makefile` takes `OBJ_C`; the driver makes the folders

The `Makefile` gets `OBJ_C ?= $(PATH_INTERNAL_C)` and `OBJ_LIBQB := $(OBJ_C)/libqb`. Every object, archive and
pattern rule target changes `$(PATH_INTERNAL_C)` to `$(OBJ_C)` and `$(PATH_LIBQB)` to `$(OBJ_LIBQB)`. A rule's
source side keeps the source path, so the generic `%.o: %.cpp` becomes `$(OBJ_C)/%.o: $(PATH_INTERNAL_C)/%.cpp`.
Without `OBJ_C`, `make` builds in place as before, which only a person running `make` by hand would see.

The driver passes `OBJ_C=build/<key>/internal/c`, relative to the copy and with forward slashes. `make` runs
with `-C <copy>`, so the relative path works, and it has no spaces even when the copy's path has some. Before
`make` runs, it creates every folder under `<folder>\internal\c` that has a counterpart with sources in the
copy's `internal\c` (skipping `c_compiler` and `temp`), about 100 folders.

*Alternatives.* Creating folders in each recipe (`mkdir -p $(@D)`) needs a different command under `cmd`
(`if not exist ... mkdir ...`, with backslashes), in each of the 11 files' rules. Creating them from the driver
works the same on every platform and keeps the recipes as they are.

*Risk to check first (task 1.1):* on Windows, `$(wildcard $(PATH_INTERNAL_C)/parts/.../*.c)` returns names
starting `internal\c/parts/`, and `patsubst` must match that same prefix. A one-folder test under
`mingw32-make` settles it before the 11 files change.

Code: `libqb\Makefile`, `libqb\internal\c\**\build.mk`; `make_command` and a new `create_object_folders` in
`build.rs`.

### D3. Another key is another folder; old folders are removed after 30 days

A build whose key has no folder yet builds every object it needs there. No other folder is touched while it
builds. A build that finds its folder touches its `objects.stamp`, so the file's time says when the folder was
last used. When a build creates a new folder, it removes each other folder of `build\` whose stamp is more than
30 days old and whose lock it can take alone at once. A folder another build holds is left for next time.

*Alternatives.* Removing a folder when the toolchain it names is gone needs a list of toolchains. Keeping
everything until `-p` lets folders pile up across toolchain updates. Thirty days covers a switch between the
wasm, coverage and desktop builds and a toolchain held back for a while.

Code: `build.rs`, `remove_unused_folders`, called after a new folder is created.

### D4. The wasm and coverage builds stop copying

`compile.rs` no longer replaces `roots.libqb` with a tree. The wasm stamp (`wasm_objects_stamp`) and the
coverage flags already make different keys, so their objects land in their own folders. `sync_libqb_copy`,
`wasm_libqb`, `coverage_libqb`, `copy_tree_in`, `Synced`, `LIBQB_WASM_ENV` and `LIBQB_COVERAGE_ENV` go, with
their tests. `lock_objects`' `own_lock` argument goes: each folder has its own lock, and two wasm builds share
it as they shared the tree's.

The coverage records keep their format. Their root becomes `libqb\`: `coverage_setup` in
`tools\libqb\unit_tests.py` and the setup of `--libqb-coverage` in `tools\legacy_tests\run_legacy_tests.py` stop
setting `QB64RUST_LIBQB_COVERAGE_ROOT`.

The old trees in `target\wasm\libqb` and `target\libqb-coverage` are removed by `tools\clean\clean.py`, which
gets a list of folders that no tool writes any more. `target\wasm` itself is in its `PROTECTED` list, so without
that list `target\wasm\libqb` would stay. A tree under the toolchain's home, which only a download's wasm or
coverage build made, is left: the driver never deletes outside the copy and the program's build folder.

Code: `crates\driver\src\compile.rs`, `build.rs`; the two Python files.

### D5. The pass key names an object by its path in the folder

`libqb_file` also accepts a path under the objects folder and names it `objects/<path in the folder>`, for
example `objects/internal/c/libqb/src/qbs.o`. The key then does not depend on the folder's hash, and an object
cannot drop out of the key by being outside the copy. Every pass key changes once. The build cache's version
string goes up by one, so no executable built before is taken for one built after.

Code: `libqb_file`, `libqb_inputs_key_made`, `program_inputs` in `build.rs`.

### D6. Objects left in `internal\c` are removed once, and by `-p`

A copy from before this change holds objects under `internal\c` (590 in this checkout). Each build that
creates a new folder in `<copy>\build\` removes them with `remove_built`, holding the new folder's lock, before
it builds. After the first time there is nothing left to remove, so the later runs cost one walk of `internal\c`. `-p`
removes `build\` and runs the same removal. `written_by_builds` and `remove_built` stay for this alone, and
`source_stamps` skips the `build` folder by name instead of skipping objects by name.

Code: `build.rs`, `purge_objects`, `remove_built`, `source_stamps`.

### D7. The extension looks in the build folder

`buildPlan.ts`'s check becomes "`build\` holds a folder with `objects.stamp`". With a folder per key, that can
say "built" for a folder of another toolchain. The message only warns that a build may take longer, so it stays
simple.

Code: `hasObjects`, moved from `vscode\src\buildPlan.ts` to `vscode\src\compiler\libqbStore.ts`, which
has no `vscode` import, so that `libqbStore.test.ts` tests it.

## Risks / Trade-offs

- [The 11 `build.mk` files are edited by hand, and a missed path builds into `internal\` again] → The CLI test of
  "Nothing written among the sources" builds a console and a window program and lists every file under
  `internal\`. Parts that only some programs link (curl for `_OPENCLIENT` HTTP, the audio extras) are covered by
  building one program that names each, as the test of task 2.2 does.
- [A Linux or macOS path differs from Windows in the `Makefile`] → The `lnx` and `osx` branches set
  `PATH_INTERNAL_C` with `/`. The Linux and macOS jobs of `rust.yml` run the CLI tests that build programs
  (`cargo test -p qb64rust-driver --test it cli:: -- --ignored`). Linux is also checked in WSL with the same
  tests before handover (task 5.1).
- [A read-only copy can no longer do a wasm build, which today builds in `target\` or the home] → No known user:
  the download fails for desktop builds in such a folder already, and the extension builds in its storage.
- [Removing a folder deletes its `objects.lock` too. `-p` and the 30-day cleanup take the folder's lock, empty
  the folder, release the lock and remove the folder. A build waiting on that lock then holds a lock on a deleted
  file, and a third build that creates a new `objects.lock` is not kept out by it] → Accepted (the review of
  2026-12-13). It needs `-p` while a build waits on the same folder, or a build waiting on a folder no build has
  used for 30 days; a build that wants a folder touches its stamp first. Keeping the lock file would leave
  `build\<key>\objects.lock` after `-p`, against the spec's "the copy's `build` folder is gone".
- [Disk: one folder per key. This checkout's objects took 14.7 MB on 2026-12-13, plus 12.8 MB of unused
  `libqb_make_*.o`] → D3 removes unused folders. `-p` removes all.

## Migration Plan

No step for users. The first build after the update removes the old objects (D6) and builds into `build\`, as a
first build does now. Rollback is reverting the commit: the old compiler ignores `build\` and builds in place
again.
