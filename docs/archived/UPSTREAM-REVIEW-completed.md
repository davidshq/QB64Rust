# Reviews of QB64pe's new commits: completed

The finished reviews of `docs\UPSTREAM-REVIEW.md`, newest first, moved here unchanged. A review comes here once
it is read and each commit has its result. The wanted commits not yet taken are listed in
`docs\UPSTREAM-REVIEW.md`.

## Wanted commits taken or turned down

The reviews below call these commits "Wanted", their result on the day of the review. What came of them,
newest first:

| Commit | What it does | What came of it |
|---|---|---|
| `4fdccfd22`, `4f5f0d5ee` | Sound files of 2 GB or more, and `_SNDLEN` and `_SNDGETPOS` as `DOUBLE` (pull request 847) | Taken 2026-12-24: D-127 |
| `40b19023e` | miniaudio 0.11.26 (pull request 833) | Taken 2026-12-24: D-129 |
| `50c371e13`, the rest of its audio part | Locks in the audio engine, libxmp-lite and QOA updated (pull request 800) | Taken 2026-12-24: D-062, D-084 |
| `50c371e13`, its `_FULLSCREEN` part | `_FULLSCREEN` with a screen larger than the display (pull request 800) | Taken 2026-12-23: D-120 |
| `036058ee2` | `PRINT 15 NOT 7` prints two items (pull request 854) | Taken 2026-12-23: D-119 |
| `0d1573c81` | At least 8 MB of stack for a thread on Linux and macOS (pull request 828) | Taken 2026-12-23: D-118 |
| `17354cdab` | `_SNDNEW` gives 0 for a negative frame count (pull request 833) | Taken 2026-12-23: D-117 |
| `3949bdf5b` | `_MOUSESHOW`: the diagonal cursors, no style and an unknown style (pull request 844) | Taken 2026-12-23: D-116 |
| `31e2965c4` | Ctrl+Pause in a window is Ctrl+Break (pull request 836) | Taken 2026-12-23: D-115 |
| `5fb61c387` | curl 8.24.0 (pull request 833) | Taken 2026-12-23, from curl's own release (`DECISIONS.md`) |
| `ea8152d3a` | Masked 16-bit images in ICO and CUR files (pull request 835) | Taken 2026-12-19: D-108 |
| `6e5b92657` | Backgrounds 8 to 15 in `SCREEN 0` with `_BLINK OFF` (pull request 806) | Taken 2026-12-08: D-093 |
| `55a71ac61` | `_TITLE$` copies the title | Taken 2026-11-29: D-080 |
| `108086a78` | `_DROPPEDFILE$` copies the name (pull request 786) | Taken 2026-11-29: D-081 |
| `9fdb51be7` | `_ICON` waits until the window's thread has set the icon | Taken 2026-11-29: D-082 |
| `c0dfe26ef` | `TIMER(accuracy)` finer than 1 ms (pull request 798) | Taken 2026-11-29: D-083 |
| `996668229` | `_SNDCLOSE` frees the `_MEMSOUND` lock on the program's thread (pull request 812) | Taken 2026-11-29: D-084 |
| `50c371e13`, one line of its audio part | The audio thread takes the raw stream's lock (pull request 800) | Taken 2026-11-08: D-062 |

## 2026-12-30: `a5007adca` to `4f65c0f32` (17 commits)

Read for the merge of branch `fix-more-things`, from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `8771ac1f8` | On Linux and macOS, `OPEN` `FOR BINARY` or `FOR RANDOM` without `ACCESS` opens a file its user may only read. A failed `OPEN` creates the file only when it is missing, gives error 70 (no permission), 76 (path not found) or 53 (file not found) by its cause, and gives back its slot in the file table (pull request 855, issue 231) | The read-only file, and creating without emptying: same here, D-122 (read in `gfs.cpp`, not run). The error numbers and the slot: wanted, `SOMEDAY.md`, "Deferred QB64pe features", the row of a failed `OPEN` |
| `6976921d0`, `6c47ce45c` | `_UPTIME` counts with `std::chrono::steady_clock` from the program's start, in place of GLFW's clock, to fix it in console-only programs on Linux; its test (pull request 857) | Same here: our console programs count so already (`qb64rust-glut-console.cpp`). The commit's test passes on Windows (run 2026-12-30); it was not run on Linux, where `verification\v92_a4_uptime` covers `_UPTIME` |

