# Proposal

## Why

A string of a QB64Rust program holds code page 437 text. A UTF-8 source file may hold `é` or `╔`, and the
compiler stores each as its code page 437 byte; a character outside code page 437, such as `日`, is a compile
error (spec `compiler/source-encoding`). So a program cannot hold, read or write text in most of the world's
languages, and a file it writes is not one other programs read as text.

The user answered the questions of `studies\62` on 2026-12-06 (`DECISIONS.md`): a string stays one type of
bytes, a program has one text encoding at run time with code page 437 as the default, new functions go into
standard modules, and strings are built in three stages after modules and lists. Modules and lists are built
(release 0.6.0). This change is stage 1 (`studies\62` §7 step 3). It is also the first standard module, so it
adds the way a program finds one.

## What Changes

- **A program chooses what its strings hold**, once for the whole program: code page 437 (the default) or
  UTF-8. The project's `qb64rust.toml` says `strings = "utf-8"` under `[project]`, or the main file starts
  with `$STRINGS:UTF8`. A program that chooses nothing is built exactly as before.

  ```basic
  $STRINGS:UTF8
  $EXTENSIONS:QB64RUST
  IMPORT Text
  DIM city AS STRING, ch AS LONG

  city = "東京 Zürich"
  PRINT LEN(city); Text.Count(city)        ' 14 bytes, 9 characters
  FOR EACH ch IN city
      PRINT HEX$(ch); " ";
  NEXT
  OPEN "cities.txt" FOR OUTPUT AS #1: PRINT #1, city: CLOSE #1   ' a UTF-8 text file
  ```

- **In a UTF-8 program, every string literal and `DATA` item is stored as UTF-8**, in every file. A UTF-8
  source file may then hold any character. A file declared code page 437 has its literals converted when it
  is compiled, so an old include file joins a UTF-8 program without being rewritten.
- **`LEN`, `MID$`, `ASC`, `INSTR`, `GET`, `PUT` and `_MEM` keep counting bytes**, in every program (user,
  2026-12-06). `LEN("é")` is 2 in a UTF-8 program.
- **A character is a Unicode code point, a number.** `FOR EACH ch IN s$` gives a string's characters in
  order. The loop is part of the extension `COLLECTIONS`, which already gives `FOR EACH` over a list (user,
  2026-12-09); no new extension is added.
- **The first standard module, `Text`**: `Count`, `Left$`, `Right$`, `Mid$`, `Char$`, `Code`, `Codes`,
  `FromCodes$`, `Valid`, `Utf8ToCp437$` and `Cp437ToUtf8$`. It reserves no word (user, 2026-12-06: what is a
  function goes into a standard module).
- **`IMPORT Text` finds a standard module** when neither the importing file's folder nor the project's has a
  `text.bas`. Standard modules ship inside the compiler. The standard library of `studies\52` will be found
  the same way.
- **`Text` and `FOR EACH` follow the program's choice.** In a code page 437 program each byte is one
  character, and its code point comes from the code page 437 table. So a module written with `Text` gives
  the same answers about `"é"` in either kind of program.
- **Bytes that are not UTF-8 raise no error.** Each such byte counts as one character, U+FFFD.
  `Text.Valid` tells a program beforehand.
- **A warning at `CHR$` of a constant from 128 to 255 in a UTF-8 program** (the lint `chr-above-127`):
  `CHR$(196)` is a box line in code page 437 and half a character in UTF-8. It names `Text.Char$`.
- **UTF-8 text files need nothing new.** A UTF-8 program's strings are already the bytes of such a file.
- **The screen is not changed.** `PRINT` on a `SCREEN` still draws each byte as its code page 437 character,
  so a UTF-8 program shows `é` as two characters there until stages 2 and 3. For that reason the `next`
  edition does not choose UTF-8 strings yet.
- **Not in this change.** Each is a `SOMEDAY.md` row or a later stage:
  - `PRINT` of UTF-8 text on a graphics screen (stage 2) and on a text screen (stage 3);
  - the keyboard: what `INKEY$`, `INPUT` and `_KEYHIT` give for a character above 127;
  - a Windows console's code page for a `$CONSOLE` program (measured here, task 1.3, not changed);
  - grapheme clusters, upper and lower case beyond ASCII, sorting by a language's rules, and normalization:
    each needs Unicode's tables, which change with each Unicode version (`studies\62` §5.2);
  - `Split`, `Join`, `Trim`, `Replace` and the other string helpers of `studies\52` §2: they join `Text`
    with the standard library;
  - the other encodings (UTF-16, Latin-1) and a byte order mark at the start of a file a program reads;
  - go to definition into a standard module, which has no file on disk;
  - string interpolation (`studies\62` §7: it depends on none of this).

## Capabilities

### New Capabilities
- `language/unicode-strings`: what a program's strings hold, how the program chooses, how literals and
  `DATA` items are stored in a UTF-8 program, what stays bytes, `FOR EACH` over a string's characters, bytes
  that are no character, and what the screen does with a UTF-8 program's text.
- `library/text`: the standard module `Text` and each of its functions. `library/` is a new domain for the
  standard modules shipped with the compiler; the modules of `studies\52` will be specs beside it.

### Modified Capabilities
- `compiler/source-encoding`: the three requirements that store a UTF-8 file's text as code page 437 bytes,
  and refuse a character outside it, now hold for a program whose strings are code page 437.
- `language/modules`: "Finding the module's file" looks for a standard module last, and a new requirement
  says what a standard module is.
- `compiler/lints`: two new lints, `chr-above-127` and `hides-standard-module`.

## Impact

- `crates\base`: the program's string encoding as a type; the table of code page 437 in `cp437.rs` is
  reused.
- `crates\syntax`: the `$STRINGS` line and where it may stand; a precompiler name that is true in a UTF-8
  program; the loader's third place to look for a module.
- `crates\builtins`: the text of `text.bas`, embedded as `color0.bi` is.
- `crates\sema`: `literal_text` stores UTF-8 in a UTF-8 program; `FOR EACH` over a string; the two lints.
- `crates\codegen-cpp`: a small helper header `text_rt.h` that reads the next character of a string.
- `crates\driver`, `crates\lsp`: the `strings` key of `[project]`, the build cache's key, and the same
  setting in the editor's checks.
- libqb: no edit.
- Documents: `DECISIONS.md`, `DIVERGENCES-QB64PE.md` (QB64pe rejects `$STRINGS`), `docs\MANUAL.md`, a new
  reference chapter for Unicode strings and one for the `Text` module, pages for `$STRINGS` and `FOR EACH`,
  the pages of `CHR$`, `ASC`, `LEN` and `$EXTENSIONS`, `studies\62`, `STATUS.md` and `SOMEDAY.md` rows.
- Tests: no `qb64pe.exe` recording exists for a UTF-8 program. Each program is judged by a reviewed output
  of our own. Where the text is ASCII or code page 437, a twin in plain QB64 that QB64pe records must print
  the same (`studies\62` §6).
