# Tasks

Standing rules: AGENTS.md. The large run is the next merge into `main`, not a step here.

## 1. The file class, console text and the log (D1, D2)

- [x] 1.1 Write `libqb\include\qb64rust-file.h` and use it for `BSAVE` and `BLOAD` in `libqb.cpp`. Remove the unused
  `std::ifstream` of `main` and the commented-out `std::ofstream` of `graphics.cpp`. Verify: a program that saves and
  loads memory, loads a missing file and loads a file that is not a `BSAVE` file gives the same output and file bytes
  before and after.
- [x] 1.2 Replace `std::cout` in `text-output.cpp` and `libqb.cpp` with `fwrite` and `fflush` to `stdout`. Verify: the
  output bytes of a console program with `PRINT`, `CLS` and `END`'s message, sent to a file, are the same as before.
- [x] 1.3 Split the lists in `logging.cpp` without `std::stringstream`. Verify: `QB64PE_LOG_HANDLERS=console,file` and
  a scope list with an unknown name behave as before, the warning included.

## 2. Fonts and sound (D3, D4)

- [x] 2.1 Rewrite `ConvertUTF8` and `ConvertUTF16` in `unicode.h`, and remove `ToUTF8`, `ToUTF16` and the includes of
  `<codecvt>` and `<locale>` in `unicode.h` and `font.cpp`. Verify: the scratch comparison of D3 finds no difference.
- [x] 2.2 Add the comparison's edge cases to `tests\libqb\whole\fonts.h`. Verify: `check libqb-unit` and
  `check linux-libqb-unit` pass.
- [x] 2.3 Use `qb64rust_file` in `primesynth.cpp` and `primesynth.h`, and `snprintf` in `VSTiPlayer.cpp`. Verify: a MIDI
  file rendered with a SoundFont gives the same samples before and after.

## 3. Names in stack traces (D5)

- [x] 3.1 Write `libqb\src\qb64rust-demangle.cpp` for Windows and the web, and cut the types in
  `libqb_log_resolve_qb64_symbol`. Verify: a unit test of the decoder covers a SUB, a FUNCTION, a static function,
  `QBMAIN`, a nested name and an empty one.
- [x] 3.2 Add a CLI test in `crates\driver\tests\it` that builds the program of the spec's scenario with its symbols and
  reads the trace of `_LOGERROR`. Verify: it passes on Windows, and at the merge on Linux.
- [x] 3.3 Add the `DIVERGENCES-QB64PE.md` rows: the trace's names, and `__cxa_demangle`. Say what the trace shows on the
  reference page `docs\reference\entries\_loginfo.md`. Verify: `reference.py render` and `reference.py --check` pass.

## 4. The guards (D6)

- [x] 4.1 Add the unit test that refuses the banned headers. Until group 5 it lets `gfs.h` and `gfs.cpp` through.
  Verify: it fails with `<sstream>` put back into `logging.cpp`, naming the file and line, and passes without it.
- [x] 4.2 Add the CLI test that links a console program and a program with sound and fonts with a linker map, and fails
  when a map names the C++ library's streams, locales or demangler. Verify: it passes on Windows, and fails with a
  `std::cout` put back into `text-output.cpp`, naming the object of the C++ library.

## 5. The file layer on Linux, macOS and the web (D1)

This group can be left out without undoing the others. The web then keeps its streams. In that case 4.1 keeps
its two exceptions, and the spec's first requirement and the scenario on files say Windows only.

- [x] 5.1 Add the new cases to `tests\libqb\whole\gfs_calls.h` against today's code: a read after a write, a write after
  a read, a position past the end, a position over 2 GB, and an append after another handle made the file longer.
  Verify: `check libqb-unit` passes on Windows and `check linux-libqb-unit` on Linux, before 5.2.
- [x] 5.2 Use `qb64rust_file` in `gfs.h` and `gfs.cpp` under `GFS_C`. Add the includes that files got through `gfs.h`.
  Verify: the two checks of 5.1 pass with the same values.
- [x] 5.3 Take the exceptions out of 4.1's test. Build the console program for the web, run it under Node, and run
  `check wasm-slice`. Verify: all pass. (36 of 36 on GitHub, run 52038190501, 2026-12-26.)

## 6. Close

- [x] 6.1 Record the sizes of the console program, the window program and Civil War Strategy, and of the web's console
  program, in the `DECISIONS.md` row. Verify: the row holds the sizes before and after.
- [x] 6.2 The other records: `LAYOUT.md` rows for the new files, a line in `docs\LIBQB.md` on streams, `CHANGELOG.md`
  with the sizes, the item "Make executables smaller" out of `TODO.md`, `STATUS.md`'s "Next", and `studies\78` §8
  and §9. Verify: `just quick` passes.
- [x] 6.3 Ask the user whether to run `check self-build-ide`, since console output and stack traces changed. Verify: it
  passes, or the handover says it has not run.

## Workflow follow-up

- At the next merge into `main`: every pass key changed, so the merge runs every program. macOS runs only on GitHub, so
  `s163_get_put_in_turn` has to pass there before the release.
