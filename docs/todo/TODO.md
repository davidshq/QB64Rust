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

- **A list operation at the start of a line, followed by a colon, is read as a label** (user, 2026-12-18). With
  `COLLECTIONS` on, `cities.Clear: armies.Clear` is the label `cities.Clear` and then `armies.Clear`. The first
  list is not cleared, and nothing says so. On a line of its own, `cities.Clear` works. Report it, with a lint or
  a compile error (to be chosen), where the part before the dot is a declared list or map and the part after it
  is one of its operations. A program without the extension stays as it is. Add a program in `tests\frontend\`.
