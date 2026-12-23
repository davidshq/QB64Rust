# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.
- A row holds only what is still to do. When part of it is built, that part leaves the row, and what is
  worth keeping goes into the permanent document it belongs to (user, 2026-12-18).

- **Clean up libqb, now that it is this project's code (option C; user, 2026-12-09; `DECISIONS.md`).** The
  rules for changing libqb and checking a move are in `docs\LIBQB.md`. The sweep takes what is worthwhile
  (user, 2026-12-21). The sorting is Claude's, on the panel's pragmatic engineer's advice: every one of the 743
  `goto` lines of libqb's own code sorted by function and by the direction of its jump (2026-12-21). The piece
  left:
  - **The globals that only one object uses** become `static` there, or are removed if nothing reads them: 244 of
    libqb's own, counted with `nm` on 2026-12-21. 193 are in `libqb.cpp`, 13 in `files.cpp`, and the rest in
    10 more files. A name that a header, `qbx.cpp`, the code generator or a unit test names was not counted.
    Every program links this code, so do it just before a merge that runs every program anyway (the next merge
    does, with `--force`). The 9 of `x86-emulator.cpp`, which has a flag of its own (`DEP_CALL_ABSOLUTE`), go on
    their own.

  When these are done, this item leaves `TODO.md`.

  **Left as they are** until a bug or a feature changes them, since a rewrite would gain nothing a reader needs:
  - 393 `goto` lines that only jump forward to leave their function or skip a step: `error`, `done`, `fail` and
    the like. They are all of `screen.cpp` (99), `shell.cpp` (60) and `keyboard.cpp` (32), most of
    `text-output.cpp` (52), and the rest spread over 15 files.
  - 128 lines in three large functions that only jump forward: `sub__maptriangle` (48), `display` (44) and
    `sub__putimage` (36).
  - 34 lines in the string heap's core and the threads: `qbs_set` (10), `qbs_copy_cmem` (7), `MAIN_LOOP` (7),
    `sub_chain` (7, which no unit test can run), `events` (2) and `TIMERTHREAD` (1). A slip there breaks every
    program.
  - The globals that generated programs share with libqb, and the four buffers shared between threads without a
    lock (`someday\runtime-and-platforms.md`, "libqb's data races").

- **Make executables smaller** (user, 2026-12-18). A console program with one `PRINT` is 1.5 MB on Windows: the C++
  library is 0.67 MB of it, the C library 0.43 MB, and libqb with the program 0.43 MB. In order:
  1. Link with `--gc-sections` and compile libqb with `-ffunction-sections`, so that the linker drops what a
     program does not reach. The first flag alone took that program from 1.51 MB to 1.06 MB, and it still ran. The
     second is not measured. macOS's linker needs its own flag (`-dead_strip`). Check that nothing reached only
     indirectly is dropped, and that stack traces and `--debug` builds still work. Every program's link changes,
     so the next merge into `main` runs them all again. The merge has no macOS part: run `macos-suites.yml` once
     when this is built, before the next release. It also checks the header lists of `libqb\Makefile` (`-MMD`,
     2026-12-23), which macOS's GNU make 3.81 has not read yet.
  2. Measure what is left, then decide whether to replace the C++ streams in libqb (`gfs.cpp`, `text-output.cpp`,
     `logging.cpp`, `pe_symtab.cpp`). The C++ library's locale code, 312 KB, is the largest single piece, and
     streams use it. `unicode.h` and `font.cpp` include `<locale>` too.

- **Convert a `$NOPREFIX` program** (user, 2026-12-21; moved up from `someday\tools.md`). QB64pe rejects
  `$NOPREFIX` ("To convert this program, open it in the IDE"), and so do we. 148 programs of the community
  corpus stop there: 88 in `qb64-samples`, 59 in `resources` and 1 in `img2ans`. Add a converter that puts the
  underscore back on QB64pe's own names and removes the metacommand: a `qb64rust` command, with a `codeAction`
  in the language server over the same code. QB64pe's IDE converter is the reference; the `addprefix` suite of
  `run_legacy_tests.py` already runs its test case. Then check the converted programs and add the passes to
  `pass.list`.

- **Build the programs that pass a variable to a `VARPTR` parameter** (user, 2026-12-21). An old QuickBASIC
  mouse routine, `SUB MouseDRIVER (ax%, bx%, cx%, dx%)`, takes `VARPTR` of its parameters, and its callers pass
  plain variables. QB64pe 4.7.0 fails there with "UNEXPECTED INTERNAL COMPILER ERROR" (measured on
  `qb64-samples/consolidated/Kong/kong.bas`, line 734), and we copied that as a compile error (`DECISIONS.md`
  2026-10-26; `verification\v61_px1`–`px8`; `conventional_args` in `crates\sema\src\check\proc.rs`). 19
  programs of `qb64-samples` fail on it (Kong, Chopper, Pongg, LeapFrog, Sol, Mini-Golf, Animax, Abacus, Chess),
  and the routine is defined in 15 files of `resources` and 6 of the Museum. Give such a variable a slot that
  has an address, as a value passed there already gets. It differs from QB64pe: a `DIVERGENCES-QB64PE.md` row,
  `v61_px*` judged by `diverged\` outputs, and the language reference page of `VARPTR`. Offer QB64pe a bug
  report.

- **A line `$EDITION:NEXT`, so that a single file can be a program of the edition `next`** (user, 2026-12-23).
  Today only `edition` in `qb64rust.toml` and `--edition next` choose it. A settings file covers every program in
  its folder, so the IDE cannot write one beside a new program that is saved among old ones. With the line, a new
  program in the IDE starts in `next`, and so in UTF-8 (`..\qb64rust-ide\openspec\changes\files-and-session`,
  design D8a). It needs a design first, as an OpenSpec change:
  - where the line may stand, and whether `$EDITION:QB64PE` exists too;
  - which wins when the line and `qb64rust.toml` or `--edition` name different editions;
  - how the file's encoding, which the edition sets, is found before the file is read, as for `'$ENCODING`;
  - that it covers the program's included files.
