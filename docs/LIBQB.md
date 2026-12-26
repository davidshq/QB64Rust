# Working on libqb

libqb, in `libqb\`, is the runtime every built program links. It began as QB64pe's code and is this project's own
since 2026-12-09: it is edited directly (OpenSpec change `own-libqb`; `libqb\SOURCE.md`). This page holds the rules
for changing it. What it does is in `studies\03-runtime-library-qb64rust.md`, its files are in `LAYOUT.md` (the row
`libqb\`), and what its cleanup left alone is under "Left as they are" below.

Because libqb is no longer QB64pe's code byte for byte, only our test suites hold what it does. The rules below
follow from that.

## Order of work

- **A cleanup takes what is worthwhile, not everything** (user, 2026-12-21). A piece is taken up
  only if it is worth its cost: a risk to what old programs do, the user's reading, and a merge that runs every
  program.
- **Mechanical changes come first** (user, 2026-12-10): remove what cannot affect a program, and move code without
  changing it.
- **Unit tests come before a move** (user, 2026-12-10). A file becomes a unit of its own, or its code otherwise
  moves, only after good unit tests cover it. They go in `tests\libqb\whole\`, aimed at the gaps that
  `tests\libqb\coverage.md` shows. `tests\libqb\unit-coverage.md` shows what a file's tests run of it.
- **Moves go in batches of about five to ten**, with one `just quick` per batch (user, 2026-12-09).

## Units and flags

`libqb.cpp` is one object for every program, `libqb_make.o`, and tests no program flag. The `check` step
`libqb-flags-out` fails if a test of a `DEPENDENCY_*` macro comes back.

A unit that only some programs use is linked only into those, by a flag of its own. A change to it then leaves the
other programs' pass keys as they were. The flags are in `OWN_PARTS` in `crates\driver\src\build.rs`, such as
`DEP_PRINT_USING` and `DEP_DRAW`.

- A file gets a flag only where nothing that every program links calls it. Search libqb for callers of each of its
  functions.
- The move and the flag are made in one change, so that the pass keys change once (user, 2026-12-12).
- A changed header makes again every object that reads it. The compiler writes the list of files each object was
  made from beside it (`.d`), and `libqb\Makefile` reads the lists, so no header is named there by hand.
- The linker leaves out each function and variable a program does not reach (`--gc-sections`, on macOS
  `-dead_strip`). Code that is found only by its name or its section, and never called or pointed to, would be
  left out without a message; libqb has none now. A coverage build (`--libqb-coverage`) keeps everything, since
  the linker would leave out clang's coverage records too.
- When a source is renamed and its object keeps its name (`x.c` to `x.cpp`), raise the number in the first line of
  `objects_stamp` and `wasm_objects_stamp` (`crates\driver\src\build.rs`). The old list names the old source, and
  `make` stops with "No rule to make target" until the folder under `libqb\build` is deleted. A new number gives
  everyone a new folder.

## No C++ streams

libqb uses no C++ streams (but for files on Linux), locales or `std::wstring_convert`, since they bring the C++ library's locale code, 181 KB,
into every program (OpenSpec change `libqb-without-streams`).
- Files go through `qb64rust_file` (`qb64rust-file.h`), or Windows' own functions in `gfs.cpp`. That class holds a
  `std::fstream` on Linux alone, where the system has the C++ library and C's files were slower. macOS and the web
  use LLVM's C++ library, whose `std::fstream` reads and writes at wrong places in turn. Console text goes
  through `fwrite` to `stdout`, and a number becomes text with `snprintf`.
- `libqb\src\qb64rust-demangle.cpp` defines the C++ library's `__cxa_demangle` on Windows and the web, so that its
  128 KB stay out.
- Two tests guard this: `libqb_includes_no_stream_header` reads the sources, and the CLI test
  `a_program_links_no_stream_or_locale_code` reads linker maps on Windows.
- `qb64rust-qbx.h` includes `<iostream>` and `<fstream>`, for a program's own `DECLARE LIBRARY`.

## `static` variables

A working variable inside a function is a plain local, not `static`. A `static` stays where it carries a value from
one call to the next that a program can reach. The `check` step `libqb-uninitialized` fails if libqb reads a local
before setting it. `_SCREENCLICK` and `_SCREENPRINT` (`screen-capture.cpp`) and `CHAIN` (`qbx.cpp`) keep their
old `static` working variables, since no unit test can run them.

## Left as they are

The cleanup of libqb took what was worthwhile (user, 2026-12-21) and ended on 2026-12-23. These stay as they are
until a bug or a feature changes them, since a rewrite would gain nothing a reader needs:
- 393 `goto` lines that only jump forward to leave their function or skip a step: `error`, `done`, `fail` and
  the like. They are all of `screen.cpp` (99), `shell.cpp` (60) and `keyboard.cpp` (32), most of
  `text-output.cpp` (52), and the rest spread over 15 files.
- 128 lines in three large functions that only jump forward: `sub__maptriangle` (48), `display` (44) and
  `sub__putimage` (36).
- 34 lines in the string heap's core and the threads: `qbs_set` (10), `qbs_copy_cmem` (7), `MAIN_LOOP` (7),
  `sub_chain` (7, which no unit test can run), `events` (2) and `TIMERTHREAD` (1). A slip there breaks every
  program.
- The globals that generated programs share with libqb, and the four buffers shared between threads without a
  lock (`docs\todo\someday\runtime-and-platforms.md`, "libqb's data races").

## Checking a move

- `tools\libqb\same.py` says whether a change is a pure move. Use `--linux` too for code under a platform's
  `#ifdef`. A pure move needs no program runs.
- A move into a new `.cpp` is never a pure move, since the order of static setup and inlining may change.
- Reference pages cite lines of libqb's files (`read: libqb\internal\c\libqb.cpp:454-473`). After a change that
  adds or removes lines of a cited file, run `tools\reference\shift_citations.py` before the commit
  (`tools\reference\README.md`).
