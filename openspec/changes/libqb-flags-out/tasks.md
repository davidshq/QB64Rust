# Tasks

Standing rules: AGENTS.md. This change differs in one way: each group is a commit of its own, handed over with
its own `just quick`, in the order below (design, "Migration Plan"). Each group that moves code writes its
tests first, with values recorded from `qb64pe.exe`, and they pass before the move and again after it.

## 1. No move: the game controller stub and the end of a console program

- [x] 1.1 Add `parts\input\game_controller\game_controller-stub.cpp` with `QB64_GAMEPAD_INIT`,
  `QB64_GAMEPAD_POLL` and `QB64_GAMEPAD_SHUTDOWN` doing nothing, and link it from `libqb\Makefile` when
  `DEP_DEVICEINPUT` is off (design D5). Remove the three `#ifdef DEPENDENCY_DEVICEINPUT` blocks of `libqb.cpp`
  and the one in `hardware-rendering.cpp`, keeping the `QB64_MACOSX` tests. Verify: a program with `_DEVICES`
  and one without both build; `llvm-nm` shows the stub only in the second; the device programs `v47_b_devices`,
  `v61_m_stick`, `v61_m_strig`, `v42_x11_strig`, `v77_a1_device_names` and `v28_x89_on_strig_gosub_sub_name`
  pass. `check` runs no subset of a suite, so the programs of a group run from a list file with
  `tools\legacy_tests\run_legacy_tests.py --suite verification --list <file>`.
- [x] 1.2 Add `window_end_program_screen` to `window.h`, `window-gui.cpp` (does nothing) and
  `window-console.cpp` (sets `screen_hide = 1`), and call it from `sub_end` in place of the
  `#ifdef DEPENDENCY_CONSOLE_ONLY` (design D6). Verify: the console-only and `END` programs
  `v26_x60_console_onlyx`, `v26_x72_echo_console_only`, `v53_x78_meta_resize_console_only`,
  `v57_h04_screenhide_console_only`, `v59_a5_console_only`, `v59_f5_end_handled`, `v61_m_end`, `v26_e_end` and
  `v33_x41_end_in_function` pass, and so does the corpus (`check slice`); `tests\libqb\whole\glut_console` passes.
- [x] 1.3 Run `tools\reference\shift_citations.py` for the lines `libqb.cpp` lost, and record the step in
  `DECISIONS.md`. Verify: `check citations` passes.

## 2. SUB _GL from qbx.cpp

- [x] 2.1 Write the header `libqb\include\qb64rust-sub-gl.h` declaring `qb64rust_has_sub_gl` and
  `qb64rust_call_sub_gl`, define both in `qbx.cpp` under `#ifdef DEPENDENCY_GL` and its `#else` (design D3), and
  replace the three `DEPENDENCY_GL` tests of `hardware-rendering.cpp` with tests of the value. Remove the
  `#ifdef DEPENDENCY_GL` around `display_lock_modal_count` and the modal-lock functions in `libqb.cpp`. Verify:
  the 20 verification programs whose `SUB _GL` runs, `v59_a1_plain` to `v59_h3_ontop`, pass in the suites VM
  (the corpus has no `SUB _GL`; the `v59_x` programs test the name `_GL` at compile time); a window program
  without `SUB _GL` renders as before (`check slice`, the screen programs).
- [x] 2.2 Edit `docs\reference\entries\_glrender.md` and `_displayorder.md` where they cite the moved tests,
  run `reference.py render` and `--check`, and record the step in `DECISIONS.md`. Verify: `check reference`
  and `check citations` pass.

## 3. The printer, the screen image and the icon

- [x] 3.1 Write `tests\libqb\whole\printimage` (the stub, and error 258 for a freed or unknown image with the
  printer code), `screenimage` (the size of the image with and without coordinates, clipping outside the
  desktop, freeing the handle) and `icon` (the error for a bad handle, in a console and a window program), each
  value recorded from `qb64pe.exe` (design D8). Add them to `tools\libqb\unit_tests.py`. Verify: `check
  libqb-unit` passes before any move; `check libqb-unit-coverage` reports what they run.
