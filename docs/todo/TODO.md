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
