# Design

## Context

Motivation: `proposal.md`, "Why". The user's rulings that bound the design:

- A language extension goes behind the switch, per file, one name per feature, with groups (`DECISIONS.md`
  2026-11-11 and 2026-11-18; spec `compiler/extensions`).
- The answers to `studies\62` §10 (2026-12-06): `STRING` stays one type of bytes, and `LEN`, `MID$` and
  `ASC` count bytes everywhere (2); a program has one text encoding at run time, chosen in the settings file
  or the main file, code page 437 by default (3); new functions go into standard modules, and only what
  needs syntax becomes a word (9); strings are built in three stages after modules and lists (10).
- The standard library is a set of modules shipped with the compiler and written here (2026-12-06).
- New functionality is not held to QB64pe compatibility (2026-12-08, `AGENTS.md` working rule 20).

`studies\62` says of itself that the rest of its string design is Claude's proposal: the warning at `CHR$`,
the rule for invalid UTF-8 and the split into stages.

**Eight points the rulings left open, answered by the user on 2026-12-09** (`DECISIONS.md`: "accept all,
fold 2 into collections"). Each was Claude's proposal, put with the panel's view below. Seven stand as
proposed; point 2 differs.

1. **The names of the choice:** the key `strings = "utf-8"` under `[project]`, and the line `$STRINGS:UTF8`
   in the main file (D2). The key `encoding` already names what a source file is saved as, so the new key
   needs another word. Other candidates: `text`, `text-encoding`, `runtime-encoding`.
2. **`FOR EACH` over a string is part of `COLLECTIONS`, and no feature is added** (D1, D4). Claude's first
   version was a feature `UTF8`, which `studies\62` §6 names. The panel split on it: the name promises
   UTF-8 strings, and the feature would only turn on a loop.
3. **The `next` edition does not choose UTF-8 strings yet.** `PRINT` on a screen draws bytes as code page
   437 until stages 2 and 3, so a `next` project that prints `é` or a box would break. It joins `next` when
   the screen draws UTF-8.
4. **In a code page 437 program, `FOR EACH` and `Text` read each byte as one character,** with the code
   point of its code page 437 character (D4, D5). The other choice is that they always read UTF-8.
5. **A byte that is no UTF-8 raises no error:** it is one character, U+FFFD (D4). This is Go's rule for
   its loop over a string: "If the iteration encounters an invalid UTF-8 sequence, the second value will be
   0xFFFD, the Unicode replacement character, and the next iteration will advance a single byte" (the Go
   specification, "For statements with range clause", <https://go.dev/ref/spec>, read 2026-12-09 through a
   search extract).
6. **The functions of `Text`,** eleven, and that a character position starts at 1, as `MID$` does (D5). A
   list's first index is 0 (user, 2026-12-06); a string's first byte has always been 1.
7. **A standard module is found last, and the project's own file wins, with a warning** (D6). A project
   that already has a `text.bas` keeps building when a release adds a standard module of that name. Python
   looks in the script's folder first too, and its tutorial calls the result "an error unless the
   replacement is intended" (<https://docs.python.org/3/tutorial/modules.html>, read 2026-12-09 through a
   search extract). The warning is the lint `hides-standard-module`.
8. **`CHR$` of a constant from 128 to 255 in a UTF-8 program is a lint warning,** not an error (D7). Such a
   byte is legal: a program may build binary data with it.

**The panel's view** (role-played, `docs\rules\panel.md`), on the eight points:

- **Pragmatic engineer:** agrees with all eight. Point 3 matters most: without it this change would break
  every `next` project that draws a box. Wants the `Text` module small; `Split` and `Trim` come with the
  standard library, and nothing here blocks them.
- **QB64 engineer:** agrees with point 4. A library author writes `Text.Char$(9472)` once and it draws a
  line in an old program and a new one. On point 1 prefers `strings`: it says what changes. Asks that an old
  include file that draws boxes with `CHR$(196)` gets a message that names the fix, which point 8 gives.
