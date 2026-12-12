# Tasks

Standing rules: AGENTS.md. A UTF-8 program has no `qb64pe.exe` output: it is judged by a reviewed output of
our own. libqb's files are changed in place, and `DIVERGENCES-QB64PE.md` D-094 names each function changed
(design D7). Typed text is measured only in the sandbox family, in the test VM (design D8).

## 1. Helpers

- [x] 1.1 `qb64rust_utf8_put`, `qb64rust_utf16_to_utf8` and `qb64rust_stdin_getc` in
  `libqb\internal\c\libqb\src\qb64rust-utf8.cpp` and its header (design D1, D4). Verify: a libqb unit test in
  `tests\libqb\` of the two converters (ASCII, `é`, `東`, a surrogate pair, a surrogate alone, `\r\n`);
  `check libqb-unit`.
  Built: `tests\libqb\utf8.cpp`, in `tools\libqb\unit_tests.py`'s `PROGRAMS`; `check libqb-unit` passed 7 of 7
  on 2026-12-11.

## 2. The keyboard

- [x] 2.1 The code point slots, `keydown_unicode`, the push, `qbs_inkey` and `willGoToInkey` (design D1).
  Edit the page of `INKEY$` (a typed character's bytes; test `ASC(k$) = 0` for an extended key). Verify:
  a code page 437 program builds and links; the sandbox's `screenprint_inkey` keeps its recording (task 4.1).
- [x] 2.2 `qbs_input` (design D2) and `func_input` (design D3). Edit the pages of `INPUT`, `LINE INPUT` and
  `INPUT$`.
- [x] 2.3 `_SCREENPRINT` with Unicode key events (design D5). Edit its page.

## 3. The console and the edition

- [x] 3.1 The console's output code page in `main`, put back at exit, and `qbs_input`'s console branch
  through `qb64rust_stdin_getc` (design D4). Edit the page of `$CONSOLE`.
- [x] 3.2 `EditionDefaults.strings`, `settings.rs`, the edition's description (design D6). Edit the chapter
  on editions and the page of `$STRINGS`. Verify: driver tests for the edition's default, the key over it,
  and `--edition next` with no settings file; `cargo test -p qb64rust-base -p qb64rust-driver`.
  Built: `settings.rs`'s `project_strings` and `edition_without_a_file`, and `editions.rs`'s
  `the_next_edition_has_utf8_strings`, which tells a UTF-8 program by the lint `chr-above-127` with no C++ build.
  That test stands in for the verification program first planned: the verification suite builds with
  `--no-settings`, and the `v88` programs already run UTF-8 strings.

## 4. Tests and records

- [x] 4.1 The sandbox programs of design D8, with reviewed outputs, and the runner's record mode skipping
  them (`qb64pe_rejects` in `tools\sandbox\run.py`, with its test). Run the sandbox family in the test VM.
  Verify: every scenario of the requirements "INKEY$ gives a typed character's bytes", "INPUT and LINE INPUT
  take typed characters", "INPUT$ from the keyboard counts keys", "A Windows console shows and reads UTF-8"
  and "_SCREENPRINT types any character" has a program; the family's existing programs pass with their
  recordings.
  Run 2026-12-11 in the test VM: the whole family, 24 programs passed with their recordings and the coverage
  check passed; `console_cp` recorded by `qb64pe.exe` (437). The first run found `INPUT$(2)` giving 97 30 97:
  `qbs_add` hands back its second string when the first is empty, which `qbs_free` then released, so
  `func_input` now gathers the bytes in a `std::string`. After that fix the three `utf8_*` programs passed
  against their reviewed outputs. The console's input through `ReadConsoleW` is covered by the converter's unit
  test only: no test types into a real console.
- [x] 4.2 Records: `DIVERGENCES-QB64PE.md` D-094; `DECISIONS.md` (the two answers of 2026-12-11, and `next`
  choosing UTF-8 strings); `CHANGELOG.md` (breaking for `next`); `docs\MANUAL.md`; `studies\62` §5.2, §7 and
  §9 in place; `SOMEDAY.md` (the keyboard and console rows moved to `archived\SOMEDAY-completed.md`);
  `STATUS.md`. Run `reference.py render` and `--check`.

## 5. Close

- [x] 5.1 Run `just quick` on the host. Verify: no failure that also fails alone; say what ran and what
  stood.
  Run 2026-12-11: `slice` 500 of 500, `libqb-unit`, `reference`, `build`, `lists`, `clippy`, `doc` passed. Four
  steps failed on this change and were fixed and passed when run again: `strings::the_key_the_line_and_the_edition`
  (it asserted the old `next`), `fmt`, `ruff` and `citations` (line numbers shifted by the libqb edits). Three
  other failures were another change's work in the same tree (the `PRINT USING` linking and `guide-topics`).
