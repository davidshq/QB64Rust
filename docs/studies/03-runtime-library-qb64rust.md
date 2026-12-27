# 03 — QB64Rust's runtime library

This document describes the runtime in `libqb\` as it is now (checked in the code on 2026-12-18). It began as QB64pe's
code at `16f629784e` and is this project's own since 2026-12-09.

- **How to read it.** `03-runtime-library-qb64pe.md` describes QB64pe's libqb in full. This document keeps its
  section numbers and says what is different here. Where it says nothing, the design is as in QB64pe's study.
- **What is open here is in §9.2, and only there.** §9.1 lists QB64pe's hazards that are gone here.
- **Look code up by function name.** The line numbers in QB64pe's study are of QB64pe's files.

Related documents: `LIBQB.md` has the rules for changing libqb, `LAYOUT.md` (the row `libqb\`) lists its files, and
`DIVERGENCES-QB64PE.md` lists every difference a program can see (the D- numbers below).

Paths are relative to `libqb\internal\c\` unless stated.

---

## 0. Top-level shape

| Piece | Size | Role |
|---|---|---|
| `libqb.cpp` | 4,494 lines (QB64pe: 27,119) | `main`, the main loop, conventional memory, and the smaller statements (§7.2) |
| `qbx.cpp` | 1,591 lines | The unit the user's program is compiled into: `QBMAIN`, `TIMERTHREAD`, `evnt()`, `events()`, `CHAIN`, devices |
| `libqb\include\qb64rust-qbx.h` | | The headers `qbx.cpp` includes first. A build precompiles them |
| `libqb\src` | 60 `.cpp` files, 40,848 lines, and `logging\` (QB64pe: 37 files) | Everything else, one file per subject |
| `libqb\include` | 58 headers | Their interfaces |
| `libqb-cpp\screen-capture.cpp` | | `_SCREENCLICK` and `_SCREENPRINT`: the one part still included into `libqb.cpp` |
| `parts\` | 8 folders | The vendored libraries and the code around them (§8.4) |

`libqb.cpp` is compiled once, for every program. Only `qbx.cpp` is compiled per program. Parts that only some
programs use are linked only into those (§8.3).

Runtime code outside `libqb\`: the five `_rt.h` headers in `crates\codegen-cpp\src\` (enums, collections, text, the
two traces). The code generator writes one into a program only when the program uses it (`AGENTS.md` working
rule 22).

## 1. Process and threads

### 1.1 Threads

The threads are QB64pe's: the first thread (window and OpenGL), `QBMAIN` (the BASIC program), `TIMERTHREAD`,
`MAIN_LOOP` (housekeeping and `display()`), and the audio and HTTP threads.

### 1.2 Startup

As in QB64pe, with two differences:

- On Windows, `main()` sets the console to UTF-8 for a program whose strings are UTF-8, and puts the code page back
  at the end.
- `QB64_GAMEPAD_INIT()` is always called. A program without `DEP_DEVICEINPUT` links a stub of it.

### 1.3 GUI main loop

As in QB64pe on Windows, Linux and macOS. On the wasm target the page's thread may not block, so the browser runs
the main loop, one pass at a time.

### 1.4 `$CONSOLE:ONLY`

- A console program links no GLFW. `qb64rust-glut-console.cpp` stands in for `glut-emu.cpp`, so on macOS the program
  gets no Dock icon (D-097).
- `hardware-rendering.cpp` is built two ways: with the OpenGL renderer, or with stubs for a console program.
- A read past the end of redirected input raises error 62 (D-048).

### 1.5 Locking

The handshakes are QB64pe's, but their flags are `std::atomic`:

- `lock_mainloop`, `lock_display`, `lock_display_required`, `autodisplay`, `ontimerthread_lock`, `exit_ok`,
  `suspend_program`, `stop_program` and `close_program` (`DECISIONS.md` 2026-11-20);
- `new_error`, `shell_call_in_progress`, `screen_last_valid`, `resize_auto`, `display_called` and `sleep_break`
  (2026-12-05).

`qbevent` stays a plain variable on purpose: an atomic one made a loop about 3 times slower. What is still shared
without a lock is in §9.2 item 2.

### 1.7 Shutdown

- A program that ends by an unhandled or critical error exits with code 1, not 0 (D-012).
- `END` in a console program waits for a key only when its input is a real console (D-048).

## 2. Core data model

### 2.1 Strings

The moving heap of `qbs` strings is QB64pe's. Its size and offsets are `size_t`, so the strings together may take more
than 4 GB (D-066). One string is at most 2,147,483,647 bytes, and a longer concatenation raises error 5 (D-067).

A program's strings hold code page 437 or UTF-8 bytes, as `qb64rust_strings_utf8` says (`$STRINGS:UTF8`, D-094).
`qb64rust-utf8.cpp` holds the decoder and the code page table. The screen, font, keyboard and input code call it.

### 2.2 Conventional memory

`BSAVE` and `BLOAD` past the end of `cmem` raise error 5 (D-049).

### 2.4 `_MEM`

- `ERASE`, `CLEAR` and `RUN` end the validity of a dynamic array's `_MEM` (D-043).
- `_MEMFREE` of a 0-byte block frees only its lock (D-050).
- `_SNDCLOSE` frees the lock of a `_MEMSOUND` block at once (D-084).

### 2.7 Fonts

The two built-in font arrays are in `qb64rust-fonts.h`.

### 2.10 Errors

`error()` and `fix_error()` work as in QB64pe: `error()` returns, and a handler runs by calling `QBMAIN` again. Two
things differ:

- Error 11, division by zero, is an ordinary error that `ON ERROR` can trap, as in QB 4.5 (D-052).
- A build with the call trace adds the calls to an unhandled error's message (D-076).

### 2.12 Hardware emulation

The x86 interpreter behind `CALL ABSOLUTE` is `x86-emulator.cpp`, linked only into a program that uses it.

## 3. Graphics

What programs see differently:

| Statement | Here | Row |
|---|---|---|
| `PAINT` with a tile | The tile may have any number of rows | D-098 |
| Graphics `GET` in `SCREEN 1` and `10` | Stores whole rows, and raises error 5 for an array too small | D-104, D-105 |
| `COLOR` after `_BLINK OFF` | Takes bright backgrounds | D-093 |
| `PRINT` onto an image smaller than a character | Stays inside the image's buffer | D-103 |
| `_RED`, `_GREEN`, `_BLUE` of 256 to 65535 on a text image | Error 5 | D-102 |
| `_PRINTSTRING STEP` | Draws from the stepped point | D-096 |
| `_UPRINTSTRING` with an image, on an error | Puts `_DEST` back | D-095 |
| The window's size and place on Windows | Always in pixels, under any display scale | D-079 |
| `_ICON` once a window is shown | Waits until the icon is set | D-082 |
| `_TITLE$`, `_DROPPEDFILE$` | Give a copy of the text, not a pointer to freed or wrong bytes | D-080, D-081 |

The renderer is QB64pe's, with fixed-function OpenGL. On a Mac without an accelerated renderer it uses Apple's
software one (D-086).

## 4. Input

- In a program whose strings are UTF-8, `INKEY$` gives each typed character as its UTF-8 bytes, and `INPUT` edits
  whole characters.
- `INPUT` of an `&H`, `&O` or `&B` number into an `_INTEGER64` takes every digit up to 64 bits (D-100).

## 5. Audio

The audio callback takes `RawStream`'s lock before it swaps the buffers, which ends a heap corruption (D-062).
The lists of sound handles and of files in memory have locks of their own, as in QB64pe's `50c371e13`. The table of MIDI
instruments is made before the audio engine, so that it outlives the engine's threads at exit (D-128).

## 6. Files and system services

- `GET` of a variable-length string whose length word is longer than its `RANDOM` record raises error 59 (D-099).
- `_STATUSCODE` of a handle that is not open raises error 52 (D-051).
- `TIMER(accuracy)` finer than .001 reads microseconds (D-083).
- `_SCREENCLICK` lands at its place under a display scale other than 100% (D-056).

## 7. Where the code is

### 7.1 Files that QB64pe does not have

Besides the files split out of `libqb.cpp` (§7.2), `libqb\src\` has:

- `printimage-stub.cpp`, for a program without the printer;
- `qb64rust-glut-console.cpp`, the window functions of a program without a window;
- `qb64rust-utf8.cpp`, the UTF-8 decoder and the code page 437 table.

The other modules are QB64pe's, under the same names (§7.1 of its study).

### 7.2 What was in QB64pe's `libqb.cpp`

Files are in `libqb\src\` unless a folder is given.

| Subject | File |
|---|---|
| Image table, palettes, blend tables, `pset` | `images.cpp` |
| `_NEWIMAGE` to `_COPYPALETTE` | `image-api.cpp` |
| `_PUTIMAGE` | `putimage.cpp` |
| `LINE`, `PAINT`, `CIRCLE`, `POINT`, `PSET` | `drawing.cpp` |
| `DRAW` | `draw.cpp` |
| Graphics `GET` and `PUT` | `graphics-get-put.cpp` |
| `SCREEN`, `PCOPY`, `WIDTH`, `PALETTE`, `COLOR` | `screen.cpp` |
| `PRINT` to the screen, `VIEW`, `WINDOW`, `CLS`, `LOCATE`, `LPRINT` | `text-output.cpp` |
| `PRINT USING` | `print-using.cpp` |
| `_PRINTSTRING`, `_PRINTWIDTH`, the font functions | `fonts.cpp` |
| `_RGB` and its family | `colors.cpp` |
| `INPUT` from the keyboard, `RANDOMIZE` without a seed | `input.cpp` |
| `OPEN`, `CLOSE`, `PRINT #`, `INPUT #`, `READ` | `files.cpp` |
| File `GET` and `PUT` | `file-get-put.cpp` |
| TCP connections | `network.cpp` |
| `display()` | `display.cpp` |
| Hardware images, `GLUT_DISPLAY_REQUEST`, `_DISPLAYORDER` | `hardware-rendering.cpp` |
| The x86 interpreter, `CALL ABSOLUTE` | `x86-emulator.cpp` |
| `_SCREENIMAGE`, `_PRINTIMAGE`, `_ICON` | `screenimage.cpp`, `printimage.cpp`, `icon.cpp` |
| `_SCREENCLICK`, `_SCREENPRINT` | `libqb-cpp\screen-capture.cpp` |
| `main`, `MAIN_LOOP`, `end`, `END`, `RUN`, `_DISPLAY` | `libqb.cpp` |
| `DEF SEG`, `PEEK`, `POKE`, `BSAVE`, `BLOAD`, `OUT`, `INP`, `WAIT`, `CALL INTERRUPT` | `libqb.cpp` |
| `LOF`, `EOF`, `LOCK`, `UNLOCK`, `_READFILE$`, `_WRITEFILE` | `libqb.cpp` |
| `RND`, `SLEEP`, the `KEY` bar, `STICK`, `STRIG`, `_MEMIMAGE`, `_OS$`, `selectfont`, `lineclip` | `libqb.cpp` |

