# Tests that link the whole libqb

Most of libqb's files need the rest of libqb to run, and the files of `libqb\internal\c\libqb-cpp\` compile only
inside `libqb.cpp`, so they cannot be tested alone as `..\buffer.cpp` tests `buffer.cpp`. The tests here call their
functions through a whole program instead:

- Each test program is a BASIC program, `<name>.bas`, whose `DECLARE LIBRARY` names a C++ header, `<name>.h`.
- The compiler builds it as any program, so the header is compiled into the program's `qbx.cpp`, with libqb's own
  flags, and calls libqb's functions as generated code does.
- The header's entry function runs the checks and returns how many failed; the program passes that to `SYSTEM`, so
  the exit code is 0 when all pass.

`tools\libqb\unit_tests.py` builds and runs them, with the tests in `..\` (the `check` step `libqb-unit`). One
program by hand:

    target\release\qb64rust.exe -x tests\libqb\whole\print_using.bas -o target\libqb-tests\whole\print_using.exe --no-settings

They are written for libqb's cleanup (`TODO.md`): the code they test may move into units of its own only once they
cover it (user, 2026-12-10). They test what the functions do, not where they are, so the same tests pass before and
after a move. Where a value can be measured, it was recorded from `qb64pe.exe` (the parity target) from the same
statement in BASIC; each header says so. What they run of the file each is written for is in
`..\unit-coverage.md` (the `check` step `libqb-unit-coverage`).

| File | What it tests |
|---|---|
| `check.h` | The checks the headers share: `CHECK_TEXT`, `CHECK_INT`, the error a call left (`take_error`), and the summary |
| `print_using.bas`, `.h` | `PRINT USING` (`libqb\src\print-using.cpp`): 70 formats with numbers of each type and strings, 12 that raise an error, and a call made while an error is pending |
| `x86_emulator.bas`, `.h` | The x86 emulator behind `CALL ABSOLUTE` (`libqb\src\x86-emulator.cpp`, `call_absolute`): each kind of instruction it runs, every 16-bit and 32-bit addressing form for each operand size, the segment prefixes and registers, the arguments and the stack it is given |
| `x86_emulator_exit.bas`, `.h` | The emulator ending the program: code that runs into a zero byte ends it with the byte at `cmem[0]` as its exit status. The call does not return, so the program passes by that exit status, 37, and prints no summary line (`EXIT_STATUS` in `unit_tests.py`) |
| `network.bas`, `network_stub.bas`, `network.h` | The network code (`libqb\src\network.cpp`), with libqb's sockets and without: bad info strings, HTTP without `$UNSTABLE:HTTP`, calls while an error is pending, handles that are not open, a refused connection and a host name that cannot be one, and a loopback host and client: text both ways, 5000 bytes at once, a second host on the port, a read with nothing sent, and sends after the client closed |
| `draw.bas`, `.h` | `DRAW` (`libqb\src\draw.cpp`), on images of 64 by 48 pixels: 98 images of up to three strings each, in every graphics mode and in a view and a window, with each command, the numbers and signs it reads, 38 of them with a string that raises an error; a variable of each type after `=`, substrings after `X`, one of which draws itself until error 6; and a call made while an error is pending. Each compares the errors, the point left and a sum of the image's pixels |
| `graphics_get_put.bas`, `.h` | Graphics `GET` and `PUT` (`libqb\src\graphics-get-put.cpp`): 273 cases, each a `GET` from a patterned image of 64 by 48 pixels into an `INTEGER` array and a `PUT` onto another. Every graphics mode with each `PUT` verb, `_CLIP`, the masks, `STEP`, swapped corners, regions off the image, views and windows, arrays too small, headers changed between the two, and data put into another mode; 71 of them raise an error. A call made while an error is pending does nothing. Each compares the errors, a sum of the array and a sum of the destination's pixels |
| `putimage.bas`, `.h` | `_PUTIMAGE` (`libqb\src\putimage.cpp`): 361 cases of 515 statements, each on a source and a destination image filled with patterns: graphics images of each pixel kind onto each other, text images onto text and graphics, every form of the coordinates, stretching, mirroring, clipping on both images, `_DONTBLEND`, `_CLEARCOLOR`, `_SETALPHA`, views and windows, handles that are not there, and hardware images; 28 of them raise an error. Each statement is the call the compiler generates for it. A call made while an error is pending draws as one made without it, as `sub__putimage` does not test for one. Each compares the last error and sums of both images' bytes |
| `colors.bas`, `.h` | `_RGB`, `_RGBA`, `_ALPHA`, `_RED`, `_GREEN` and `_BLUE` (`libqb\src\colors.cpp`): 2,388 calls, on images of eight modes, a mode 13 image with `_CLEARCOLOR 5`, screen page 0, a freed image and a handle that is not there, each with and without the image argument (the second through `_DEST`). Components inside and outside 0 to 255, five alphas, and eleven colors. Colors above 255 are not asked of a text image or of screen page 0, which read past the palette (`STATUS.md`, known bugs). A call made while an error is pending gives 0. Each compares the value and the error |
| `images.bas`, `.h` | Images (`libqb\src\images.cpp`): 939 checks of the image table, called directly: `imgnew`, `imgframe`, `imgrevert`, `newimg`, `freeimg`, `restorepalette`, `pset` and the blend tables |
| `fonts.bas`, `.h` | Fonts (`libqb\src\fonts.cpp`): 451 checks of `_FONT`, `_LOADFONT`, `_FONTWIDTH`, `_PRINTWIDTH`, `_PRINTSTRING` and `_UPRINTSTRING` with the built-in fonts and with `cour.ttf` (skipped, with a line, where Windows lacks it). 16 are QB64Rust's own and hold values from our run: `_PRINTSTRING STEP` (D-096) and UTF-8 text (D-094) |
| `image_api.bas`, `.h` | The image functions (`libqb\src\image-api.cpp`): 842 checks of `_NEWIMAGE`, `_COPYIMAGE`, `_FREEIMAGE`, `_SOURCE`, `_DEST`, `_WIDTH`, `_HEIGHT`, `_CLEARCOLOR`, `_BLEND`, `_COPYPALETTE` and the others on images of each kind, a hardware image, a page that is not there, a freed image and a handle that is not there |
| `display.bas`, `.h` | The display (`libqb\src\display.cpp`): 176 checks. The test turns `_AUTODISPLAY` off, makes its own image the display page and calls `_DISPLAY`, then compares the frame built: graphics modes, text in fonts 8 to 17, cursor shapes, blinking, and the frame compared with the last one |
| `drawing.bas`, `.h` | `LINE`, `CIRCLE`, `PAINT`, `PSET`, `PRESET` and `POINT` (`libqb\src\drawing.cpp`): 3,062 cases and 9,186 checks from a table (46 scenes in 12 modes and 5 views or windows), with a text image and a pending error. Tiles of more than 64 bytes are not asked: they write past the tile's array (`STATUS.md`, known bugs) |
| `file_get_put.bas`, `.h` | File `GET` and `PUT` (`libqb\src\file-get-put.cpp`): 118 checks on `RANDOM` and `BINARY` files: numbers, fixed and variable strings, records 0 and negative, elements longer than the record, reads past the end, files of the wrong mode or access, files not open, special handles, and a pending error |
| `input.bas`, `.h` | `INPUT` (`libqb\src\input.cpp`): 761 checks of every kind of variable from standard input (a file put on it), lists of variables, keys typed on text and graphics images, and `&H`, `&O` and `&B` numbers. 4 are QB64Rust's own (a last line without a newline, error 62 at the end of input). `&H`, `&O` and `&B` into an `_INTEGER64` are not asked (`STATUS.md`, known bugs) |
| `text_output.bas`, `.h` | Text output (`libqb\src\text-output.cpp`): 725 checks on 91 cases in 6 page modes: `PRINT`, `TAB`, control characters, `LOCATE`, `VIEW PRINT`, `CLS`, `VIEW`, `WINDOW`, colors, `_PRINTMODE`, `POS`, `CSRLIN`, `LPOS`, loaded fonts, and the console. 10 are QB64Rust's own: the console's `TAB` (D-011) and UTF-8 text |
| `files.bas`, `.h` | Files (`libqb\src\files.cpp`): 939 checks of `READ` into each numeric kind, `INPUT #` and `LINE INPUT #` from 49 files, `PRINT #` and `WRITE #`, `OPEN` in every mode, access and lock, and `CLOSE` |
| `screen.bas`, `.h` | `SCREEN`, `COLOR`, `PALETTE`, `PCOPY` and `WIDTH` (`libqb\src\screen.cpp`): 655 checks, each from `SCREEN 0`, comparing the display page's size, mode, font, colors and hashes of its palette and bytes. Only the palette entries a mode uses are hashed: the others hold whatever the memory held. In `SCREEN 10` those are entries 4 to 7, since the display rewrites entries 0 to 3 as the colors blink |
| `hardware_rendering.bas`, `.h` | `_DISPLAYORDER` and `_GLRENDER` (`libqb\internal\c\libqb-cpp\hardware-rendering.cpp`): 15 checks of every order of the four layers, repeated layers, and the idle function |
| `glut_console.bas`, `.h` | The window functions a program without a window links in place of `glut-emu.cpp` (`libqb\src\qb64rust-glut-console.cpp`): 22 checks. No modifier or lock key is set or toggled, the pointer is not changed (also through `_MOUSEHIDE`, `_MOUSESHOW` and `_MOUSEHIDDEN`), `_UPTIME`'s clock grows with the time waited, and on Windows the DPI awareness is per-monitor, version 2. The 1 ms timer is pinned by `verification\v92_a5` only, since a check of time here would fail under load. QB64Rust's own; the BASIC words' answers are recorded from `qb64pe.exe` in `verification\v92_*` |

The loopback checks listen on a port, and a program that listens makes Windows Defender Firewall ask the user
(`docs\rules\testing.md`). So they run only when `QB64RUST_ALLOW_NETWORK=1`, as `check` sets in the suites VM:
`check libqb-unit --where vm`.
