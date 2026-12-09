# Tasks

Standing rules: CLAUDE.md. As with `ENUM`, `MODULES` and `COLLECTIONS`, a UTF-8 program has no `qb64pe.exe`
output: it is judged by a reviewed output of our own, compared as bytes, and where one can be written by a
twin (design D9).

## 1. Before the code

- [x] 1.1 Put the eight open points of `design.md`, "Context", to the user with the panel's view, and
  record the answers in one `DECISIONS.md` row that names this change. Change the specs, the design and
  these tasks where an answer differs. Verify: the row is there, and `design.md` says for each point whose
  choice it now is. *Done 2026-12-09:* the user accepted seven as proposed and folded point 2 into
  `COLLECTIONS`; the delta of `compiler/extensions` and the task that added a feature were removed.
- [x] 1.2 Start a verification family with the next free number (check that it is free). Measure with
  `qb64pe.exe`, one program each, what it does with `$STRINGS:UTF8`, with `FOR EACH c IN s$`, with
  `IMPORT Text`, and with a UTF-8 file that holds `PRINT LEN("日")` and no `'$ENCODING` line, and record at
  which line. Add the family's line to `verification\README.md`. Verify: the four recordings exist; write
  what each shows into `design.md` under D2 and D9.
- [x] 1.3 Measure what a Windows console window shows for a `$CONSOLE:ONLY` program that prints the bytes
  0xC3 0xA9, and what the same program writes to a redirected file. One program, run by hand on the host;
  it opens no port and starts no child process. Verify: both results are written into `design.md`,
  "Risks", in place of "not known", and into the family's line in `verification\README.md`.

## 2. The program's strings

