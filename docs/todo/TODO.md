# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.
- A row holds only what is still to do. When part of it is built, that part leaves the row, and what is
  worth keeping goes into the permanent document it belongs to (user, 2026-12-18).

- **Clean up libqb, now that it is this project's code (option C; user, 2026-12-09; `DECISIONS.md`).** The
  rules for changing libqb and checking a move are in `docs\LIBQB.md`. What is left: the `goto`s and the
  shared globals (`studies\03-runtime-library-qb64rust.md` §9.2 items 2 and 3).

- **Make executables smaller** (user, 2026-12-18). A console program with one `PRINT` is 1.5 MB on Windows: the C++
  library is 0.67 MB of it, the C library 0.43 MB, and libqb with the program 0.43 MB. In order:
  1. Link with `--gc-sections` and compile libqb with `-ffunction-sections`, so that the linker drops what a
     program does not reach. The first flag alone took that program from 1.51 MB to 1.06 MB, and it still ran. The
     second is not measured. macOS's linker needs its own flag (`-dead_strip`). Check that nothing reached only
     indirectly is dropped, and that stack traces and `--debug` builds still work. Every program's link changes,
     so the next merge into `main` runs them all again.
  2. Measure what is left, then decide whether to replace the C++ streams in libqb (`gfs.cpp`, `text-output.cpp`,
     `logging.cpp`, `pe_symtab.cpp`). The C++ library's locale code, 312 KB, is the largest single piece, and
     streams use it. `unicode.h` and `font.cpp` include `<locale>` too.

- **A refused `CONST` brings a second error at each use in the edition `next`** (found 2026-12-21). After
  `CONST k = "a" + 1` ("cannot mix strings and numbers"), `PRINT k` also gives "variable `k` (SINGLE) is not
  declared", since `next` declares every variable. The default edition has no second error, as `k` is then a
  `SINGLE`. Declare the name as a refused constant, so that its uses give no error of their own.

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
