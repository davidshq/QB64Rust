# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.
- A row holds only what is still to do. When part of it is built, that part leaves the row, and what is
  worth keeping goes into the permanent document it belongs to (user, 2026-12-18).

- **Run libqb's unit tests on Linux as a `check` step** (user, 2026-12-23: "do prag recs"). They run only on
  Windows (`libqb-unit`). Run by hand in WSL, they showed at once a read before an array (D-114) that Windows had
  passed. 29 of the tests built and ran there in about three minutes, with those of two copies of libqb. To do first:
  - 33 checks fail there, with the libqb of before the cleanup of the globals too: `gfs_calls` 11, `input` 10,
    `files` 9 and `keyboard` 3. Whether the tests assume Windows or libqb is wrong on Linux is not known.
  - `libqb_core` does not compile there (its `random` clashes with the C library's), nor does `text_output` (it
    includes `io.h`). The window tests have not been tried.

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