- [ ] 3.2 Move `sub__printimage` into `libqb\src\printimage.cpp` and its stub into `printimage-stub.cpp`,
  `func__screenimage` into `libqb\src\screenimage.cpp`, and `sub__icon` into `libqb\src\icon.cpp`, their code
  unchanged with includes in front (design D4). Link them in `build.mk` by `DEP_PRINTER`, `DEP_SCREENIMAGE` and
  `DEP_ICON`. Add `GLUTEmu_WindowSetIcon`, doing nothing, to `qb64rust-glut-console.cpp`, and drop
  `sub__icon`'s `#ifndef DEPENDENCY_CONSOLE_ONLY`. Verify: the tests of 3.1 pass and run the same lines
  (`check libqb-unit-coverage`); a `PRINT "hi"` program links none of the three objects and the printer stub
  (`llvm-nm`); the icon programs `v26_x78_icon_three`, `v26_x79_icon_string`, `v26_x97_screenicon_arg`,
  `v29_e16_not_an_icon`, `v29_e26_with_icon_statement`, `v40_f_with_icon`, `v47_e01_icon_root`,
  `v76_b1_icon_freed` and `v76_b2_icon_screenhide`, and the printer and screen image programs
  `v30_x13_lprint_forms`, `v31_x01_accepted`, `v31_x81` to `v31_x84`, `v61_m_lprint`, `v61_m_lpos`,
  `v82_a1_windows_words_console` and `v82_a2_windows_words_window`, pass in the suites VM.
- [ ] 3.3 Run `shift_citations.py`, and edit `docs\reference\entries\_printimage.md`, `_screenimage.md` and
  `lprint.md` to cite the new files. Write the spec scenarios "LPRINT without a printer part" and "Parts
  reached only from a program's own words" into tests: a CLI test in `crates\driver\tests\it\cli.rs` that builds
  the two programs and reads their links. Record the step in `DECISIONS.md` and update `TODO.md`. Verify: the
  CLI test passes; `check reference` and `check citations` pass.

## 4. The hardware renderer

- [ ] 4.1 Extend `tests\libqb\whole\hardware_rendering` to the window half's functions that need no window:
  `new_hardware_img` and its family and `sub__displayorder` with the display-order variables (design D8), values
  recorded from `qb64pe.exe`. Verify: `check libqb-unit` passes before the move.
- [ ] 4.2 Move `libqb-cpp\hardware-rendering.cpp` and `libqb.cpp`'s lines 141 to 371 into
  `libqb\src\hardware-rendering.cpp`, code unchanged, with what they share with `libqb.cpp` in a header of
  `libqb\include\` (design D2). Build it twice in `build.mk`, as `network.cpp` is, chosen by
  `DEP_CONSOLE_ONLY`. Add both objects to `tools\libqb\unit_tests.py`'s list of files. Verify: the tests of 4.1
  and `glut_console` pass and run the same lines; `libqb.cpp` no longer includes `libqb-cpp\hardware-rendering.cpp`;
  the corpus's screen programs pass (`check slice`).
- [ ] 4.3 Run `shift_citations.py`, edit `_displayorder.md` and `_glrender.md` to cite the new file, and
  record the step in `DECISIONS.md`. Verify: `check reference` and `check citations` pass.

## 5. One object of libqb.cpp

- [ ] 5.1 Add `--flags-out` to `tools\libqb\same.py` (design D1): preprocess `libqb.cpp` with every flag of
  `FEATURES` and with none, and on a difference print the first differing line with its `#line` marker. Add a
  test of it to `tools\libqb\test_same.py` on a fixture with one `DEPENDENCY_` test, and a `check` step that
  runs the mode when `libqb.cpp` or a header it includes changes. Verify: the mode passes on the tree after
  group 4; with a test of `DEPENDENCY_GL` added to `libqb.cpp` it fails and names the line (the spec scenario
  "A flag tested again").
- [ ] 5.2 Make the `Makefile`'s rule for `libqb.cpp` drop `-DDEPENDENCY_%` from its flags, and remove the six
  digits from `QBLIB_NAME`. Keep the `LICENSE_IN_USE` lines the flags feed. Verify: building a `$CONSOLE:ONLY`
  `PRINT "hi"` program and then a window program with `SUB _GL`, `LPRINT`, `_ICON`, `_SCREENIMAGE` and
  `_DEVICES` compiles `libqb.cpp` once (the spec scenario "Two programs with different features", as a CLI test).
- [ ] 5.3 Run the verification families, the corpus and the upstream suite in the suites VM (`check full`
  in a worktree of the commit). Say how long it will take before starting it. Verify: no program fails that
  passed before.
- [ ] 5.4 Merge the delta spec into `openspec\specs\compiler\pipeline\spec.md`, record the change in
  `DECISIONS.md`, update the libqb item of `TODO.md` (item 5 done; `libqb-cpp\` keeps `screen-capture.cpp` with
  `_SCREENCLICK` and `_SCREENPRINT`, design D7) and `STATUS.md`'s "Next". Verify: `openspec validate
  libqb-flags-out` passes; `just quick` passes.

## Workflow follow-up

- Archive the change with `openspec-archive-change` once 5.4 is done and the user has reviewed it.
- A later change may make `_SCREENCLICK` and `_SCREENPRINT` a part of their own, with tests run in the suites
  VM (design D7).
