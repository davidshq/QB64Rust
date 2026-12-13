# Proposal

## Why

`libqb.cpp` is compiled once for each set of six program flags: `DEP_GL`, `DEP_CONSOLE_ONLY`, `DEP_PRINTER`,
`DEP_ICON`, `DEP_SCREENIMAGE` and `DEP_DEVICEINPUT`. The `Makefile` names its object `libqb_make_<6 digits>.o`,
so there can be up to 64 objects of the same 4,700-line file. Each change to `libqb.cpp` rebuilds every variant
the suites use, and each variant is one more thing a test run's result depends on. The flags are tested in only
a few places now:

- `libqb.cpp` has 11 lines that test a `DEPENDENCY_*` flag: `DEPENDENCY_GL` in `gui_modal_lock_begin` and
  `gui_modal_lock_end`, `DEPENDENCY_CONSOLE_ONLY` in `sub_end`, `DEPENDENCY_ICON` around `sub__icon`, and
  `DEPENDENCY_DEVICEINPUT` around the three game-controller calls.
- `libqb.cpp` has one `QB64_GUI` test, which `common.h` derives from `DEPENDENCY_CONSOLE_ONLY`. It chooses between
  stubs and the real hardware images (lines 141 to 371).
- The two files left in `libqb-cpp\`, which `libqb.cpp` includes, test the rest. `hardware-rendering.cpp` tests
  `QB64_GUI` and `DEPENDENCY_GL`, and `DEPENDENCY_DEVICEINPUT` on macOS. `screen-capture.cpp` tests
  `DEPENDENCY_SCREENIMAGE` around `_SCREENIMAGE` and `DEPENDENCY_PRINTER` around `_PRINTIMAGE`.

This is item 5 of the libqb cleanup in `TODO.md` (option C, user, 2026-12-09). Once it is done, the two files can
leave `libqb-cpp\`, and the next steps of the cleanup work on one object instead of many.

## What Changes

- `libqb.cpp` is compiled once, as one object, for every program. Its `Makefile` rule removes the
  `-DDEPENDENCY_*` flags from its command, so a test of a flag left behind cannot pass unnoticed.
- `hardware-rendering.cpp` and the `QB64_GUI` part of `libqb.cpp` become `libqb\src\hardware-rendering.cpp`. It is
  one source built two ways, as `network.cpp` is: one object for window programs and one for console-only
  programs. `build.mk` links one or the other by `DEP_CONSOLE_ONLY`.
- Whether the program has a `SUB _GL` becomes a value that `qbx.cpp` defines, since `qbx.cpp` is compiled for
  each program. `qbx.cpp` also gets the call of `SUB__GL`. The two `DEPENDENCY_GL` tests in the modal lock go:
  they only count, and the count is read only when there is a `SUB _GL`.
- `screen-capture.cpp` becomes `libqb\src\screen-capture.cpp`, without the printer part. `_SCREENIMAGE` moves
  into an object of its own that links only with `DEP_SCREENIMAGE`, since only generated code calls it.
  `_PRINTIMAGE` becomes a pair of objects, the printer and a stub, chosen by `DEP_PRINTER`. `text-output.o` and
  `libqb.cpp` call it in every program.
- `sub__icon` moves into an object of its own that links only with `DEP_ICON`. The console stand-in object
  (`qb64rust-glut-console.cpp`) gets `GLUTEmu_WindowSetIcon`, which does nothing, so `sub__icon` no longer
  tests `DEPENDENCY_CONSOLE_ONLY`.
- The game-controller calls `QB64_GAMEPAD_INIT`, `QB64_GAMEPAD_POLL` and `QB64_GAMEPAD_SHUTDOWN` get a stub
  object, linked when `DEP_DEVICEINPUT` is off, so `libqb.cpp` calls them without a test.
- `sub_end`'s `screen_hide = 1` for a console-only program comes from a function that both `window-gui.cpp`
  and `window-console.cpp` define, since those two are already chosen by `DEP_CONSOLE_ONLY`.
- Before any code moves, unit tests in `tests\libqb\whole\` for the parts that can be tested safely. The rule
  that moves wait on unit tests is the user's (2026-12-10).
- Every program's pass key changes once.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `compiler/pipeline`: a new requirement that `libqb.cpp` is one object for every program, and that each part
  that depended on a flag is linked by that flag (the object pairs and the parts above).

## Impact

- `libqb\internal\c\libqb.cpp`, `libqb\internal\c\qbx.cpp`, `libqb\internal\c\libqb-cpp\` (emptied and removed),
  new files in `libqb\internal\c\libqb\src\`, `libqb\internal\c\libqb\build.mk`, `libqb\Makefile`,
  `libqb\internal\c\libqb\src\qb64rust-glut-console.cpp`, `window-gui.cpp`, `window-console.cpp`.
- `parts\input\game_controller\`: a stub source beside `game_controller.cpp`.
- `tools\libqb\same.py` and `tools\libqb\unit_tests.py` (the files the tests cover), `tests\libqb\whole\`.
- The driver needs no new flag: every flag used here exists already.
- No program's behavior changes, and no `DIVERGENCES-QB64PE.md` row is expected.