- [x] 2.1 Add `StringEncoding` and the `strings` key of `[project]` (design D2): `settings.rs`, the build
  cache's key, and the language server's settings. Add `strings_line`, the scan of the main file's
  `$STRINGS` line before the parse, and give a UTF-8 program's loaders UTF-8 as the project's encoding
  (design D2, the user's answer of 2026-12-09). Verify: CLI tests for "The project's key", "A bad value",
  "No settings file wanted", "The next edition" and "The key changed" of spec `language/unicode-strings`,
  and for the three scenarios "A UTF-8 program …" of spec `compiler/source-encoding`, "A file's encoding";
  unit tests of `strings_line`; `cargo test -p qb64rust-driver -p qb64rust-lsp`. Until 2.3 the key changes
  nothing a program prints, so these tests are finished in 2.3.
- [x] 2.2 Parse the `$STRINGS` line and refuse it where it may not stand (design D2). Make its reference
  page with `reference.py skeleton $STRINGS` and write it; the page's first lines say that a screen draws
  bytes. Verify: frontend snapshots for "Another value", "Below a statement", "In an included file or a
  module" and "Two lines that disagree"; a unit test in `crates\syntax` for "At the top of the main file";
  the parser's fuzz target runs 60 s without a panic; `reference.py render` and `--check`.
- [x] 2.3 Store literals and `DATA` items by the table of design D3: `utf8_of` in `cp437.rs`, the four
  cases in `literal_text`, and the new sentence of the error for a character outside code page 437. Edit
  the page `meta-encoding.md` and the pages of `LEN`, `MID$`, `ASC` and `CHR$` (each names the `Text`
  function beside it), and start the chapter `unicode-strings.md`. Verify: verification programs with
  reviewed outputs for both requirements "Text of … in a UTF-8 program", "What keeps counting bytes", "The
  main file's line wins", "Below an include line", "A text file holds the string's bytes", "The screen
  draws bytes" (a screen program) and "A program's output holds the string's bytes"; the changed frontend
  snapshot of "A Japanese character"; no other existing snapshot changes; unit tests of `utf8_of` for the
  bytes 0 to 255; `cargo test -p qb64rust-base -p qb64rust-sema`.
- [x] 2.4 Widen `inputs::extension_programs_are_judged_by_their_diverged_output` to a program with a
  `$STRINGS` line, add the `DIVERGENCES-QB64PE.md` row for `$STRINGS` with what task 1.2 measured, and add
  the words to the rule in `docs\rules\testing.md`. Verify: the test fails for a family program whose
  `diverged\` output is removed, and passes with it.

## 3. `FOR EACH` over a string

- [x] 3.1 Write `crates\codegen-cpp\src\text_rt.h` with `qbr_text_next`, `qbr_text_encode` and the code
  page 437 table (design D4, D5), and paste it into the C++ only when a program needs it. Add the row of
  `docs\LAYOUT.md`. Verify: a unit test in `crates\codegen-cpp` compares the header's table with
  `cp437.rs` for the bytes 0 to 255; a program with no loop over a string and no `IMPORT Text` has the same
  C++ as before.
- [x] 3.2 Add `EachOver::Chars` with its checks, the hidden copy and position, and the one new operation
  of `crates\ir` (design D4), and name the loop in the line of `COLLECTIONS` that `--list-extensions`
  prints (design D1). Edit the page of `FOR EACH`, the row of `COLLECTIONS` in the chapter `extensions.md`
  and the chapter `unicode-strings.md`. Verify: verification programs with reviewed outputs for every
  scenario of "FOR EACH over a string's characters", "The variable of a loop over a string", "A character
  is a code point" and "Bytes that are no character", and for "The group turns the loop on" and "The
  feature does not choose the program's strings"; frontend snapshots for "A variable too small", "A string
  variable" and "Only ENUM on"; a table program of invalid sequences (design D9); the twin
  of "The same text in both programs" built both ways; `cargo test -p qb64rust-syntax -p qb64rust-sema
  -p qb64rust-ir -p qb64rust-codegen-cpp`.

## 4. Standard modules and `Text`

- [x] 4.1 Add the table of standard modules and `standard_module`, and call it from the three loaders
  (design D6). First check, with a two-line module, how a string that holds a zero byte reaches a
  `DECLARE LIBRARY` parameter, and write the result into design D5. Edit the chapter `modules.md`. Verify:
  CLI tests for every scenario of "A standard module" and for "A standard module", "The project's own file
  wins" and "Not found" of "Finding the module's file", with a one-function `text.bas` as the standard
  module; a language-server test that a document with `IMPORT Text` has no diagnostic; a unit-test-runner
  test that imports it; `cargo test -p qb64rust-syntax -p qb64rust-driver -p qb64rust-lsp`.
- [x] 4.2 Write `crates\builtins\src\text.bas`: the eleven functions of spec `library/text` over the
  helpers (design D5). Write the reference chapter `text-module.md`, with an example program for each
  function under `tests\reference\examples\`, written for the `next` edition. Add the rows of
  `docs\LAYOUT.md`. Verify: verification programs with reviewed outputs for every scenario of spec
  `library/text`, each run as a UTF-8 program, and each scenario that names no encoding also as a code
  page 437 program; `qb64rust test` over a `text_test.bas` of the module's own; the examples pass the
  step `reference-examples`.
- [x] 4.3 Add the lint `hides-standard-module` (design D6). Edit the chapter `lints.md`. Verify: CLI tests
  for both scenarios of "A file that hides a standard module" and for the changed "Codes" and "Only the
  file being compiled"; `cargo test -p qb64rust-sema -p qb64rust-driver`.

## 5. The `CHR$` lint, the formatter, the editor and the other builds

- [x] 5.1 Add the lint `chr-above-127` (design D7), and lay out `$STRINGS` in the formatter and color it in
  the grammar if either lists metacommands by name (design D8). Edit the chapter `lints.md` and the page
  of `CHR$`. Verify: CLI tests for the four scenarios of "CHR$ of a byte above 127 in a UTF-8 program"; the
  format oracle passes on the family's programs; a grammar test for the `$STRINGS` line.
- [x] 5.2 The editor: check that completion after `Text.`, hover on `Text.Count` and signature help work
  for the standard module, and that the document of "A character outside code page 437 in the editor" has
  no diagnostic. Add the `SOMEDAY.md` row for go to definition into a standard module. Verify:
  language-server tests for the three features and the scenario; `cargo test -p qb64rust-lsp`.
- [x] 5.3 The other builds (design D8, D9): one family program built with `--coverage`, with the value
  trace and with the call trace, stepped in a debugger test, and built for the wasm target and run under
  Node. Verify: each run's output is the program's reviewed output; the wasm run is added to the wasm
  slice or to `known.wasm.list` with its reason.

## 6. Close

- [x] 6.1 Write the section on Unicode strings in `docs\MANUAL.md`, finish the chapter `unicode-strings.md`
  (its first lines: `LEN` counts bytes, and a screen draws bytes), and add the `CHANGELOG.md` lines. Verify:
  `reference.py render` and `--check`; each command and program in the new text runs as written.
- [x] 6.2 Records: `SOMEDAY.md` rows for each item of the proposal's "Not in this change" that has none;
  `studies\62` brought up to date in place, with what stage 1 decided written into §5.2 and §7 and its
  finished parts moved to the archive file; `STATUS.md`, "Next": stage 2 follows. Verify: `check_repo.py`
  passes; `studies\62` names stage 2 as the next change.
- [x] 6.3 Run `just quick` on the host, and the new verification family and the step `reference-examples`
  in the suites VM (say first how long: the family is some dozens of programs, a few minutes). Verify:
  both logs show no failure that also fails alone; say what ran and what stood.

## Workflow follow-up

- Sync the delta specs and archive the change when the user has reviewed it.
