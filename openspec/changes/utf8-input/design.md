# Design

## Context

Motivation: `proposal.md`, "Why". The rulings that bound the design:

- `STRING` stays one type of bytes, and a program has one string encoding at run time (`DECISIONS.md`
  2026-12-06; spec `language/unicode-strings`).
- libqb learns the program's encoding from the flag `qb64rust_strings_utf8`, set by a UTF-8 program's C++
  before `main` (`utf8-screen`, design D1). Every new path starts with `if (qb64rust_strings_utf8)`.
- The keyboard, a Windows console's code page and UTF-8 strings in `next` are one change, with the edition
  last (user, 2026-12-09).
- `INKEY$` gives a typed character's bytes in one call, and `INPUT$(n)` from the keyboard counts keys (user,
  2026-12-11, each the recommended answer with the panel's view).
- New functionality is not held to QB64pe compatibility (`AGENTS.md` working rule 20).

**What libqb does today** (read 2026-12-11):

- GLFW's char callback (`src\keyboard.cpp`, near line 2140) passes each typed code point to
  `keydown_unicode` (line 1398). A code point below 128 goes to `keyboard_keydown` as it is. One that
  `unicode_to_cp437` finds in `codepage437_to_unicode16` goes there as its code page 437 byte. A fullwidth
  ASCII form (U+FF01 to U+FF5E) and the ideographic space (U+3000) become ASCII. Any other gets the flag
  `UC` and reaches only `_KEYHIT`.
- `keyboard_keydown` (line 1507) pushes a key into the BIOS ring buffer at `cmem[0x41e]` with
  `keyboard_push_bios_keystroke(b1, b2)`: 16 entries of a character byte and a scancode, head at `0x41a`,
  tail at `0x41c`. `qbs_inkey` (line 1299) pops one entry: one byte, or `CHR$(0)` and the scancode.
- The char callback decides `willGoToInkey` (line 2163). When a code point will not reach `INKEY$`, it
  keeps the physical key pending, so that its release can produce the key's fallback character.
- `qbs_input` (`libqb-cpp\input.cpp`, line 112) waits for a key of one byte (`key->len != 1`), appends it to
  the line and echoes it with `qbs_print`. Backspace removes one byte and reprints the line byte by byte.
  In a console it reads `fgetc(stdin)`.
- `func_input` (`libqb.cpp`, line 2601), `INPUT$(n)` from the keyboard, keeps the first byte of each
  `qbs_inkey` result until it has `n` bytes.
- `main` (`libqb.cpp`, line 4195) attaches to the parent's console on Windows. Nothing sets a console code
  page.
- `sub__screenprint` (`libqb-cpp\screen-capture.cpp`, line 562) types each byte through `VkKeyScan`, which
  has no key for `é` on most layouts.