## 8. Platforms, units and flags

### 8.1 Platforms

Windows, Linux, macOS on Apple silicon, and the wasm target (`QB64_EMSCRIPTEN`). The branches for Microsoft's
compiler are removed. `_FLOAT` is 64 bits on Apple silicon, as in QB64pe's own build there (D-087).

### 8.2 What only Windows has

As in QB64pe: COM ports, file `LOCK`, the printer, `_SCREENIMAGE`, `CHAIN` and most console input features.
`_SCREENCLICK` and `_SCREENPRINT` work on Windows and macOS.

### 8.3 Units and flags

- `libqb.cpp` tests no program flag. The `check` step `libqb-flags-out` fails if one comes back.
- 14 parts that QB64pe links into every program are linked only into a program that uses them: `PRINT USING`,
  `CALL ABSOLUTE`, `DRAW`, graphics `GET` and `PUT`, `_PUTIMAGE`, the color functions, `_MAPTRIANGLE` with the HSB
  functions, `_ARRAYCOPY`, `MKI$` and `CVI` and their family, `HEX$` and its family, `_TOSTR$`, `ENVIRON`, `SHELL`,
  and keyboard `INPUT`. The list is `OWN_PARTS` in `crates\driver\src\build.rs`.
- `_SCREENIMAGE`, `_ICON` and the printer are units chosen by QB64pe's own flags.
- The network code is built with the sockets or without, and the renderer with OpenGL or with stubs.

