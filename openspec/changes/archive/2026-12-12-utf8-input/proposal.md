# Proposal

## Why

A UTF-8 program (`$STRINGS:UTF8`, or `strings = "utf-8"` in `qb64rust.toml`) holds UTF-8 in its literals,
its text files and the module `Text` (OpenSpec change `utf8-strings`), and draws its text on the screen as
characters (`utf8-screen`). What the user types does not follow:

- `INKEY$`, `INPUT` and `LINE INPUT` give a typed `é` as its code page 437 byte, 130, which is no character
  in UTF-8, so `INPUT` echoes `?` and the variable holds a wrong byte.
- A typed character that code page 437 lacks, such as `€` or `東`, never reaches `INKEY$` at all.
- A `$CONSOLE` program on Windows writes UTF-8 bytes to a console whose code page is usually 437 or 850, so
  `PRINT "é"` shows `Ã©`.

Until these work, the `next` edition cannot choose UTF-8 strings. The user ruled on 2026-12-09 that the
keyboard, a Windows console's code page and UTF-8 strings in `next` are one change, with the edition last
(`DECISIONS.md`, "Unicode strings are finished in two changes"). This is that change, step 5 of `studies\62`
§7.

## What Changes

- **`INKEY$` gives a typed character's UTF-8 bytes in a UTF-8 program**, all of them in one call (user,
  2026-12-11). Any character the keyboard or an input method produces arrives, not only those of code page
  437. Arrow and function keys stay `CHR$(0)` and a scancode.

  ```basic
  $STRINGS:UTF8
  DO: k$ = INKEY$: LOOP UNTIL k$ <> ""
  PRINT LEN(k$)   ' 2 for é, 3 for 東, 1 for a
  ```

- **`INPUT` and `LINE INPUT` take typed characters** in a window: the echo shows the character, the
  variable holds its UTF-8 bytes, and backspace removes the whole character.
- **`INPUT$(n)` from the keyboard counts keys** in a UTF-8 program (user, 2026-12-11): `INPUT$(1)` waits for
  one key and gives its whole character. From a file or redirected input it counts bytes, as before.
- **A Windows console shows UTF-8.** A UTF-8 program sets its console's output code page to UTF-8 and puts
  the old one back when it ends. Typed console input is read as UTF-16 and given to the program as UTF-8.
- **`_SCREENPRINT` types any character** in a UTF-8 program on Windows, as a Unicode key event.
- **The `next` edition chooses UTF-8 strings.** `strings = "cp437"` or `$STRINGS:CP437` goes over it.
  **BREAKING** for a project with `edition = "next"`: `LEN("é")` becomes 2, and `CHR$(196)` is half a
  character. The lint `chr-above-127` names each such `CHR$`.
- **A program whose strings are code page 437 is not affected**: libqb's new code runs only when the program
  says its strings are UTF-8.
- **Not in this change:**
  - `_KEYHIT` and `_KEYDOWN`, which give key codes, not text: unchanged;
  - text in a window's title, message boxes and file names (`SOMEDAY.md`);
  - the console's input code page, which `ReadConsoleW` makes unneeded (design D4).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/unicode-strings`: the next edition sets the program's strings; new requirements for typed
  characters (`INKEY$`, `INPUT`, `LINE INPUT`, `INPUT$`), the Windows console and `_SCREENPRINT`.
- `compiler/editions`: `next` turns on UTF-8 strings.

## Impact

- libqb: `src\keyboard.cpp` (`keydown_unicode`, the char callback's check, `qbs_inkey`, the BIOS buffer's
  push), `libqb-cpp\input.cpp` (`qbs_input`), `libqb.cpp` (`func_input`, `main`'s console set-up),
  `src\shell.cpp` (after `AllocConsole`), `libqb-cpp\screen-capture.cpp` (`sub__screenprint`), and the
  project's own `src\qb64rust-utf8.cpp`. Each change is named in `DIVERGENCES-QB64PE.md` D-094.
- `crates\base` (`edition.rs`) and `crates\driver` (`settings.rs`): the edition's default for `strings`.
- Documents: reference pages of `INKEY$`, `INPUT`, `LINE INPUT`, `INPUT$`, `_SCREENPRINT`, `$STRINGS`,
  `$CONSOLE`; the chapters on Unicode strings and editions; `docs\MANUAL.md`; `CHANGELOG.md`;
  `studies\62`; `STATUS.md`; `SOMEDAY.md`.
- Tests: typed text is measured in the sandbox family, in the test VM, where `_SCREENPRINT` types into the
  program's own window. The console reader's conversion gets a libqb unit test. The edition gets driver
  tests and a verification program.
