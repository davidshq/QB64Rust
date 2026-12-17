# Design

## Context

`qbx.cpp` is copied into each build's folder and compiled there, with the program's generated C++ included into
it. Its first 40 lines included `common.h` and 37 headers of `libqb\include`. libqb's own objects are built once
per folder of objects (`ObjectsFolder` in `crates\driver\src\build.rs`), whose key holds the toolchain, libqb's
own flags and coverage.

Measured on 2026-12-17 on the Windows host, llvm-mingw's clang 23, a two-line window program:

| What | Time |
|---|---|
| Compile `qbx.cpp`, no precompiled header | 1.28–1.42 s |
| Compile `qbx.cpp` with it | 0.21 s |
| Make the precompiled header | 1.9–2.7 s, 30 MB |
| A whole `-x` build with it, libqb's objects built | 1.4–1.5 s |
| A console program's first build (makes its own header), then the next | 6.4 s, then 1.7 s |

`qbx.o` was the same bytes with and without it (`target\scratch` script, make's own command line, run twice).

## Decisions

### D1: One header file, included by `qbx.cpp`

The headers move to `libqb\internal\c\libqb\include\qb64rust-qbx.h` (rule 22: a file of this project's own in
libqb is named `qb64rust-*`). It has an include guard rather than `#pragma once`, since the precompiled header is
made from a one-line wrapper that includes it. `qbx.cpp` includes it, so a build without the precompiled header
compiles the same text.

### D2: The wrapper and `-include`

The driver writes `qbx-pch.h` (one `#include "qb64rust-qbx.h"`) into `<OBJ_C>\qbx-pch\<key>\` and passes its path
to `make` as `QBX_PCH`, relative to the copy as `OBJ_C` is. The `Makefile` makes `qbx-pch.h.gch` beside it and
compiles `qbx.cpp` with `-include $(QBX_PCH)`. clang and g++ both take a `.gch` beside a header named with
`-include`: clang measured on Windows, GCC 13.3 in WSL (its `-H` showed `! ./pch/pre.h.gch`). The `.gch` rule
writes a dependency file (`-MMD -MP`), so a changed header remakes it.

The wrapper is written after the objects' lock is taken. A missing wrapper makes the `make -q` check fail, so the
lock is then held alone.

### D3: The key

16 hex digits of an FNV-1a hash of a version string, the text of the program's makefile (`program.mk`, which holds
`-O2` or `-g` and the other flags of `qbx.cpp`), and the make flags among the program's that add a macro, sorted.
Those are 12: `DEP_AUDIO_MINIAUDIO`, `DEP_CONSOLE_ONLY`, `DEP_DEVICEINPUT`, `DEP_GL`, `DEP_HTTP`, `DEP_ICON`,
`DEP_ICON_RC`, `DEP_IMAGE_CODEC`, `DEP_PRINTER`, `DEP_SCREENIMAGE`, `DEP_SHELL`, `DEP_SOCKETS`. The folder of
objects already stands for the toolchain and libqb's flags.

clang accepted a header made with an extra macro, and one made without a macro, without a word (exit 0). g++
warns and falls back to the header. So a flag left out of the key would make clang compile with the wrong
macros. The unit test `pch_flags_are_the_ones_that_add_macros` reads the `Makefile` and every `build.mk`: a
variable of compiler flags changed under any other `DEP_*` flag fails it, and each of the 12 must be found.

`-DDEPENDENCY_SHELL`, which only `qbx.cpp` gets, is now added to `QBX_CXXFLAGS` without a target, so that the
`.gch` rule gets it too. `QBX_CXXFLAGS` is in no other recipe.

### D4: Only the native targets

The wasm target passes no `QBX_PCH`, and its `qbx.cpp` is compiled as before. Emscripten was not measured, and its
builds are not run builds the user waits on.

### D5: No limit on the number of headers

A header is about 30 MB, and a folder of objects holds one per set of flags used. The folder is removed after 30
days unused, with its headers. Count them at the next merge; add a limit only if they pile up.

### D6: Parts 2 and 3 of Route A are left out

- **The build cache on by default** (part 2) helps only a rerun of an unchanged program. It costs disk and
  eviction code, and a key input left out would run a stale build without a word.
- **No stripping on a run build** (part 3) saves about 0.3 s, within the noise of a build. The executable grows
  by about 23% (2.22 MB to 2.74 MB for a window program), and `-x` would build something other than what is
  shipped. `-x` has no separate run mode to hang it on.

## Risks

- **A stale header.** The `.d` file covers the headers; the key covers the flags; the guard test covers new flags.
- **Every pass key changes once**, since `qbx.cpp` changed. The next merge is planned as `--force` anyway
  (task 5.1 of `merge-pass-cache`).
