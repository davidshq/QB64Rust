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

- **A string item that a FUNCTION removes while the expression still uses it** (found 2026-12-18, in the review of
  `ref-type`). In `PRINT l[0] + F$`, where `F$` runs `l.Clear`, the freed string is read and its text is lost. An
  item of a map is read the same way. `Emitter::hold` in `crates\codegen-cpp\src\order.rs` holds the string itself,
  not a copy. A string in a shared record is safe, since its record is kept (`value_kept` in `refs.rs`). But
  `c.words[0] + F$`, where `F$` clears `c.words`, has the bug too. Hold a copy of such an item, and add a
  verification program.
