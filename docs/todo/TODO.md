# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.
- A row holds only what is still to do. When part of it is built, that part leaves the row, and what is
  worth keeping goes into the permanent document it belongs to (user, 2026-12-18).

- **Invalid UTF-8 with encoding 8 gives the same result on every platform (user, 2026-12-13, after 0.7.0).**
  In a code page 437 program, `_UPRINTWIDTH("a" + CHR$(195), 8)` is 0 on Windows and 8 on Linux. QB64pe's
  `ConvertUTF8` in `libqb\internal\c\libqb\include\unicode.h` calls `std::wstring_convert::from_bytes`: libc++
  (llvm-mingw, Windows) throws on the lone lead byte at the end and the result is cleared, while libstdc++ (GCC,
  Linux) returns the complete characters before it. By working rule 8, take one value: clear the result when
  `converted()` is not the whole length, so every platform gives 0 as QB64pe's Windows recording does. Then a
  `DIVERGENCES-QB64PE.md` row, and `v89_d2_uprintstring_cp437` leaves `tests\verification\known.linux.list`.

- **Clean up libqb, now that it is this project's code (option C; user, 2026-12-09; `DECISIONS.md`).** The
  rules for changing libqb and checking a move are in `docs\LIBQB.md`. What is left, in order:
  1. Unit tests for the files left with `static` working variables, and their conversion to plain locals, as
     one change (user, 2026-12-17): `libqb.cpp`, `hardware-rendering.cpp`, `shell.cpp`, `network.cpp`,
     `hexoctbin.cpp`, `keyboard.cpp`, `file-fields.cpp`, `gfs.cpp`, `screen-capture.cpp` and a few small
     ones (`studies\03-runtime-library-qb64rust.md` §9.2 item 1).
  2. The `goto`s and the shared globals (the same list, items 2 and 3).

- **An array member of an item, passed to a SUB, when its list changes during the call** (found 2026-12-18). In
  `CALL Cells(people[0].scores(), F(1))` the SUB gets the array's own memory. When `F`, or the SUB itself, adds to
  `people` or clears it, that memory is freed and the SUB reads or writes it. Copy the array in and back, as an item
  passed as an argument is (`item_arg` in `crates\codegen-cpp\src\collections.rs`), and add a verification program.

- **`--trace-values` stops the compiler on a list stored into an item's member** (found 2026-12-19). With
  `p AS LIST OF Person`, `p[0].kids = ["a"]` gives "internal compiler error: a member of a place of type List". Without
  the option it builds. `path` in `crates\codegen-cpp\src\trace.rs` drops the item on the way, so the member is looked
  up in the list's type.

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

- **In the edition `next`, refuse the other jumps into a block too** (user, 2026-12-19: "add to todo"). A `GOTO` into
  a loop, a part of an `IF` or a `CASE` is an error there, but `ON ERROR GOTO label`, `RESUME label` and `RUN label`
  still reach such a label. Into a `FOR` whose header has not run, the limit and the step are then not set. Give the
  same error for them: `find_jumps_into` in `crates/sema/src/check/flow.rs` finds the jumps. With it change
  `flow.jump.4` and retire `flow.jump.10` in the specification, and edit the spec `compiler/editions` ("Forms the next
  edition leaves out"), the pages of the three words, and `CHANGELOG.md`.