### QB64pe's compiler, IDE, build and tests

| Commit | What it does | Result |
|---|---|---|
| `44dab34ae`, `4dd4ddc3a` | QB64pe's Makefile and compiler mark which generated files changed, so that a second build within the same second does not reuse an old object (pull request 851) | Not relevant: QB64pe's own build |
| `1293d2d78` | The Makefile leaves out `-m64` on ARM64 Linux, whose GCC refuses it (pull request 856) | Not relevant: a platform this project does not build for |
| `05411deb4`, `4f65c0f32` | Updates of `internal/source`, QB64pe's compiler translated to C++ | Not relevant: QB64pe's own build |

9 merge commits change nothing of their own: `b3d3f0d76` (pull request 851), `cc97a3c89` (855), `185937f7a` (857),
`0c6390c74` (856), and `f6800e65c`, `f7b2fba60`, `c06d10fac`, `bb825333e` and `ae85d4762` (QB64pe's `main` into its
branches).

## 2026-12-26: no new commits after `a5007adca`

Pulled for the merge of branch `fixing-things`. QB64pe's `main` still ends at `a5007adca`. Its new branch
`fix/LinuxReadOnlyFile` is not merged there and was not read.

## 2026-12-23: `a33d8e464` to `a5007adca` (3 commits)

Read for the merge of branch `merge-github-fixes`, from `..\QB64pe-latest` pulled that day.

| Commit | What it does | Result |
|---|---|---|
| `036058ee2` | `NOT` right after a value is an error, "Expected operator before 'NOT'" (`x = 15 NOT 7`), in every expression. In `PRINT` and `LPRINT` to the screen or printer, outside parentheses and not in `PRINT USING`, a semicolon is put before it instead, as QuickBASIC does: `PRINT 15 NOT 7` prints ` 15 -8 `. `PRINT #` and `WRITE` give the error. Tests under `tests/compile_tests/not_operator` (pull request 854) | The error: same here. Our compiler rejects all of the commit's programs that must be rejected, with a message of its own, and `valid_expressions` prints the same (run 2026-12-23). The `PRINT` form: wanted, `SOMEDAY.md`, "Deferred QB64pe features", the row of `NOT` after a `PRINT` item. We reject `print_not` with "not supported yet" |
| `a5007adca` | Automatic update of `internal/source`, QB64pe's compiler translated to C++ | Not relevant: QB64pe's own build |

One merge commit changes nothing of its own: `557a757ed` (pull request 854).

## 2026-12-20: `9667a743b` to `a33d8e464` (17 commits)