A change to a part then leaves the other programs' pass keys as they were. How to add a unit or a flag is in
`LIBQB.md`.

### 8.4 `parts\`

The libraries and their versions are QB64pe's (§8.4 of its study). Our changes to the code:

- `audio.cpp`: D-062, D-084, D-127 and D-128. miniaudio is 0.11.26 (D-129), and libxmp-lite and QOA are newer too.
- `font.cpp`: text in UTF-8.
- `gui.cpp`: the dialogs and `BEEP` of a page on the wasm target.
- GLFW's `nsgl_context.m`: the software renderer on macOS (D-086).
- `game_controller-stub.cpp`: for a program without `DEP_DEVICEINPUT`.

## 9. State of the code

### 9.1 QB64pe's hazards that are gone here

The item numbers are those of §9.2 in QB64pe's study.

| Item | Here |
|---|---|
| 3, flags shared between threads without atomics | Atomic (§1.5). The buffers are still open: §9.2 item 2 |
| 4, the 4 GB limit on all strings together | Gone (D-066) |
| 11, division by zero is fatal | It can be trapped (D-052) |
| 16, leftover code | The SDL remnants, `array_ok` and the branches for Microsoft's compiler are removed. The rest is §9.2 item 6 |

The size of `libqb.cpp` and its recompiling for each program (§7.2 and §8.3 there) are gone too.