- **Compiler and languages engineer:** on point 2, a feature of its own keeps the rule "one name per
  feature", and costs one row in a table. The pragmatic engineer and the newcomer answered that a user who
  writes `$EXTENSIONS:UTF8` expects UTF-8 strings and gets code page 437. On point 5, an error would make every loop over outside data need
  a handler; Go and Rust's `from_utf8_lossy` both chose replacement. Rust's function was not looked up for
  this design.
- **Rust engineer:** wants one decoder, in C++, used by `FOR EACH` and by `Text` alike (D5), and the code
  page 437 table written from `crates\base\src\cp437.rs` so that it cannot drift.
- **Test engineer:** QB64pe is no oracle for a UTF-8 program. Point 4 gives one for part of it: a program
  whose text is all in code page 437 must print the same character counts built either way, and its
  code page 437 build has a twin QB64pe records. Wants the output compared as bytes, never as shown text.
- **A newcomer from Python or JavaScript** (added because Unicode strings are aimed at them): expects
  `LEN("é")` to be 1 and will be surprised by 2. The reference page of `LEN` must say so in its first lines
  and name `Text.Count`. Would have chosen 0 for the first character position; accepts 1 because `MID$`
  beside it uses 1.
- **A library author** (added because point 7 decides what their users meet): agrees that the project's
  file wins. Would not want a warning that cannot be turned off; a lint can.

**The panel recommended** all eight but point 2, where it split and Claude then recommended the fold.

**Read for this design:** `crates\sema\src\check\mod.rs` (`literal_text`), `crates\sema\src\check\blocks.rs`
(`EachOver`), `crates\syntax\src\modules.rs` (`find_module_file`), the loaders in `crates\driver\src\lib.rs`
and `crates\lsp\src\analysis.rs`, `crates\base\src\extensions.rs`, `crates\base\src\cp437.rs`,
`crates\builtins\src\lib.rs` (the embedded `color0.bi`), `crates\driver\src\settings.rs` (`PROJECT_KEYS`).
**Not read:** `crates\ir`, `crates\codegen-cpp`, `crates\format` and libqb. D4's and D5's claims about them
are checked by the tasks that build them.

## Goals / Non-Goals

**Goals:**

- A program that chooses nothing writes the same C++ as before. No existing snapshot or recording changes.
- One decoder of UTF-8, used by the loop and by the module.
- A standard module needs no file on the user's machine and no compiler folder, so that `qb64rust -z`, the
  language server and a later build in a web page find it the same way.
- Every refusal has a program, and every program's output is compared as bytes.

**Non-Goals:**