Read for the merge of branch `merge-pass-cache`, from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `553653ad3` | On Windows, a window larger than the desktop keeps the size the program asked for (the WGL surface extends the default maximum tracking size in `WM_GETMINMAXINFO`), and a DPI change the program causes is handled like one the user causes (pull request 842) | Wanted: `SOMEDAY.md`, the display-scale row. It changes `win-wgl-surface.h`, which came with pull request 785 and which our libqb lacks |
| `3949bdf5b` | `_MOUSESHOW`: `"TOPLEFT_BOTTOMRIGHT"` and `"TOPRIGHT_BOTTOMLEFT"` no longer show each other's cursor, no style keeps the current cursor instead of resetting it to the arrow, and an unknown style raises error 5 without showing the cursor first. The rest of the commit replaces `toupper` with a new `ascii.h` in `_LOADFONT`, `_DIR$`, the logging and the GUI dialogs, with the same results in the C locale (pull request 844, issue 843) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of `_MOUSESHOW` styles. Our `mouse.cpp` has the reference's code |
| `8938fc860`, `8c14a4972`, `11c113c61` | `_SCREENMOVE _MIDDLE` right after `SCREEN` centers the new window size, not the old one: the center waits up to 500 ms for the frame to reach the window, on Windows, X11 and macOS. On macOS the window's outer frame is centered in the work area, and a Retina monitor's rectangle is no longer halved. `8c14a4972` adds the two new functions' stubs to `window-console.cpp` (pull request 845) | Wanted: `SOMEDAY.md`, the display-scale row. They build on pull request 841's X11 code, which our `glut-emu.cpp` lacks |
| `4fdccfd22`, `4f5f0d5ee` | Sound files of 2 GB or more open and seek with 64-bit positions (`_fseeki64` on Windows, `fseeko` elsewhere), the MOD, MIDI, HVL and RAD decoders check a file's header before reading the whole file into memory (MOD, MIDI and HVL refuse a file over 2 GB), and `_SNDLEN` and `_SNDGETPOS` divide the 64-bit frame count by the sample rate as a `DOUBLE` instead of going through `float` seconds (pull request 847) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of large sound files. Our `audio.cpp` and `framework.h` have the reference's `ftell` |
| `b2dccd8c1` | QB64pe's version becomes 4.8.1, in `version.bas` and in the user agent of `_OPENCLIENT("HTTP:…")` | Not relevant: QB64pe's own version. Our user agent says `QB64-PE/4.7.0` |

### QB64pe's compiler, IDE, build and tests

| Commit | What it does | Result |
|---|---|---|
| `6e4b8de21` | The IDE's options menu: a shorter entry, reworded descriptions, and a new watchdog of the installation | Not relevant: QB64pe's IDE |
| `cdeae8764` | The IDE's export links `_GL` words to the wiki and treats `?` as `PRINT` | Not relevant: QB64pe's IDE |
| `70f732c45` | Automatic update of `internal/source`, QB64pe's compiler translated to C++ | Not relevant: QB64pe's own build |

