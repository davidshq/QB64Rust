# Proposal

## Why

A Windows console program with one `PRINT` is 819 KB, and more than half of what is linked is the C++ standard
library. Two pieces make up most of that: its locale code (181 KB), which C++ streams pull in, and its name
demangler (128 KB). In a trial without them the same program was 369 KB, and its web build went from 711 KB to
546 KB (`studies\78` §2). The user asked for smaller executables (`TODO.md`, 2026-12-18) and for this change
(2026-12-26).

## What Changes

- **libqb's core uses no C++ streams.** Console output, `BSAVE`, `BLOAD` and the log's settings use the C library.
  Files on the web and macOS, which go through `std::fstream` today, go through a small class over the C
  library's files. On Linux that class holds a `std::fstream`, since the C library's files were slower there.
  Files on Windows already use Windows' own functions and stay as they are.
- **The sound and font code uses no streams or locale code either**, so that games lose them too: the SoundFont
  reader, one hexadecimal number in the MIDI plug-in code, and the UTF-8 and UTF-16 reading of `_UPRINTSTRING`,
  `_UPRINTWIDTH` and `_UCHARPOS`.
- **A small decoder of our own replaces the demangler on Windows and the web.** It reads the names of the program's
  procedures and of libqb's plain functions.
- **A log entry's stack trace names a procedure without its C++ types**: `INNER (QB64)` in place of
  `INNER(short*, qbs*) (QB64)`.
- **On the web, `GET` and `PUT` in turn on one file work.** Today a `GET` right after a `PUT` there reads from the
  wrong place, and a `PUT` after a `GET` writes to the wrong place. The fault is in the C++ library's file streams.
- **Two tests keep it so.** One fails when a file of libqb includes a C++ stream or locale header again. The other
  links two programs on Windows and fails when the C++ library's streams, locales or demangler are in them.

Not in this change:

- `-Os` or `-Oz` builds, a smaller toolchain and a native back end (`studies\78` §4, §8).
- glad, GLFW's table of game controllers, and miniaudio, which are the next largest pieces.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `compiler/pipeline`: a program links no C++ stream, locale or demangler code.
- `language/logging`: how a stack trace names the program's procedures.

## Impact

- **libqb:** `libqb.cpp`, `gfs.h`, `gfs.cpp`, `text-output.cpp`, `graphics.cpp`, `logging.cpp`,
  `qb64pe_symbol.cpp`, `pe_symtab.cpp`, `unicode.h`, `font.cpp`, `primesynth.cpp`, `primesynth.h`, `VSTiPlayer.h`,
  `VSTiPlayer.cpp`, `common.h`, `qb64rust-qbx.h`, and three new files.
- **The compiler:** one unit test and three CLI tests in `crates\driver`. Generated code does not change.
- **Tests:** every program's pass key changes once, so the next merge runs every program.
- **C++ code in a program's `DECLARE LIBRARY`** still may use streams. The program then links them, as it must.
- **QB64pe's later fixes** to the changed lines have to be merged by hand.
