# Tasks

Standing rules: AGENTS.md. Each group is a commit of its own, handed over with its own `just quick`. Each
file's check is the one of design D5: `tools\libqb\uninitialized.py` passes, and the file's unit tests in
`tests\libqb\whole\` pass, built alone with the compiler. Each group ends with
`tools\reference\shift_citations.py`, since reference pages cite lines of these files. The whole suites run at
the next merge into `main`.

## 1. The trial, the check and the five existing warnings

- [x] 1.1 `draw.cpp`: the working variables of `draw_num` and `sub_draw` become plain locals; the three stacks
  of `sub_draw` stay `static` (design D3). Remove `x`, `d2` and `c64b`, never used. Give `dp_mult` (a false
  alarm) and `r` (unset only for screen modes 3 to 6) starting values with comments (D2). Verify:
  `tests\libqb\whole\draw` passes, 679 checks (2026-12-17).
- [x] 1.2 Settle the five warnings libqb has today (design "Context"): `new_mode` in `graphics.cpp`, `w` and
  `tempDest` in `text-output.cpp`, `x` and `cp` in `libqb.cpp`, each a starting value with a comment (D2).
  Verify: `tests\libqb\whole\text_output` and `screen` pass.
- [x] 1.3 Write `tools\libqb\uninitialized.py` (design D4), taking each unit's flags from `make -n -B` as
  `same.py` does, and `tools\libqb\test_uninitialized.py`: a file with a local read before it is set fails,
  with its file and line, despite the build's `-w`; a clean file passes; a file built only with a feature is
  read; a source outside libqb's own is not; a unit that does not compile is an error. Add the step
  `libqb-uninitialized` to `tools\check\steps.py` in the quick layer, with its case in
  `tools\check\test_check.py`, and its lines in `tools\check\README.md` and `docs\LAYOUT.md`. Verify: the unit
  tests pass; `uninitialized.py` prints "clean" on the tree (12 s, 2026-12-17).
- [x] 1.4 A `DECISIONS.md` row for group 1: the check, its step, and the five starting values. Verify:
  `openspec validate libqb-static-locals`. (The delta spec is merged into `openspec\specs\` at the archive.)

## 2. The files the unit tests run all or nearly all of

Each by design D1, in the functions `target\coverage\libqb-unit\report.txt` shows run (D5).

- [x] 2.1 `colors.cpp` (`tests\libqb\whole\colors`), `graphics-get-put.cpp` (`graphics_get_put`),
  `screenimage.cpp` (`screenimage`). Kept `static` by D2's third case: `col2` of `sub_graphics_get`, which the
  2-bit `GET` writes without setting (a QB64pe bug, `DECISIONS.md`); `x`, `y`, `bx` and `by` of
  `func__screenimage`, kept between calls. `bmfHeader` was never used. 4,916, 1,089 and 16 checks pass.
- [x] 2.2 `putimage.cpp` (`putimage`), `images.cpp` (`images`), `image-api.cpp` (`image_api`). No warning;
  `s_emu` and `d_emu`, image records, stay `static`. 16 unused variables removed. 1,086, 939 and 842 checks
  pass.
- [x] 2.3 Run `check libqb-unit-coverage` and compare `tests\libqb\unit-coverage.md` with the last one: the
  share of lines run may move by the lines removed, but no function may stop being run. (2026-12-17: only the
  removed lines changed; `display.cpp`, untouched, ran one line more, as its test depends on the blink.)

## 3. The files the unit tests run about nine tenths of

- [x] 3.1 `fonts.cpp` (`fonts`), `display.cpp` (`display`), `input.cpp` (`input`). Starting values: `cp` in
  `sub__printstring`, `cp2` and `c3` in `display`. Kept `static`: `sscanf_fix` of `qbs_input`, whose address
  goes to `sscanf` (D1 point 4); `display`'s last-frame state; `sub_randomize_prompt`, not run by the tests.
  19 unused variables removed. 451, 176 and 775 checks pass.
- [x] 3.2 `drawing.cpp` (`drawing`): the scalars only. `PAINT`'s queues and buffers keep their starting
  values and stay `static` (D3). Starting values: `m` and `mi` in `fast_line` and `qb32_line` (a one-pixel
  line adds them once, unused), `lastplotted_y2` and `lastchecked_y2` in `sub_circle` (its first point sets
  them). 9 unused variables removed. 9,240 checks pass, and `draw`'s 679.
- [x] 3.3 `print-using.cpp` (`print_using`), `text-output.cpp` (`text_output`), `x86-emulator.cpp`
  (`x86_emulator`). Starting values: `cp` in `printchr`, `clearvalue` in `sub_cls`. Kept `static`:
  `print_using`'s `qbs1` and `buf`, kept between calls; `qbs_lprint`'s `old_dest`, not run by the tests. 15
  unused variables removed. 169, 731 and 416 checks pass, and `x86_emulator_exit` ends with 37.

## 4. The files whose unit tests leave whole functions out

- [x] 4.1 `screen.cpp` (`screen`), `files.cpp` (`files`), `file-get-put.cpp` (`file_get_put`): only the
  functions the tests run. Left `static`: `generic_put`, `generic_get` and `revert_input_check`, not run by the
  tests; `sscanf_fix` of `n_float` (D1 point 4); `qbg_screen`'s `last_active_page`, `sub_file_print`'s
  `cr_lf`, `n_float`'s `built`, the `n_int64` and `n_uint64` limits and `sub_get2`'s
  `tbyte_element_struct` (D3). Starting values: `g_access`, `g_restrictions` and `g_how` in `sub_open` (set
  for each type the compiler passes). 36 unused variables removed. 655, 939 and 118 checks pass.

## 5. Close

- [x] 5.1 Update `studies\03` §9.2 item 2 with what this repo's copy has left, by file; update the libqb
  cleanup row of `TODO.md` (its "Next"): the statics of the files without unit tests, then the `goto`s and the
  globals; and `STATUS.md`'s "Next". Verify: `just quick` passes.

## Left for a later change

These files have no unit tests, or tests that run less than half of them, so they keep their statics here:
`libqb.cpp`, `libqb-cpp\screen-capture.cpp`, `shell.cpp`, `gfs.cpp`, `file-fields.cpp`, `keyboard.cpp`,
`hexoctbin.cpp`, `datetime.cpp`, `qbs_str.cpp`, `string_functions.cpp`, `memblock.cpp`, `error_handle.cpp`,
`hardware-rendering.cpp`, `network.cpp`, `printimage.cpp`.