**Outside fact: reading UTF-8 from a Windows console.** With the input code page set to 65001, `ReadFile`
and `ReadConsoleA` returned a zero byte for each non-ASCII character typed. The conhost bug is
microsoft/terminal issue 4551, closed on 2023-02-28 by pull request 14745 ("Remove TranslateUnicodeToOem
and all related code"). Issue 16020 ("ReadConsole does not work with utf-8 codepage", 2023-09) says problems
remained, and Windows 10's conhost predates the fix. `ReadConsoleW` gives UTF-16 on every version. Checked
with `gh` on 2026-12-11.

**The panel's view** (role-played, `docs\rules\panel.md`), on the design below:

- **Pragmatic engineer:** one table of 16 code points beside the BIOS buffer is the whole keyboard change;
  `PEEK` and `POKE` of the buffer keep working. Agrees that the console sets only the output code page and
  reads with `ReadConsoleW`, so no Windows version is a special case.
- **QB64 engineer:** old code that tests `LEN(k$) = 2` for an arrow key takes `é` for an extended key in a
  UTF-8 program. The `INKEY$` page must say to test `ASC(k$) = 0`. Asks that `_KEYHIT` stay as it is, since
  games read key codes from it.
- **Compiler and languages engineer:** the edition gains a `strings` default beside `encoding`, and the
  rule "no edition sets it" in `settings.rs` goes. `$STRINGS:CP437` and `strings = "cp437"` still go over
  it.
- **Rust engineer:** the edition's default goes through `EditionDefaults`, as `encoding` does, so the
  language server, the build cache and `--edition next` with no settings file get it from one place.
- **Test engineer:** typed text can only be measured with real key events: the sandbox family, in the test
  VM, where `_SCREENPRINT` types into the program's window. The console reader's conversion is a pure
  function and gets a libqb unit test. The edition change gets driver tests.
- **A teacher of beginners** (added because a beginner meets `INPUT` first): `INPUT "Name"; n$` must
  echo `José` as typed, on the default `SCREEN 0`, whose cells hold code page 437. It does: `é` has a code
  page 437 byte. A name in Chinese shows `?` there, as `PRINT` does, and the variable holds the right bytes.

## Goals / Non-Goals

**Goals:**

- A code page 437 program runs the same libqb paths as before: no recording changes.
- A UTF-8 program gets the UTF-8 bytes of every character typed, in a window and in a Windows console.
- `next` chooses UTF-8 strings, with the old choice one key away.

**Non-Goals:**

- `_KEYHIT`, `_KEYDOWN`, `ON KEY` and `INP(&H60)`, which deal in keys, not text.
- An input method's composition shown inside the program's window.
- Text in a window's title, message boxes, `_CLIPBOARD$` and file names.

## Decisions

### D1. A code point beside each entry of the BIOS buffer

- **A table of our own:** `static uint32_t qb64rust_key_codepoint[16]` in `src\keyboard.cpp`, one per entry of
  the ring buffer; the entry at tail `t` is index `(t - 30) / 2`.
- **`keydown_unicode`**, when the flag is set and the code point is above 127, keeps it in
  `qb64rust_key_pending` before it calls `keyboard_keydown`, and clears it after.
- **`keyboard_push_bios_keystroke`** writes `qb64rust_key_pending` into the entry's slot (0 when none) and
  clears it, so only the entry that the typed character made gets it.
- **A character code page 437 lacks**, which today gets `UC` and no entry: after `keyboard_keydown` returns,
  if the code point is still pending, `keydown_unicode` pushes an entry of byte 63 (`?`) and scancode 0 with
  it. `PEEK` of the buffer sees `?`.
- **Fullwidth forms and U+3000** keep QB64pe's ASCII key for `_KEYHIT` and `ON KEY`, and their entry gets the
  code point, so `INKEY$` gives the character typed.
- **`qbs_inkey`**, when the flag is set and the popped entry's slot holds a code point, gives its UTF-8 bytes
  (two to four) in place of the entry's byte, and clears the slot. An entry made by `POKE` has slot 0 and is
  read as before.
- **The char callback's `willGoToInkey`** is true for every code point when the flag is set, since every one
  now reaches `INKEY$`; so no fallback character follows on the key's release.
- **`_KEYCLEAR`** empties the buffer by moving head and tail; the slots are cleared when read, so a slot left
  behind is never read.
- The UTF-8 encoder is `qb64rust_utf8_put` in `src\qb64rust-utf8.cpp`, beside the decoder.

*Alternative: one byte per entry, so a character takes two to four entries.* The user chose one call per
character (2026-12-11), and four entries of 16 for one `東` would fill the buffer.

### D2. `INPUT` and `LINE INPUT` in a window

In `qbs_input`, when the flag is set:

- A key of more than one byte whose first byte is 192 or more is a character, and is taken like a key of one
  byte. `CHR$(0)` and a scancode is still not.
- Backspace removes the line's last character: the bytes back to and with the last one that is not
  `10xxxxxx`.
- The reprint after backspace prints the line one character at a time, each with `qbs_print`, as today's loop
  does one byte at a time.
- Invalid input (a letter in a number) goes to backspace, as today, which now removes the character typed.

### D3. `INPUT$(n)` from the keyboard counts keys

In `func_input`'s keyboard path, when the flag is set: each `qbs_inkey` result of one byte, or of a
character (D2's test), is appended whole with `qbs_add`, until `n` keys are taken. The result's `LEN` may be
more than `n`. `CHR$(0)` and a scancode adds its first byte, as today. Files and redirected standard input
keep counting bytes.

### D4. The Windows console

- **Output:** in `main`, after the console is attached, when the flag is set and `GetConsoleOutputCP()`
  answers (a console exists): remember the code page, call `SetConsoleOutputCP(CP_UTF8)`, and put the old
  one back with an `atexit` handler. A program that ends through `exit` runs it; a crash leaves the console at
  UTF-8, which `chcp` resets.
- **Input:** `int qb64rust_stdin_getc()` in `src\qb64rust-utf8.cpp`. When the flag is set and standard input
  is a console (`GetConsoleMode` succeeds), it fills a queue of bytes from `ReadConsoleW`, a line at a
  time, converted to UTF-8 by `qb64rust_utf16_to_utf8`, with `\r\n` as `\n`. Otherwise, and on Linux and
  macOS, whose terminals give UTF-8, it is `fgetc(stdin)`. `qbs_input`'s console branch calls it.
- **The input code page is not set.** `ReadConsoleW` does not read it, so the conhost bug of the Context does
  not apply.
- `qb64rust_utf16_to_utf8` joins a surrogate pair, and gives U+FFFD for a surrogate alone.

### D5. `_SCREENPRINT` in a UTF-8 program

On Windows, when the flag is set, a character above 127 of the text is decoded with `qb64rust_utf8_next`
and sent with `SendInput` as `KEYEVENTF_UNICODE` events, one per UTF-16 unit, down and up. Windows turns
them into `WM_CHAR` (a `VK_PACKET` key), which reaches GLFW's char callback. Characters below 128 keep
today's code. Other platforms keep theirs.

### D6. The next edition chooses UTF-8 strings

- `EditionDefaults` gains `strings: Option<StringEncoding>`: `Some(Utf8)` for `next`, `None` for `qb64pe`.
- `settings.rs` starts `strings` from the edition's default, as it does `encoding`, and the `[project]`
  key goes over it. `Settings::load`'s path without a settings file sets it too, so `--edition next p.bas`
  gets it.
- The main file's `$STRINGS` line still goes over both.
- The edition's line in `--list-editions` names UTF-8 strings.
- `next` is breaking for a project already on it: `CHANGELOG.md` says so, with the lint `chr-above-127` and
  `strings = "cp437"` as the ways through.

### D7. The places changed in libqb

Each named in `DIVERGENCES-QB64PE.md` D-094: `keydown_unicode`, the char callback's `willGoToInkey`,
`keyboard_push_bios_keystroke` and `qbs_inkey` (`src\keyboard.cpp`); `qbs_input` (`libqb-cpp\input.cpp`);
`func_input` and `main` (`libqb.cpp`); `sub__screenprint` (`libqb-cpp\screen-capture.cpp`). The new
functions are in `src\qb64rust-utf8.cpp`. A check is narrowed with
`check quick --builtins "INKEY$ INPUT LINE INPUT INPUT$ _SCREENPRINT"`.

### D8. Tests

- **The sandbox family** (`tests\sandbox\`, run in the test VM). Each new program is a UTF-8 program that
  types with `_SCREENPRINT` into its own window and writes the bytes it read to `out.txt`:
  - `INKEY$` of `é`, `東`, `€` and `a`, and `ASC` of each byte;
  - `LINE INPUT` of `Josè`, a backspace, then `é` and Enter, with `LEN` and the bytes of the result, and
    the cells of the echo through `SCREEN()`;
  - `INPUT$(2)` of `é` and `a`.
  QB64pe has no recording of a UTF-8 program: the expected `out.txt` is reviewed and committed as the
  family's other outputs are, and the runner's record mode skips these programs.
- **A code page 437 twin**: the same `INKEY$` program without `$STRINGS:UTF8`, typing `a`, gives what it
  gives today: shows the flag's other branch unchanged.
- **The console reader:** a libqb unit test in `tests\libqb\` of `qb64rust_utf16_to_utf8` (ASCII, `é`,
  `東`, a surrogate pair, a surrogate alone, `\r\n`) and of `qb64rust_utf8_put`.
- **The console's output code page:** a sandbox program, `$CONSOLE:ONLY`, that reads
  `GetConsoleOutputCP` through `DECLARE LIBRARY` and writes it to `out.txt` (65001).
- **The edition:** driver tests of `settings.rs` (the edition's default; the key over it; `--edition next`
  with no file), and a verification program with a `qb64rust.toml` of `edition = "next"` that prints
  `LEN("é")`.
- **Nothing chosen:** the sandbox's existing `screenprint_inkey` passes with its recording, and the corpus's
  programs that read the keyboard are unchanged (their C++ does not change).

## Risks / Trade-offs

- **`LEN(k$) = 2` taken as an extended key** → the `INKEY$` page says to test `ASC(k$) = 0`; a UTF-8 program
  is new code, or code the lint has pointed at.
- **A project on `next` changes meaning** → named in `CHANGELOG.md` as breaking, with `strings = "cp437"`.
- **The console left at UTF-8 after a crash** → the handler runs on every `exit`; `chcp` restores by hand.
- **`_SCREENPRINT`'s Unicode events behave differently under some input methods** → the sandbox VM is the
  test, with its US layout.
- **A slot table beside `cmem`** → cleared on every read; a `POKE`d entry has slot 0.

## Migration Plan

Nothing changes for a code page 437 program. A project on `next` is rebuilt as a UTF-8 program; `qb64rust
-w` lists each `CHR$` above 127, and `strings = "cp437"` keeps the old meaning.

## Open Questions

None that change the spec.
