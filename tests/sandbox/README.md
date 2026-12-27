# The sandbox family

Programs of the built-ins that act on the desktop, the clipboard or the console, print, or open a dialog, run by `tools\sandbox\run.py` in
the test VM, or in Windows Sandbox with `--where sandbox` (`tools\sandbox\README.md`; spec `testing/desktop-sandbox`;
OpenSpec changes `desktop-sandbox` and `windows-vm`).
Each is the program of a built-in that `tests\never_run.list` gives the reason `sandbox`.

A program writes what it reads back to `out.txt` in its own folder, not to standard output (`_CONSOLEFONT` needs a
real console, `_SCREENPRINT` its window in front). It prints nothing that follows the sandbox's window size (the
desktop's size, the window's place before a move, which also cascades with each program of a session): a place
that depends on them is printed as a test (within 1 pixel), not as a value. `<name>.out.txt` is its recording;
`<name>.exit.txt`, when there is one, its exit code other than 0.

A program that prints has `<name>.print.txt`: the summary of its printed pages, written by `run.py --record` from
QB64pe's build (`tools\sandbox\README.md`, "The printer"). It has `<name>.limit.txt` too, its own limit in
seconds: in the test VM a print job takes about 7 s, so a program with two takes about 20 s, the family's limit.
The print programs run in the test VM only. Windows Sandbox has no PDF printer, and none can be added, so a run
there skips them and says so.

A program that opens dialogs has `<name>.answers.txt`: the steps `tools\sandbox\answer.ps1` follows to answer
them (`tools\sandbox\README.md`, "Dialogs"), and a `<name>.limit.txt`, since a file dialog takes about 6 s to open
in the VM. Each dialog of a program has a title of its own where the built-in takes one, so that each step finds
its dialog. A path is printed with the program's folder (`_STARTDIR$`, less a `\` at its end) shown as `<dir>`.

