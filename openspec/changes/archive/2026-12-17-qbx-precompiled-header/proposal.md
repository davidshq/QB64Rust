# Proposal

## Why

Every build of a program compiles `qbx.cpp`, and most of that time goes to parsing libqb's headers, which are the
same for every program. On 2026-12-17, with llvm-mingw's clang on the Windows host, compiling `qbx.cpp` for a
two-line window program took 1.3 s, in a build of about 2 s once libqb's objects exist. The user asked for faster
run builds (Route A, part 1, of `..\basic-renaissance\08-interpreter-and-fast-runs.md` §5, 2026-12-17). The
`someday\tools.md` row "A precompiled header for libqb's headers" measured the same on 2026-11-29.

## What Changes

- **The headers `qbx.cpp` includes first move to a header of their own**,
  `libqb\internal\c\libqb\include\qb64rust-qbx.h`. `qbx.cpp` includes it and nothing else before its own code.
- **A build makes a precompiled header of it once and reuses it.** It is kept in the folder of libqb's objects,
  under `qbx-pch\<key>\`, one for each set of flags that can change what the headers say: the program's own
  flags (`-O2`, `-g`) and the 12 make flags that add a macro (`DEP_GL`, `DEP_CONSOLE_ONLY`, …). clang uses a
  header made with other macros without a word, so the key must hold them.
- **The object is the same bytes.** Measured for a window program: `qbx.o` with and without the precompiled
  header is identical, and its compile goes from 1.3 s to 0.21 s.
- **The wasm target is left as it was.** Emscripten builds `qbx.cpp` as before.
- **A unit test guards the list of macro flags.** It reads the `Makefile` and every `build.mk` and fails when a
  flag outside the list changes a variable of compiler flags.

Not in this change, from the same Route A: the build cache on by default (part 2), and no stripping on a run
build (part 3). The reasons are in `design.md`.

## Impact

- `libqb\Makefile`, `libqb\internal\c\qbx.cpp`, the new header, and `crates\driver\src\build.rs`.
- Every program's pass key changes once, since `qbx.cpp` changed.
- About 30 MB of disk per set of flags used, in the copy's git-ignored `build` folder.