6 merge commits change nothing of their own: `a33d8e464` (pull request 847), `7dde1f14f` (QB64pe's `main`
into its branch), `01ccb52c0` (849), `3edcc8abe` (845), `661d73ba8` (a pull request into 845's branch) and
`1da550b93` (842).

## 2026-12-16: `c2b613582` to `9667a743b` (3 commits)

Read for the merge of branch `declare-with-value`, from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `e4a1f9f0c` | Resizing a window by hand on Linux/X11 with manual `$RESIZE:ON` (no snapback, no automatic scaling, no fullscreen). While the window manager drags the window's edge and the button is held outside the client area (seen by `XQueryPointer`), `GLUTEmu` defers the frame's resize, and applies it once the button is released, through `qb64_apply_deferred_frame_resize` in `window-gui.cpp`. A resize the program asked for, maximize, minimize, restore, hide and fullscreen end the deferral. Its changes sit in the X11 refresh code (`QueueX11Refresh`) that pull request 785 added (pull request 841) | Wanted: `SOMEDAY.md`, the display-scale row. Our `glut-emu.cpp` lacks pull request 785's X11 refresh code, so it is taken with that work |
| `4c40156b8` | Stubs of the two new X11 resize functions in `window-console.cpp`, since QB64pe links `glut-emu` into console-only programs too (pull request 841) | Wanted, with `e4a1f9f0c`. Our console programs link without the window code (`34b46925`), so whether the stubs are needed here is checked when it is taken |

One merge commit changes nothing of its own: `9667a743b` (pull request 841).

## 2026-12-13: `80161e090` to `c2b613582` (33 commits)

Read for the merge of branch `utf8-strings`, from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `a7b5c6897` | QB64pe's `CONST` evaluator makes `/`, `\` and `MOD` by zero an error ("Division by zero"), also when the divisor only rounds to zero (`10 \ .5`, `10 MOD .5`, `10~&& \ .5`). Before, `1 / 0` gave 0. 16 tests under `tests/compile_tests/const` (pull request 832) | Same here: `1 / 0` in a `CONST` is a compile error since 2026-10-08 (`DIVERGENCES-QB64PE.md` D-007), and `\` and `MOD` round the divisor first (`as_i64` in `crates\sema\src\consteval.rs`), then refuse 0 |
| `31e2965c4` | Ctrl+Pause in a window gives Ctrl+Break again: GLFW reports it as Pause with the Control modifier, and `GLUT_KEYBOARD_BUTTON_FUNC` now maps that to `QBVK_BREAK` before `TranslateKey` (pull request 836) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of Ctrl+Break. Our `keyboard.cpp` has the reference's code, which sends Ctrl+Pause through `TranslateKey`; whether our build loses Ctrl+Break is not measured |
| `ea8152d3a` | ICO and CUR files: the case of a masked 16-bit (565) image in `sg_curico.cpp` lacked its `break`, so it fell into the 24-bit case and decoded again (pull request 835) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of masked ICO images. Our `sg_curico.cpp` has the same missing `break` |
| `17354cdab` | `_SNDNEW` takes its frame count as a signed `LONG`, and a count of 0 or less returns 0 instead of trying to make a sound of 2^32 - n frames (pull request 833) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of `_SNDNEW` |
| `a7efd97cb`, `700e7bdcd`, `862e04139`, `40b19023e`, `9ab57744e`, `5fb61c387`, `b1c2e5b1f`, `327808ff4`, `2891bd363`, `0bc756e68`, `cd558e732`, `c136af21e` | New versions of the libraries under libqb: miniaudio 0.11.26, curl 8.24.0, stb_vorbis, stb_image and stb_image_write, nanosvg, miniz, clip, the Opal emulator of the RAD player, and WebP read and written by `sg_webp` in place of `tiny_webp`. QB64pe's image test pictures and 20 `.err` files changed with them (pull request 833) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of the library updates |
| `92c4b2271`, `84b0d2a1e`, `e3c782503`, `051b7be8d`, `59b991589` | More of the display-scale work: a window keeps its size between monitors of different DPI on Windows, `$RESIZE:STRETCH` and `SMOOTH` are not scaled twice on macOS, sharp bilinear scaling takes its factor from the DPI scale and keeps pixel widths even, and `_DESKTOPWIDTH` and `_DESKTOPHEIGHT` give the primary monitor in 96-DPI units on Windows and its desktop extent on Linux (pull requests 834, 837, 839) | Wanted: `SOMEDAY.md`, the display-scale row; they build on pull request 786, so they are taken with it. `59b991589` stands against D-079, where the window has the screen's size in pixels |

### QB64pe's compiler, IDE, build and tests

| Commit | What it does | Result |
|---|---|---|
| `75bc557b4`, `a0d628515` | Automatic updates of `internal/source`, QB64pe's compiler translated to C++ | Not relevant: QB64pe's own build |

10 merge commits change nothing of their own: `c2b613582` (pull request 839), `4ffee9513` (837), `ef5f8be29`
(836), `39b48b047` (832), `6c1f7411a` (834), `71bf87d8b` (833), and `731f5707b`, `124d6fdee`, `4e4c731f1`,
`7824789c7` (QB64pe's `main` into the branches of pull requests 839, 832 and 833).

## 2026-12-09: `c2bf9d357` to `80161e090` (14 commits)

Read for the merge of branch `modules`, from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `0d1573c81` | `libqb_thread_start` asks for at least 8 MB of stack for each thread on POSIX, the program's thread included, and keeps the default when it is larger. Before, macOS gave 512 KB, and a recursion of a small SUB ran out between 2,000 and 3,000 levels. Pull request 828, with the test `tests/compile_tests/stack/deep_recursion` | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of the stack on macOS |
| `c20d3fdb9` | Restores DPI scaling and resizing on Windows and X11: no scaling to the monitor on X11, a WGL surface of its own on Windows, the last frame drawn again when the window is damaged or only its framebuffer is resized, and STRETCH and SMOOTH no longer scaled twice. Pull request 785 | Wanted: `SOMEDAY.md`, the display-scale row; it fixes pull request 786, so it is taken with it |
| `b89f79e67` | QB64pe's version becomes 4.8.0, in `version.bas` and in the user agent of `_OPENCLIENT("HTTP:…")` | Not relevant: QB64pe's own version. The parity target stays 4.7.0, and our user agent says `QB64-PE/4.7.0` |

### QB64pe's compiler, IDE, build and tests

| Commit | What it does | Result |
|---|---|---|
| `d0cf23dfd` | In `source/emit/split_units.bas`, a local `k$` that clobbered the IDE's shared `K$` is renamed | Not relevant: QB64pe's own compiler |
| `f966053ba` | Notes, indentation and capitalization in the IDE, the compiler and `source/utilities` | Not relevant: QB64pe's own source, no change of behavior |
| `656869e27` | The s-buffer utility used by QB64pe's source is marked incompatible with the original and trimmed | Not relevant: QB64pe's own source |
| `6ea376a0a` | The IDE's export for Discord gets the right ANSI colors | Not relevant: QB64pe's IDE |
| `80161e090` | Automatic update of `internal/source`, QB64pe's compiler translated to C++ | Not relevant: QB64pe's own build |

6 merge commits change nothing of their own: `1f20c0182` (pull request 831), `0ea934b3e` (pull request 785),
`be7256f15` (pull request 828), and `352f3a92a`, `5962e9310`, `c28430a47` (QB64pe's `main` into the branches of
pull requests 785 and 828).

## 2026-12-06: `35f943174` to `c2bf9d357` (6 commits)

Read for the merge of branch `after-pr-30`, from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `429cc0577`, `b3088a135`, `c6d9c5f8a` | `DECLARE SUB` and `DECLARE FUNCTION` lines are checked against the procedure's own line: a parameter or result type that differs is an error, and `AS ANY` needs a BASIC `SUB` or `FUNCTION` of that name ("AS ANY requires a matching BASIC SUB or FUNCTION (legacy external libraries are not supported)"). The reference ignores such lines. Pull request 825, with 10 tests under `tests/compile_tests/declare_sub_func` | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of checked `DECLARE` lines |
| `bad634063` | FreeType 2.15.0, a PSF font driver for `_LOADFONT`, and `_UPRINTSTRING` with a built-in font draws a character above 127 as its code page 437 glyph, or `?` when code page 437 lacks it (before: the glyph at the code point's number up to 255, a blank above). 12 of QB64pe's font test images changed. It also keeps the last mouse move in the console's input queue on Windows (pull request 826) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of FreeType 2.15.0 and PSF fonts |

### QB64pe's compiler, IDE, build and tests

| Commit | What it does | Result |
|---|---|---|
| `5312606bc` | The IDE colors `ANY` as a keyword | Not relevant: QB64pe's IDE |
| `c2bf9d357` | Automatic update of `internal/source`, QB64pe's compiler translated to C++ | Not relevant: QB64pe's own build |

2 merge commits change nothing of their own: `c7fb20abf` (QB64pe's `main` into the branch of pull request 825) and
`89d20e2d1` (the merge of pull request 825).

## 2026-11-30: none after `35f943174`

Read for the merge of branch `after-pr-29`. `..\QB64pe-latest` was fetched that day, and QB64pe's `main` has no
commit after `35f943174`.

## 2026-11-26: none after `35f943174`

Read for the merge of branch `after-pr-28`. `..\QB64pe-latest` was fetched that day, and QB64pe's `main` has no
commit after `35f943174`.

## 2026-11-21: `ce6e54aee` to `35f943174` (32 commits)

Read for the merge of branch `after-pr-27-real` (pull request 32), from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `e8e357fa3` | `_STATUSCODE` of a handle that is not open raises error 52 (our pull request 817) | Same here: D-051, the edit `d051-statuscode-missing-handle.edit` |
| `57b8baa6e` | `_MEMFREE` of a `_MEMNEW(0)` block no longer frees memory twice (our pull request 822) | Same here: D-050, the edit `d050-memnew-zero-lock.edit` |
| `2a2f3710f` | `_COTH` is the hyperbolic cotangent, `1 / std::tanh(x)`, with error 5 at 0 (our pull request 823) | Same here: D-031, the edit `d031-coth.edit`, the same code |
| `ea33181ed`, `3f3959c21`, `8a6cafb6c`, `051344528`, `fbc9f6a3b`, `e2d9731ad`, `7d789ef1f` | A FUNCTION may return a user type or a `_MEM`, and a member may be read straight from its call (pull request 779) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of a FUNCTION that returns a user type |
| `15d005032` | A whole member array as a buffer (`GET #`, `PUT #`, graphics `GET` and `PUT`, `PALETTE USING`, `CALL INTERRUPT`) and as a list of values for `INPUT #`, `PRINT #` and `WRITE #` (QB64pe issue 818, pull request 819) | Wanted: `SOMEDAY.md`, "Deferred QB64pe features", the row of a whole member array as a buffer |

### QB64pe's compiler, IDE, build and tests

| Commit | What it does | Result |
|---|---|---|
| `88f599f6a` | The IDE's bundled INI-Manager updated to v2.0 (pull request 821) | Not relevant: QB64pe's IDE settings |
| `81861cb5f`, `5889fc701`, `2ffbccee8` | Automatic updates of `internal/source`, QB64pe's compiler translated to C++ | Not relevant: QB64pe's own build |

17 merge commits. Five of them, on the branch of pull request 779, also resolve conflicts in
`source/qb64pe.bas`: `31efef521`, `48b0da487`, `e9a73cf73`, `ca50f2c39`, `0f7714059`. They are part of that
pull request's row. The other 12 change nothing of their own beyond `internal/source`: `79a52626a`, `cd393a4be`,
`32fb414c0`, `81ce67581`, `ae934c3f1`, `545cfa1f0`, `d111a8cd6`, `51ed6d645`, `32d200d33`, `660925bba`,
`3b40a83e5`, `35f943174`.

## 2026-11-13: `16f629784e` to `ce6e54aee` (87 commits)

Read for the merge of branch `after-pr26`, from `..\QB64pe-latest` pulled that day.

### The runtime (libqb) and the language

| Commit | What it does | Result |
|---|---|---|
| `9fdb51be7` | `_ICON` waits until the window's thread has set the icon | Wanted: `SOMEDAY.md`, the `_ICON` row |
| `acf8ade9c`, `1ad362bd0`, `c57ea8e0b`, `75915083e`, `7e4f0439a`, `021c0fdb8`, `65aaf24fb` | Window sizing and scaling by the display scale, GLFW's screen coordinates, `_SCALEDWIDTH` and `_SCALEDHEIGHT` as the framebuffer's size, fractional `_MOUSEMOVE`, a mouse fix (pull request 786). `75915083e` also reformats `array-copy.cpp` with no change of behavior | Wanted: `SOMEDAY.md`, the display-scale row |
| `108086a78` | `_DROPPEDFILE$` copies the name instead of pointing at a list it then clears | Wanted: `SOMEDAY.md`, the `_DROPPEDFILE$` row |
| `01f775bd9` | Fixes the mouse on macOS (also reshapes `mouse.cpp` and `glut-emu.cpp`) | Not relevant: macOS is postponed (`DECISIONS.md` 2026-11-07) |
| `fae85f8e1` | A `_BIT` parameter is declared once in the C++ | Same here: D-057 |
| `c0dfe26ef` | `TIMER(accuracy)` finer than 1 ms | Wanted: `SOMEDAY.md`, the `TIMER` row |
| `50c371e13` | Thread safety in the audio engine, libxmp-lite and QOA updated, a `_FULLSCREEN` fix (pull request 800) | Wanted: the audio part is D-062's row in `SOMEDAY.md` (one line of it taken), the `_FULLSCREEN` part its own row |
| `1f843237a`, `4376e0e46`, `1c3f129fd` | Mouse hover and Cmd+key in `_KEYHIT` on macOS | Not relevant: macOS is postponed |
| `6e5b92657` | Backgrounds 8 to 15 in `SCREEN 0` with `_BLINK OFF` | Wanted: `SOMEDAY.md`, the `SCREEN 0` row |
| `8288757ca`, `56171415c` | `_SEAMLESS` in `CIRCLE` and `LINE` | Wanted: `SOMEDAY.md`, "Deferred QB64pe features" |
| `996668229` | `_SNDCLOSE` frees the `_MEMSOUND` lock on the program's thread | Wanted: `SOMEDAY.md`, the `_SNDCLOSE` row |
| `04993e54e` | `_FILELEN`, `_GETATTR`, `_FILEDATETIME$` | Wanted: `SOMEDAY.md`, "Deferred QB64pe features" |
| `37641e597` | `$INCLUDEONCE` compares file names without case on Windows and macOS | Same here: our compiler keys included files by canonical path. A Windows program that includes `once.bm` and then `ONCE.bm` prints the file's line once here and twice with the reference (checked 2026-11-13). That difference from the reference is D-065 (`verification\v70_i3_includeonce_name_case`) |
| `55a71ac61` | `_TITLE$` copies the title instead of pointing at a string that is gone | Wanted: `SOMEDAY.md`, the `_TITLE$` row (P2) |

### QB64pe's compiler, IDE, build and tests

| Commit | What it does | Result |
|---|---|---|
| `14c3c43cd` | The tests that read example.com | Not relevant: `http/read_example` is out of scope (`tests\upstream\README.md`) |
| `21676c5ff`, `630ab292e` | The IDE's export | Not relevant |
| `91106accc` | `sound_test.bas` made `$CONSOLE:ONLY` | Not relevant: our copy in `tests\upstream\` is the reference's, and passes |
| `585fa66e7`, `b0c7ce291` | QB64pe's own compiler: s-buffer handles widened to `LONG`, for programs of about 8,000 procedures; its readme | Not relevant: our compiler has no s-buffers |
| `8386112d4`, `eea2512b4`, `bb154f498`, `263214724`, `ef722a6f0` | The IDE: Cmd shortcuts on macOS, recent files, inline syntax hints, the window's size limit | Not relevant |
| `fdc7cd2d0`, `8fe4b4ef6`, `8684f1b5c` | QB64pe's test script: `.lnx.err` and other per-platform expected files | Not relevant |
| `b35490541` | QB64pe's compiler splits a program's C++ into several units and builds them incrementally; `qbx.cpp` becomes `qbx.cpp` and `qbx.h` | Not relevant: our compiler writes its own C++. Build time is the precompiled-header row of `SOMEDAY.md` |
| `6512534dd` | The `declare_library_dynamic` test's DLL uses `__stdcall`, which matters for 32-bit Windows only | Not relevant: no 32-bit build |
| `af0d63c0c`, `77fccfbaf`, `be2c1fc27` | QB64pe's `Makefile` and `dist_tests.sh` | Not relevant |

### Merges and source updates

Not relevant: none holds a change of its own. Each merge brings in commits listed above, and each "Automatic
update of ./internal/source" regenerates QB64pe's compiler from `source/`.

- Merges: `c783f9452`, `ec5374eca`, `f7c9ec7ae`, `1a4df6378`, `e6bcbd4a3`, `fcfb223b3`, `b2afee430`, `a693349b6`,
  `09db91d5e`, `d8892f9e3`, `d7a7a6366`, `074ea1170`, `253932b8a`, `9d0d559b1`, `8c9d0b8b7`, `e4b5af065`,
  `a18abf9bb`, `7331f88f0`, `46e0e269a`, `a748e8bb1`, `c1b77d9ce`, `77917c9e4`, `73327fa04`, `0afd909a0`,
  `1060e4565`, `3d329acd5`, `1c02fa71c`, `322a88627`, `ce6e54aee`.
- Source updates: `8d8e9e475`, `1ca61b420`, `442faf039`, `deed8f11e`, `81b44769b`, `e6b0783e1`, `8070eebd2`,
  `ae2964b2b`, `819359deb`, `cf13c687a`, `e81de41ac`, `e96c36c21`, `7eab93b05`, `2dbd658cf`, `dd66c0c58`,
  `0db9c9b96`.