| Program | Shows |
|---|---|
| `clipboard_text` | `_CLIPBOARD$ =` text read back by `_CLIPBOARD$`: plain text, empty, a NUL (cut there: 1), extended characters, CR LF, and fixed-length strings of 3 and 4. It holds the cases of `verification\v49_d_clipboard` and of `tests\corpus\slice\s150_builtins_more`. On the host, Windows' clipboard history can hold the clipboard open just after the write, and libqb then reads back its own copy of all 3 bytes (`STATUS.md`, known bugs). So `v49_d_clipboard` is marked `clipboard:` and runs only in the suites VM and CI, and `s150_builtins_more` no longer uses the clipboard |
| `clipboardimage_roundtrip` | a 4 × 4 image with known pixels set with `_CLIPBOARDIMAGE =` and read back with `_CLIPBOARDIMAGE`: its size and each pixel's red, green and blue |
| `colorchooserdialog_answers` | `_COLORCHOOSERDIALOG` answered OK on the default `&HFF0000`, OK after red 10, green 20 and blue 30 are typed (`&HFF0A141E`), Cancel (0), and OK with no arguments. OK with nothing changed gives `&HFF000000`, black, in QB64pe's build as in QB64Rust's (2026-12-02) |
| `console_cp` | a `$CONSOLE:ONLY` program's console output code page, read with Windows' `GetConsoleOutputCP`: the console's own, 437 in the VM, which a code page 437 program leaves alone. The twin of `utf8_console_cp` |
| `consolefont_err` | `_CONSOLEFONT` with a name and a size, then with the size alone, in a `$CONSOLE:ONLY` program: `ERR` 0 after each, and the program goes on |
| `inputbox_answers` | `_INPUTBOX$` answered with a value typed, the default kept, Cancel (an empty string), and an empty default (a password field) with a value typed: each value and its length |
| `lprint_page` | `LPRINT` with items, commas, `TAB`, `SPC` and `USING`, then a form feed that sends the first page, then `WIDTH LPRINT 20` and a line that wraps, on a second page sent at the end: two print jobs, judged by their summary. `LPOS` after `"pending";` (8) and after a line (1) is read back. A comma moves to no print zone on the printer: QB64pe's build prints `"a", "b", "c"` as `abc` (seen in its PDF, 2026-12-02) |
| `messagebox_answers` | `_MESSAGEBOX` as a statement answered OK, and as a function: `yesno` answered Yes (1) and No (0), `okcancel` Cancel (0), `yesnocancel` No (2) |
| `mousemove_readback` | `_MOUSEMOVE` read back by `_MOUSEX`, `_MOUSEY` after `_MOUSEINPUT`: pixels in a graphics screen, a column and a row in `SCREEN 0` |
| `notifypopup_err` | two `_NOTIFYPOPUP`s (info, warning): `ERR` 0 after each, and the program goes on |
| `openfiledialog_answers` | `_OPENFILEDIALOG$` answered with a file name typed, one with a `*.txt` filter, two names with multiple selection (full paths joined by `\|`), and Cancel (an empty string) |
| `printimage_page` | `_PRINTIMAGE` of an 8 × 6 image of four colored quarters, stretched over the page: one print job, judged by its summary; `ERR` 0 after it |
| `savefiledialog_answers` | `_SAVEFILEDIALOG$` answered with a new name typed (its full path; the dialog does not make the file) and Cancel (an empty string) |
| `screenclick_mousebutton` | `_SCREENCLICK` on the program's own window: `_MOUSEBUTTON(1)` seen down and up through `_MOUSEINPUT`, at the place clicked within 1 pixel (libqb scales the place by `65535 / width`, so it is read a pixel short) |
| `screenmove_readback` | `_SCREENMOVE 100, 120` read back by `_SCREENX`, `_SCREENY`; `_SCREENMOVE _MIDDLE`: centered across within 1 pixel and down within 40 pixels above (the work area leaves out the taskbar) |
| `screenprint_inkey` | `_SCREENPRINT "abc" + CHR$(13)` read back by `INKEY$`: the four codes. It clicks its own window first: only a session's first window gets the keys (design.md, "Context") |
| `selectfolderdialog_answers` | `_SELECTFOLDERDIALOG$` answered OK on the default, the program's own folder (given with no `\` at its end), and Cancel (an empty string). Windows titles both dialogs "Browse For Folder" |
| `utf8_console_cp` | the same in a UTF-8 program (`$STRINGS:UTF8`): 65001, set before the first statement (OpenSpec change `utf8-input`). QB64pe rejects `$STRINGS`, so its recording is a reviewed output, and `run.py --record` skips it |
| `utf8_inkey` | in a UTF-8 program, `_SCREENPRINT "é東€a"`, the left arrow and Enter read back by `INKEY$`: each character's UTF-8 bytes in one call, and the arrow as `CHR$(0)` and 75 (`utf8-input`). A reviewed output, as `utf8_console_cp` |
| `utf8_line_input` | in a UTF-8 program in `SCREEN 0`: `LINE INPUT` of `José` typed with a backspace over `è` (5 bytes, the echo's cell 130), of `ab` after a backspace over `é`, `INPUT` of a number with an `é` it removes (12), and `INPUT$(2)` of `é` and `a` (3 bytes) (`utf8-input`). A reviewed output, as `utf8_console_cp` |
| `window_allowfullscreen` | Alt+Enter, pressed with Windows' `keybd_event` after the program clicks its own window, read back by the functions `_FULLSCREEN` and `_SMOOTH`: with no `_ALLOWFULLSCREEN`, `_STRETCH` and then `_STRETCH` with `_SMOOTH`; after `_ALLOWFULLSCREEN _SQUAREPIXELS`, `_SQUAREPIXELS`; after `_ALLOWFULLSCREEN _OFF`, no change |
| `window_display_scale` | a 640 × 400 screen's window has an inside of 640 × 400 pixels (Windows' `GetClientRect`), and `_DESKTOPWIDTH`, `_DESKTOPHEIGHT` are the primary display's pixels (Windows' `GetSystemMetrics`). It shows `DIVERGENCES-QB64PE.md` D-079 only under a display scale other than 100% (`run.py --scale 125`): there QB64pe's build prints 0 twice |
| `window_fullscreen` | `_FULLSCREEN _SQUAREPIXELS`, `_FULLSCREEN _STRETCH, _SMOOTH` and `_FULLSCREEN _OFF`, read back by the functions `_FULLSCREEN` and `_SMOOTH`; `_SCALEDWIDTH` and `_SCALEDHEIGHT` in a window, and `_DESKTOPREFRESHRATE` above 0 |
| `window_fullscreen_large` | `_FULLSCREEN` with a 3000 × 2000 screen, larger than the display: the window fills the display (Windows' `GetClientRect` and `GetSystemMetrics`), where it stayed as it was before `DIVERGENCES-QB64PE.md` D-120 |
| `window_fullscreen_resized`, `window_fullscreen_start` | the same with `_FULLSCREEN` right after a second `SCREEN` of another size, and right after the program's first `SCREEN`, before a frame is shown. Both passed before D-120 too |
| `window_hide_icon` | `_SCREENICON`, `_SCREENHIDE` and `_SCREENSHOW` read back by Windows' `IsIconic` and `IsWindowVisible`, and by the functions `_SCREENICON` and `_SCREENEXISTS`. `_SCREENSHOW` does not restore a minimized window. Each line is written as it is measured |
| `window_icon` | `_ICON` read back by the sizes of the window's big and small icons (Windows' `WM_GETICON`, `GetIconInfo`, `GetObjectA`): none at the start; one image sets both; two set the big and the small; no argument gives 32 × 32 and 16 × 16 |
| `window_size_limit` | `_WINDOWSIZELIMIT` read back by the window's answer to Windows' `WM_GETMINMAXINFO`, less its frame: both limits, none, the smallest alone, the largest alone, and in `SCREEN 0`, where the sizes are in characters (8 × 16 pixels) |
| `window_title_handle` | `_WINDOWHANDLE` checked by Windows' `IsWindow`; `_TITLE` read back as the window's text by Windows' `GetWindowTextA`; `_WINDOWHASFOCUS` after the program clicks its own window |

