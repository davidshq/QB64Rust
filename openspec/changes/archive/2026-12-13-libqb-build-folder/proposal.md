# Proposal

## Why

libqb's `Makefile`, taken from QB64pe, writes each object beside its source. On 2026-12-13, `libqb\internal\c`
held 590 `.o` and `.a` files mixed with the sources, 29 of them `libqb_make_<digits>.o` files that no build
uses since `libqb-flags-out`. One set of objects per copy has also cost code in the driver:

- `objects.stamp` with `refresh_objects` deletes every object when the toolchain or the driver's flags change,
  so switching settings and back builds libqb twice.
- The wasm build and the `--libqb-coverage` build each keep a whole second copy of libqb's sources
  (`target\wasm\libqb`, `target\libqb-coverage`), kept current by `sync_libqb_copy`, only so that their objects
  do not replace the desktop ones.
- `written_by_builds`, `remove_built` and `source_stamps` tell objects from sources by their file names, in a
  tree where both live.

A build folder per configuration, outside `internal\`, removes all three. Build tools such as Cargo
(`target\`) keep outputs apart from sources the same way.

## What Changes

- Every object and archive of libqb is written into `libqb\build\<key>\`, where `<key>` names how it was built:
  the platform, the driver's flags for libqb (the coverage flags among them) and the toolchain. Its layout
  mirrors `internal\c`: the object of `internal\c\libqb\src\qbs.cpp` is `build\<key>\internal\c\libqb\src\qbs.o`.
  Nothing a build writes goes under `libqb\internal\` any more.
- A change of toolchain or flags uses another folder and keeps the old one, instead of deleting and rebuilding.
  A folder no build has used for 30 days is removed when a build makes a new one.
- The wasm build and the coverage build use their own folders over `libqb\`'s own sources. Their copies of the
  sources, `sync_libqb_copy`, and the variables `QB64RUST_LIBQB_WASM_ROOT` and `QB64RUST_LIBQB_COVERAGE_ROOT`
  go. Coverage records already name files relative to the copy of libqb, so they stay the same.
- The objects' lock and stamp move into each folder, and `inputs.memo` into `libqb\build\`.
- `-p` removes `libqb\build\`, and the objects an earlier version left under `internal\c`.
- The first build after the change removes those earlier objects too, once.
- **BREAKING (inside the project only):** every program's pass key changes once, since the pass key names
  libqb's objects by their path.
- The extension's check for "no libqb objects built yet" looks in `build\`.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `compiler/pipeline`: requirement "C++ output and build": libqb's objects go into a build folder per
  configuration, never under `internal\`, and another toolchain or other flags use another folder instead of
  rebuilding the same one.
- `compiler/cli`: requirement "qb64pe-compatible compile": what `-p` removes.
- `testing/coverage`: requirement "A coverage build of libqb": the coverage build links objects of its own
  folder, not a copy of libqb.

## Impact

- `libqb\Makefile` and the 11 `build.mk` files under `libqb\internal\c`: object and archive paths start at a
  new variable for the build folder. The sources' paths do not change.
- `crates\driver\src\build.rs`: the build folder and its key, the lock, the stamp, the memo, purging, the pass
  key's names of objects; `sync_libqb_copy`, `wasm_libqb`, `coverage_libqb` and `refresh_objects` go.
  `crates\driver\src\compile.rs` stops switching to a copy. Their unit tests and the CLI tests in
  `crates\driver\tests\it\cli.rs`.
- `tools\libqb\unit_tests.py`, `tools\legacy_tests\run_legacy_tests.py` (`--libqb-coverage` reads records
  against `libqb\`), `tools\libqb\test_same.py` (it reads the object lines of `build.mk`), `tools\clean\clean.py`.
- `vscode\src\buildPlan.ts`.
- `.gitignore`, `docs\LAYOUT.md`, `crates\README.md`, `docs\MANUAL.md` (where objects are built).
- No program's behavior changes, and no `DIVERGENCES-QB64PE.md` row is expected.