- The screen, the keyboard and the console window (stages 2 and 3; the proposal's "Not in this change").
- A second string type, or any change to what a built-in function of QB64pe does with a string.
- Unicode's tables: grapheme clusters, case, sorting and normalization.
- A command-line option for the string encoding. The suites build with `--no-settings`, and each test
  program carries its own `$STRINGS` line.
- A precompiler name that tells a file which encoding the program chose. D5 does not need one.

## Decisions

### D1. No new feature: the loop belongs to `COLLECTIONS`

`FOR EACH` over a string (D4) is a form of the extension `COLLECTIONS`, which already lets an expression
stand after `IN`. `crates\base\src\extensions.rs` gets no new row; the line of `COLLECTIONS` that
`--list-extensions` prints names the loop over a string too. A file with only `ENUM` on turns
`COLLECTIONS` on to loop over a string. The program's strings are not a feature at all (D2): they are one
setting for the program, and a feature is per file.

*Not chosen:* a feature `UTF8` (the user, 2026-12-09, after the panel split).

### D2. The program's string encoding

- **The value:** an enum `StringEncoding { Cp437, Utf8 }` in `crates\base\src\lib.rs`, beside the source
  encoding's type.
- **The key:** `strings` joins `PROJECT_KEYS` in `crates\driver\src\settings.rs`, read where `encoding` is
  read, with the same error for another value. `--no-settings` skips it with the rest of the file.
- **The line:** `$STRINGS:UTF8|CP437` is a metacommand of the parser (`crates\syntax\src\parser\meta.rs`),
  under the placement rule of `$EXTENSIONS`: before the first statement. `ParsedProgram`
  (`crates\syntax\src\program.rs`) carries the main file's line. A line in an included file or a module is
  an error in `sema`, where the program-wide metacommands of a module file are refused today
  (`crates\sema\src\check\mod.rs`).
- **The order:** the line, then the key, then code page 437. `sema`'s `Checker` gets the resolved value
  from the driver and the line from the tree, and holds one `strings: StringEncoding`.
- **The build cache:** the resolved value joins the key of `crates\driver\src\build.rs`, as the edition's
  resolved settings do.
- **The editor:** `crates\lsp\src\analysis.rs` reads the same key through the same function, so a document
  is checked as its build is.
- **No edition sets it** (open point 3). `--list-editions` prints what it prints today.
- **A UTF-8 program's files are UTF-8 when they declare nothing** (user, 2026-12-09, after task 1.2): a file
  in the settings file's folder or below it, or with no settings file in the main file's folder or below it,
  that has no `'$ENCODING` line and no `encoding` key covering it is UTF-8. This is step 4 of spec
  `compiler/source-encoding`, "A file's encoding", the rule `edition = "next"` already follows. A file
  outside that folder, such as an old library's, stays code page 437 and its strings are converted (D3).
- **So the value is needed before the parse.** A file's encoding is set when the loader adds it to the
  `SourceMap` (`SourceFile::project_encoding`), before it is lexed. The driver, the unit-test runner and the
  language server therefore find the main file's `$STRINGS` line with a scan of its bytes before the parse,
  as `crates\syntax\src\encoding.rs` finds an `'$ENCODING` line: a function `strings_line` beside `scan`,
  which reads the lines before the first statement. The resolved value then gives the loader's project
  encoding (`FileLoader::with_project`), with the main file's folder as the project's folder when there is
  no settings file. The parser still reads the line as a metacommand, for its placement errors.

*Why the line needs no place above `$INCLUDE`:* it is found by the scan, which reads only the main file.
An included file's line is refused in `sema`.

**What QB64pe does with the line** (`verification\v88_a1_strings_line`, measured 2026-12-09): "Syntax error"
at line 1, `$STRINGS:UTF8`. A UTF-8 file with no `'$ENCODING` line (`v88_a4_utf8_file_no_line`) is read as
its bytes: `PRINT LEN("日")` prints ` 3`, and the three bytes are 230, 151 and 165. QB64Rust prints the same,
since such a file is code page 437 (spec `compiler/source-encoding`, "A file's encoding", step 4).

### D3. Storing a literal: `literal_text` in `crates\sema\src\check\mod.rs`

One function gives the bytes of every string literal and `DATA` item today. It becomes a table of four
cases:

| The file is | The program's strings are | The bytes stored |
|---|---|---|
| code page 437 | code page 437 | as written (today) |
| UTF-8 | code page 437 | each character's code page 437 byte; an error for one that has none (today) |
| UTF-8 | UTF-8 | as written |
| code page 437 | UTF-8 | a byte above 127 as the UTF-8 of its code page 437 character; below 128 as written |

- The fourth case is a new function `utf8_of` in `crates\base\src\cp437.rs`, over the table `char_of`
  already has.
- The error of the second case gains a sentence that names `$STRINGS:UTF8`.
- A UTF-8 file's bytes are already checked to be valid UTF-8 (`utf8_files_valid`), so a literal of the
  third case is valid when it leaves the compiler.
- `$VERSIONINFO` and file names in metacommands do not go through `literal_text` and do not change.

**A code page 437 file that holds UTF-8 bytes on purpose.** Spec `compiler/lints` has a scenario of a file
declared `'$ENCODING:CP437` whose strings hold UTF-8 bytes for `_UPRINTSTRING`. In a UTF-8 program the
fourth case encodes those bytes a second time. The file's declaration says code page 437, and the compiler
follows it. The reference chapter names the fix: declare the file UTF-8.

### D4. `FOR EACH` over a string

- **Parsing** (`for_each_block`, `crates\syntax\src\parser\blocks.rs`): an expression stands after `IN`
  when `COLLECTIONS` is on. Nothing changes in the parser.
- **Checking** (`crates\sema\src\check\blocks.rs`): the source's type decides. A string expression gives a
  new case `EachOver::Chars`. With `COLLECTIONS` off, the source is a name, and a name of a string variable
  is the error of the spec's "FOR EACH over a string where the feature is off", in place of today's "is no
  enum". The variable is checked against the seven numeric types the spec
  lists.
- **Lowering**, as `EachOver::Items` does it: a hidden string variable takes a copy of the source before
  the first pass, and a hidden `LONG` holds the byte position. Each pass asks one new operation for the
  code point at the position and moves the position on. The loop ends when the position passes the copy's
  length. So a change of the source in the body does not change the loop.
- **The new operation** is the only addition to `crates\ir`: "the next character of a string". The code
  generator writes it as a call of `qbr_text_next` (D5), with the program's string encoding as a constant
  argument.
- **A code page 437 program** uses the same lowering. The helper then takes one byte and looks its code
  point up.
- **What is invalid** (the spec's "Bytes that are no character"): a byte that starts no sequence, a
  sequence cut short, an encoding longer than the code point needs, a surrogate, and a number above
  1114111. Each gives 65533 and moves one byte on.

### D5. The `Text` module: BASIC over one helper header

- **The module is a BASIC file,** `crates\builtins\src\text.bas`, embedded as `color0.bi` is
  (`include_bytes!` in `crates\builtins\src\lib.rs`). It starts with `$EXTENSIONS:MODULES, COLLECTIONS`,
  `MODULE Text` and its `EXPORT` list.
- **The helper header** is `crates\codegen-cpp\src\text_rt.h`, pasted into the generated C++ as
  `collections_rt.h` is, only when the program has a loop over a string or imports `Text`. It holds:
  - `qbr_text_next`: the code point at a byte position, and the position after it;
  - `qbr_text_encode`: the bytes of a code point, as a number and a count;
  - the code page 437 table, both ways.
- **The module reaches the header through a `DECLARE LIBRARY` block,** which a module file may hold (spec
  `language/modules`, "A C library in a module"). The block names no header file, so nothing is looked for
  on disk. The hidden procedures are not in the `EXPORT` list.
- **The helpers take and give numbers only.** A string that C gives back ends at its first zero byte, and
  `Text.Char$(0)` is one zero byte. So `Text.Left$` asks the helper for a byte offset and cuts with
  `LEFT$`, and `Text.Char$` builds its bytes with `CHR$`.
- **A string reaches a helper whole, as an address: so each helper also takes the length.** A block with
  no library name writes no prototype, and passes a `STRING` as `(char*)(s)->chr`. Measured on 2026-12-09
  with a two-function module over the C library: `memcmp` saw the bytes after a zero byte, and `strlen`
  stopped at it, for a variable and for a temporary alike. So `Text.Count` calls
  `qbr_text_chars(s, LEN(s))`, and the helpers take `const char*`.
- **The program's encoding is a constant of the generated C++,** which the helpers read. The module's BASIC
  text is the same in both kinds of program.
- **The code page 437 table** in `text_rt.h` is checked against `crates\base\src\cp437.rs` by a unit test
  in `crates\codegen-cpp`.

*Alternative: the module's functions as hidden built-ins of the compiler.* Shorter, but then the standard
library is compiler code, and the user's ruling is that it is modules. The header is the one part that
must be C++.

*Alternative: all of it in BASIC, with a precompiler name for the encoding.* It needs a second decoder,
written in BASIC, which must agree with the loop's on every invalid sequence.

### D6. Standard modules: found last, embedded

- **One function** in `crates\syntax\src\modules.rs`, `standard_module(name)`, gives a standard module's
  shown name and text from a table in `crates\builtins`. Each row may name a helper header of
  `crates\codegen-cpp`.
- **`load_modules` calls it** when a loader's `load_module` gives `NotFound` for an `IMPORT` with no
  `FROM`. So the three loaders get it in one place: the command line's (`crates\driver\src\lib.rs`), the
  unit-test runner's (`crates\driver\src\unit_tests\loader.rs`) and the language server's
  (`crates\lsp\src\analysis.rs`). It adds the text to the `SourceMap` once, under the name
  `internal\support\modules\text.bas`, as `color0.bi` is added.
- **A procedure a module exports may have a built-in's name** (user, 2026-12-09): the spec's `Text.Left$`,
  `Text.Right$` and `Text.Mid$` need it. The checker marks such a procedure; a call by the name alone skips
  it, so inside the module `LEFT$` is the built-in, and only `Text.Left$` reaches it. A bare import of it
  is an error.
- **An error raised in a standard module is raised at the caller's statement** (user, 2026-12-09). The
  code generator writes a standard module's statements with no event check, as below `$CHECKING:OFF` but
  with their index checks. The error stays pending until the calling statement's check, which gives its
  line to `ERL`, `_ERRORLINE` and the message, as a built-in's error does.
- **The program names the helper headers it needs:** the typed program and the IR carry `helpers`, the
  header of each standard module imported, and the code generator pastes `text_rt.h` for `text`.
- **The file's settings:** a standard module is outside every project's folder, so no `[extensions]` table
  and no `encoding` key reaches it. Its own lines say what it uses, and its text is ASCII.
- **The message of a module not found** gains a sentence that the name is no standard module.
- **The build cache** already hashes the text of every imported module.
- **The lint `hides-standard-module`** (`crates\sema\src\lints.rs`): the loader records, for each `IMPORT`
  with no `FROM`, whether the file it found has a standard module's name.
- **In the editor,** completion after `Text.` and hover come from the module's tree, as for any module. Go
  to definition has no file to open and answers nothing; that is a `SOMEDAY.md` row. References leave out
  the module's places, and a rename of one of its names is refused. Signature help looks up a dotted name's
  procedure in the module the first part names, for every module.
- **The other builds treat its code as a built-in's** (Claude, 2026-12-09, from the user's ruling that its
  errors are raised at the caller's line). Coverage counts none of its statements, the value trace records
  none of its values, the call trace pushes no frame for it, and the debug symbol file lists none of its
  procedures, so the debug adapter steps out of them as out of libqb. No record names its file, which no
  disk holds: `tools\coverage\coverage.py` stopped on a record that named it.

### D7. The lint `chr-above-127`

In `crates\sema\src\lints.rs`, beside `sets-clock`: each call of `CHR$` whose argument the constant
evaluator gives as 128 to 255, in any file of a UTF-8 program. The message gives the byte's code page 437
character from `char_of` and names `Text.Char$` with its code point. It is on by default, and the `[lints]`
table turns it off.

### D8. The formatter, the editor's grammar and the other builds

- **The formatter** keeps a literal's bytes today. `$STRINGS` is laid out as the other metacommand lines
  are; task 5.1 reads `crates\format` and adds the word if the lines are listed by name.
- **The grammar** (`vscode\syntaxes`): the same check for `$STRINGS`.
- **The debugger** shows a string's bytes as it does today.
- **The value trace, the call trace and coverage** see the loop as the list loop: statements over hidden
  variables. The hidden variables get no trace entry, as the list loop's do not.
- **The wasm target** compiles the same C++. `text_rt.h` uses no library beyond what `collections_rt.h`
  uses.

### D9. Tests without a QB64pe recording

As D15 of `lists-and-maps`:

- **A new verification family**, `v88`. `qb64pe.exe` records each program once, as rejected. Our reviewed
  outputs go to `tests\verification\diverged\`. What QB64pe gives for each form, measured 2026-12-09:
  `$STRINGS:UTF8` is "Syntax error" at its line (`v88_a1`); `FOR EACH c IN s$` is "Expected FOR name =
  start TO end" at the loop's line (`v88_a2`), as over a `LONG` (`v85_a5`); `IMPORT Text` is "Syntax error"
  at its line (`v88_a3`), as `IMPORT Words` (`v84_a4`).
- **`inputs::extension_programs_are_judged_by_their_diverged_output`** (`crates\driver\tests\it\inputs.rs`)
  covers a program with a `$EXTENSIONS` line. It is widened to a program with a `$STRINGS` line, and the
  rule in `docs\rules\testing.md` gets the same words.
- **Twins.** A program whose text is all code page 437 is built twice: as a UTF-8 program and as a code
  page 437 program. Both must print the same character counts and code points. Where the code page 437
  build uses no new form, QB64pe records it.
- **Bytes, not pictures.** Every program prints numbers (`LEN`, `ASC`, code points) or writes a file that
  the test reads back as bytes. No expected output depends on how a console shows `é`.
- **Every refusal has a frontend snapshot,** and each accepted form has a twin with the feature off.
- **The decoder** has a unit-level program that walks a table of invalid sequences: each row is the bytes
  and the code points expected. A fuzz run of the parser with `$STRINGS:UTF8` sources runs 60 s.
- **The tools:** one program built with coverage, the value trace and the call trace, stepped in a debugger
  test, and built for wasm.

## Risks / Trade-offs

- **`LEN("é")` is 2 in a UTF-8 program** → the user's ruling, and Go's and Rust's price. The reference
  pages of `LEN`, `MID$`, `ASC` and `CHR$` say so and name the `Text` function beside each.
- **A UTF-8 program that prints to a screen shows wrong characters above 127** → this is why no edition
  chooses it yet. The chapter and the page of `$STRINGS` say it in their first lines. Stages 2 and 3 end it.
- **An old library with `CHR$(196)` in a UTF-8 program** → the lint names each place and the replacement.
  It is the one place where old and new code do not mix freely (`studies\62` §5.2).
- **A code page 437 file with UTF-8 bytes in its strings** → D3's last paragraph.
- **A Windows console shows a UTF-8 program's output wrongly** → measured 2026-12-09 on a Windows 11 whose
  console code page is 437 (`verification\v88_a5_console_bytes`): a `$CONSOLE:ONLY` program that prints the
  bytes 0xC3 0xA9 shows `├⌐` in a console window, the code page 437 characters of the two bytes, built by
  QB64pe and by QB64Rust alike. With its output redirected to a file, the file holds 0xC3 0xA9 and a line
  end. This change does not set the console's code page.
- **A project's `text.bas` hides the standard module without the author knowing** → the lint.
- **A zero byte in a string passed to the helper** → D5; task 4.1 checks it first.
- **Two tables of code page 437** (Rust and C++) → a unit test compares them.
- **`FOR EACH` over a string is slower than a loop with `ASC`** → not measured. The loop copies the string
  once and decodes one character a pass.

## Migration Plan

Nothing migrates. A program that chooses nothing is unchanged. A project turns UTF-8 strings on with one
line, and `qb64rust -w` then lists each `CHR$` to look at. To go back, remove the line.

## Open Questions

Answerable later without changing the specs or the tasks:

- Whether a Windows console's code page is set to UTF-8 when a UTF-8 `$CONSOLE` program starts. It waits
  for task 1.3's measurement and is put to the user with stage 2.
- When UTF-8 strings join the `next` edition: with stage 2, or only with stage 3.