**Not read back:** `_TITLE$`. In QB64pe's build and in QB64Rust's, run in the test VM on 2026-11-12, `_TITLE$`
after `_TITLE "Probe title"` had the title's length, 11, but bytes that are not the title, other ones on each run.
So `window_title_handle` reads the title from Windows instead. Since 2026-11-29 QB64Rust's `_TITLE$` gives the
title (`DIVERGENCES-QB64PE.md` D-080, `verification\v76_a1_title_readback`).

**A program that may need its second run:** `window_hide_icon`. Its output was the same in every run of both
compilers' builds on 2026-11-12. But in about one run in three the program did not end within the limit, after it
had minimized its window, in QB64pe's build as in QB64Rust's. The runner runs a program that timed out once more
(`tools\sandbox\README.md`), so it passes then, and its line says so.

**The recordings** are QB64pe's: `python tools\sandbox\run.py --record`, `qb64pe.exe` of the reference clone at
`16f629784e` (`main`, version 4.7.0-GLFW), its builds run in Windows Sandbox on 2026-10-30, every one exiting 0.
Each was read against what its program means to show: values read back, none of the machine's.

**Where they were made:** all seven in Windows Sandbox, on 2026-10-30. None was recorded again in the test VM.
In the VM with its 4 processors, all seven match them on 2026-11-03: the new compiler's builds in 14 full runs in
a row, and QB64pe's builds in 4. With 2 processors, `mousemove_readback` failed in about half the runs for both
compilers (`openspec\changes\archive\2026-11-03-windows-vm\design.md`, "Context", task 3.2).
`clipboard_text` was added later and recorded in the test VM on 2026-11-07, with the same `qb64pe.exe`. Its
recording matches `verification\v49_d_clipboard.out.txt` line for line, plus the 4 of the `STRING * 4` case. The
family of eight passed in the VM that day. The six `window_*` programs were added on 2026-11-12, for the
language reference, and recorded in the test VM with the same `qb64pe.exe`.
`window_display_scale` was added on 2026-11-28. Its recording is not QB64pe's yet: it is the output of QB64Rust's
build on the host at 125%, where QB64pe's build printed 0 twice. It passed in Windows Sandbox at 125% the same
day. At 100% both should print it; that is not run yet.
