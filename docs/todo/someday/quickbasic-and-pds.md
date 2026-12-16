# Someday: QuickBASIC 4.5 and BASIC PDS 7.1

Part of the someday list; `docs\todo\SOMEDAY.md` lists its files and says what the Priority and Group
columns mean. A group may have rows in several files.

## Strict QuickBASIC 4.5 mode

Not planned (QB64pe has no such mode). What it would take: `studies\archive\08-qb45-strict-mode.md`. If it is
built, it is a group of the extensions' switch that turns on its features together (`DECISIONS.md` 2026-11-18).
Its features may also turn QB64's behavior off where QB 4.5 refuses something (user, 2026-11-29: "obviously
turning things off makes sense in this sort of case"; `DECISIONS.md` 2026-11-29).

| Priority | Group | Feature | What it would do | Source |
|---|---|---|---|---|
| P4 | screen-args | `SCREENLIMITS`, in a group `QB45` | Error 5, as QB 4.5, for `COLOR 1` in `SCREEN 2` and `SCREEN 11`, a background color (`COLOR 1, 2`) in `SCREEN 12` and `SCREEN 13`, and `WIDTH` with columns other than 40 or 80 in `SCREEN 0`; `SCREEN 1: COLOR 1, 0` and `WIDTH 40` are accepted (`DIVERGENCES-QB45.md` Q-065, Q-066). Built first in the fix `quickbasic-argument-errors` and taken out before it was committed, because `qb64rust init` turns the fixes on for a new project, where `WIDTH 120` in `SCREEN 0` and `COLOR 15, 1` in `SCREEN 12` work in QB64. The checkers of that draft: wrappers of `qbg_sub_color` and `qbsub_width` that read `write_page->compatible_mode`, skipping a console page (`write_page->console`) and an image passed to `COLOR`; a `_NEWIMAGE(w, h, 13)` image counts as mode 13 | `verification\qb45\q45_screen_color_width`; `verification\v80_a2_quickbasic_screen_errors` (QB64pe's behavior); `studies\56` |
| P4 | file-width | A feature of the group `QB45`, not named yet | `WIDTH #n, columns` sets the file's line width, as in QB 4.5 and PDS 7.1, where QB64pe raises error 5 for every `WIDTH #n` (`DIVERGENCES-QB45.md` Q-067). `PRINT #` then starts a new line before an item that would pass the width, and writes an item longer than the width whole. 1 to 255 columns; 0 and 256 raise error 5, and a file number that is not open raises error 52. Needs a width per file number and the wrap in the `PRINT #` code, as `width_lprint` does for `LPRINT`, in a `qb64rust-*` file of libqb. Since it turns an error into a working statement, it could be a fix instead of a feature of `QB45` | `verification\qb45\q45_width_file`; `verification\v91_a1_width_file` (QB64pe's behavior) |
|  |  | A feature of the group `QB45`, not named yet | `SOUND f, 0` empties the background music queue, as in QB 4.5, so that a program can stop a tune it started with `PLAY "MB…"`. Measured with `tools\qb45\qb45.py` on 2026-12-13: after 14 notes were queued, `SOUND 440, 0` left `PLAY(0)` at 0 in 0 seconds, while `PLAY "MF"` and `BEEP` waited about 7 seconds for the music to end. QB64pe does nothing for a duration of 0 (`PlayWaveform` in `audio.cpp` makes a sound only for a positive duration), and has no other way to empty the queue: `_SNDSTOP` cannot reach the music's internal handle. Needs a way to drop the samples the PSG's `RawStream` holds, in a `qb64rust-*` file of libqb. Not yet recorded: needs a `q45_` program and a `DIVERGENCES-QB45.md` row. Since a duration of 0 does nothing in QB64pe, it could be a fix instead of a feature of `QB45`. Civil War Strategy plays its tunes one note at a time for this reason (`game\tunes.bm`) | QB 4.5's help for `SOUND` and `PLAY`; the measurement above |

## Popular BASIC PDS 7.1 features

Not planned yet (user, 2026-11-04). Microsoft BASIC PDS 7.1 added features that QuickBASIC 4.5 does not have, and
QB64pe never took most of them. Old programs written for PDS use them, so each one is an edit a port has to make.
The World War 2 port (2026-11-04) hit `DIR$` 16 times, `ON LOCAL ERROR` once and `CURDIR$` twice. The port
missed the `CURDIR$` calls at first, because both compilers build them without a message. `qb64rust -w` now
warns about them (the lint `pds-function`).