### 9.2 What is left to do

**The cleanup of libqb has ended** (2026-12-23). What it left as it is, and why, is in `docs\LIBQB.md`:

1. **`static` working variables**, only in `_SCREENCLICK`, `_SCREENPRINT` and `CHAIN`, which no unit test can run.
   Everywhere else they are plain locals (`DECISIONS.md` 2026-12-17 and 2026-12-19), so this item is not planned.
2. **Shared state.** Hundreds of globals are shared between `libqb.cpp`, `qbx.cpp` and the units. Some buffers are
   shared between threads without a lock: the text screen's memory, the frames `display()` hands to the window, the
   mouse's scaling values and the timer list. ThreadSanitizer found 65 races on macOS, and no suite fails from them
   (`someday\runtime-and-platforms.md`, "libqb's data races"). The globals that only one file used
   are `static` or gone (2026-12-23); the races are a someday item.
3. **`goto`.** 555 lines use it (2026-12-23). The most are in `screen.cpp` (99), `shell.cpp` (60) and `text-output.cpp` (52).
   Several very large functions use it: `sub__putimage`, `sub__maptriangle`, `display`, `qbsub_width`,
   `qbg_screen`.

**Not planned.** These are QB64pe's designs that this runtime still has. Items 4 and 5 would change with a new runtime
ABI, and item 7 with other libraries (`someday\runtime-and-platforms.md`, "Option E" and "Option F").

4. **Errors without unwinding.** Every function must return early while an error is pending. Each trapped error calls
   `QBMAIN` again, so the stack grows in a program that traps many.
5. **The moving string heap.** Any allocation may move every string, so code must not keep a `chr` pointer across one.
6. **Smaller leftovers.** The unused table `QBVK_2_scancode` in `MAIN_LOOP`, the names and comments of GLUT over GLFW,
   and the `GLFW_TODO` and `REFACTOR_TODO` notes. `generic_get` and `generic_put` are marked redundant in
   `files.cpp`, but `libqb.cpp` still calls them.
7. **Fixed-function OpenGL.** `SUB _GL` gives OpenGL 1 to programs, so the old path cannot go.
8. **Shutdown.** `end()` parks the BASIC thread, and no thread is joined before `exit()`.
9. **Fixed memory.** `cmem` with its block tables is about 7.6 MB, and the first 32-bit image adds a 16 MB blend table.
10. **The rest of QB64pe's list.** Its items 9 (features only Windows has), 10 (the small x86 interpreter), 13 (the
    main loop's pacing), 14 (number formatting through `sprintf`), 15 (the sockets code), 17 (`list`) and 18 (type
    names as macros) hold here unchanged.

### 9.3 Tests

libqb is no longer QB64pe's code byte for byte, so our tests hold what it does:

- the unit tests in `tests\libqb\`, with their coverage by file in `unit-coverage.md`;
- the corpus, verification and QB64pe test suites, with their coverage in `coverage.md`.

The least covered files by the unit tests are `printimage.cpp` (29% of lines), `network.cpp` (37%; its loopback checks
run only in the suites VM), `error_handle.cpp` (40%), `keyboard.cpp` (45%) and `shell.cpp` (52%).
`screen-capture.cpp` has no unit tests, and `qbx.cpp`, which is compiled into each program, has tests but no count.
