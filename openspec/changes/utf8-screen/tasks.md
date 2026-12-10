# Tasks

Standing rules: AGENTS.md. As in `utf8-strings`, a UTF-8 program has no `qb64pe.exe` output: it is judged
by a reviewed output of our own, printed as numbers, and where one can be written by a twin (design D9).
libqb's files are changed in place, as this project's own code (OpenSpec change `own-libqb`), and
`DIVERGENCES-QB64PE.md` D-094 names each function changed (design D8).

## 1. Before the code

- [x] 1.1 Start a verification family with the next free number (check that it is free) and add its line
  to `verification\README.md`. Write the code page 437 twins first and record them with `qb64pe.exe`: an
  accent, a box line and `ñ` printed with `CHR$` in `SCREEN 0` and in `SCREEN 12`, each followed by the
  numbers of design D9 (`SCREEN()`, `POS(0)`, a sum over `POINT` of the cell). Verify: the recordings exist
  and QB64Rust's builds print the same.

## 2. The flag, the decoder and the lookup

- [x] 2.1 Write `qb64rust_strings_utf8`, `qb64rust_utf8_next`, the code page 437 lookups and
  `qb64rust_utf8_to_utf32` in the own files `tools\libqb\own\internal\c\libqb\src\qb64rust-utf8.cpp` and
  `include\qb64rust-utf8.h`, teach `copy_libqb.py` to copy own files, and add the edit files for
  `build.mk` and the include in `libqb-common.h` (design D1, D2, D5). Point `text_rt.h` at the same
  functions and drop its table. Run `copy_libqb.py`, and make a UTF-8 program's `global.txt` set the flag
  (`crates\codegen-cpp\src\text.rs`, `lib.rs`). Read how `vscode\bundle\libqb` is made and write it into
  design D8. Verify: `copy_libqb.py --check` passes and its tests cover own files; a unit test in
  `crates\codegen-cpp` compares the own file's table with `cp437.rs` for the bytes 128 to 255; the
  programs of `utf8-strings` that read characters (`v88_c*`, `v88_d*`) pass; a code page 437 program's C++ is the same as before (the existing
  snapshots); a UTF-8 program built on Windows and for the wasm target starts and prints; `cargo test
  -p qb64rust-codegen-cpp`.

## 3. Drawing

- [ ] 3.1 `qbs_print`, and `printchr` for a text page and a built-in font, and `makefit` on a text page
  (design D3, D4, D5). Edit the pages `print.md`, `screen.md` (the function) and `meta-strings.md`, and the
  chapter `unicode-strings.md`, whose first lines now say what a screen draws. Verify: family programs with
  reviewed outputs for every scenario of "Text on a screen is read as characters", "The text screen stores
  code page 437 bytes" and "A built-in font draws code page 437's glyphs", and for "A text screen", "A
  fixed-width font" and "A full row" of "Widths count characters"; each UTF-8 program whose text is in code
  page 437 prints what its twin of task 1.1 prints; "A full row" also gets a code page 437 twin recorded
  with `qb64pe.exe` (`PRINT STRING$(79, "a"); CHR$(130);` then `PRINT CSRLIN`), so that QB64pe says
  whether a full row wraps; the program of design D9 over the invalid
  sequences of `v88_c4_invalid_bytes`; the reviewed output of `v88_b5_screen_bytes` changed to the new
  cells; `tests\corpus\screen` and `tests\corpus\slice` screen programs named one by one on the host (a
  few), the whole screen corpus in task 5.2.
- [ ] 3.2 A loaded font: `printchr`'s two calls and `chrwidth`, then `sub__printstring` and
  `func__printwidth` (design D4, D5). Edit the pages `_printstring.md` and `_fontwidth.md`
  (both describe `_PRINTWIDTH`, which has no page of its own) and `_mapunicode.md` (it does not apply to a
  UTF-8 program's `PRINT`), and the chapter `fonts.md`. Verify:
  family programs with the `.external` sidecar of `f02_loaded_fonts` and reviewed outputs for every
  scenario of "A loaded font draws the character's own glyph"; the twin with `cour.ttf` prints the same
  pixel sum built both ways; what Arial draws for the code point 65533 is in the family's output and its
  README line; `f02_loaded_fonts` passes with its recording unchanged.
- [ ] 3.3 `_UPRINTSTRING`, `_UPRINTWIDTH` and `_UCHARPOS` (design D6). Edit the pages
  `_uprintstring.md` and `_ucharpos.md`, which cover the three. Verify:
  family programs with reviewed outputs for every scenario of "_UPRINTSTRING reads UTF-8 when no encoding
  is given", and one that records what `_UPRINTSTRING` of `日` draws with a built-in font; a code page 437
  program with encoding 8 and an invalid byte still draws nothing, as QB64pe's recording of it says.

## 4. The other builds and the records

- [ ] 4.1 One family program built with `--coverage`, and one built for the wasm target and run under
  Node (design D9). Verify: each prints the program's reviewed output; the wasm run joins the wasm slice
  or `known.wasm.list` with its reason. The font programs join `known.linux.list` and `known.macos.list`
  only if the sidecar does not already skip them there.
- [ ] 4.2 Records. `DIVERGENCES-QB64PE.md`: the row D-094 says what a UTF-8 program's screen draws.
  `SOMEDAY.md`: the row "Unicode strings on the screen" is removed; new rows for a Unicode bitmap font, characters two cells wide and combining marks, and
  `PRINT USING` fields that count characters; the keyboard row gains that `INPUT` echoes `?`.
  `studies\62` §5.2, §7 and §9 brought up to date in place (the text screen's cells are read; stages 2 and
  3 built), with what is finished moved to its archive file. `docs\MANUAL.md`, the section on Unicode
  strings. `CHANGELOG.md`. `STATUS.md`, "Next": the keyboard, the console and the edition follow as one
  change. Verify: `reference.py render` and `--check`; `check_repo.py` passes; each program in the new
  text runs as written.

## 5. Close

- [ ] 5.1 Run `just quick` on the host. Verify: its log shows no failure that also fails alone; say what
  ran and what stood.
- [ ] 5.2 In the suites VM, run the new family, the screen corpus and the step `reference-examples`. Say
  first how long: libqb's objects are rebuilt once there, then the screen corpus is the long part. This
  size because every screen program runs the edited `qbs_print` and `printchr`. Verify: no failure that
  also fails alone.

## Workflow follow-up

- Sync the delta spec and archive the change when the user has reviewed it.
- Then propose the second change: the keyboard, a Windows console's code page, and UTF-8 strings in the
  `next` edition, in that order (`DECISIONS.md` 2026-12-09).