This would be a language extension: QB64pe rejects these forms. A program that uses them would no longer build
with QB64pe. So each goes behind the extensions' switch: one per feature, and a PDS 7.1 group that turns on
all of them (`DECISIONS.md` 2026-11-18).

The list is from memory of PDS 7.1, most popular first. Only the `DIR$`, `ON LOCAL ERROR` and `CURDIR$` rows are
measured.
Before one is built, measure what QB64pe does with the form, and measure what PDS does:
`qb45.py --compiler pds71` builds and runs a program with PDS 7.1 (`tools\qb45\README.md`, "PDS 7.1").

| Priority | Group | Feature | What a port does today | Notes |
|---|---|---|---|---|
| P3 | pds-switch | `DIR$(spec$)` and `DIR$` with no argument for the next match | Writes its own FUNCTION with `_FILES$`; a call with no argument becomes `DIR$("")` | The most common one: almost every PDS program with a file menu has it. QB64pe has no `DIR$` (measured by the port) |
| P3 | pds-switch | `REDIM PRESERVE` | Renames it to `REDIM _PRESERVE` | The same behavior under QB64's name, so it is only a second spelling |
| P3 | pds-switch | `CURDIR$` and `CHDRIVE` | Writes a `FUNCTION CURDIR$` that returns `_CWD$` without its last separator; uses `CHDIR` for `CHDRIVE` | `CURDIR$` can take a drive letter. PDS gives `C:\GAMES`, with no separator at its end unless it is a root. `_CWD$` ends with one. The warning for a bare `CURDIR$` needs no switch: it is the lint `pds-function`, built 2026-11-26 |
| P5 | pds-switch | The `CURRENCY` type: the `@` suffix, `DEFCUR`, `CCUR`, `CVC`, `MKC$` | Changes the variables to `DOUBLE` or `_INTEGER64` and rewrites the rounding | Common in business programs. A 64-bit integer scaled by 10,000. The largest row here: a new type through the whole compiler, and a record format in `GET` and `PUT` |
| P4 | pds-switch | `ON LOCAL ERROR GOTO` in a SUB or FUNCTION | Moves the handler to the main module or removes it | QB64pe rejects it with "Name already in use (ERROR)", in a SUB and in the main module (`verification\v17_d_err_on_local_error_sub`, `_main`). Our error says to use `ON ERROR GOTO` with the handler in the main module, and `ON ERROR GOTO 0` before the SUB ends: a handler set in a SUB stays active after it returns (`verification\v17_d_on_error_sub_stays`) |
| P4 |  | Measure that a `TYPE` with a fixed member array (`a(1 TO 3) AS INTEGER`) has the same bytes in a `GET` or `PUT` file in PDS 7.1 as here | Keeps the member as PDS writes it: fixed member arrays compile and run without a switch (2026-11-08: `x.a(2) = 7` prints 7 and `LEN` is 8 for an INTEGER beside three INTEGERs) | Only the layout in a file is not measured. It matters to a port that reads data files PDS wrote. One `verification\qb45\` program with `qb45.py --compiler pds71` would settle it |
| P3 | pds-switch | `BYVAL` parameters of a BASIC SUB or FUNCTION | Removes `BYVAL` and copies the parameter by hand | QB64pe allows `BYVAL` only in `DECLARE LIBRARY`. The edition `next` copies every argument (`PARAMS`), so this row is about porting PDS programs only |
| P4 |  | The add-on libraries: `FORMAT$`, the date serial functions (`DateSerial`, `Now` and the others), the financial functions | Writes its own | These are libraries, not statements; they could ship as `.bi`/`.bm` files instead of built-ins. Written in plain BASIC, they would build with QB64pe too, so they need no PDS switch. `FORMAT$` first: it is the one a game is likely to use. Each function's results to be measured with `qb45.py --compiler pds71` |

Left off on purpose: ISAM (large and rare), far strings (`SSEG`, `SSEGADD`, `StringAddress`; they only mean
something in DOS memory) and the toolbox sources (`MOUSE.BAS`, `MENU.BAS`, `WINDOW.BAS`), which are BASIC code
that compiles once `CALL INTERRUPT` does ("Deferred QB64pe features").
