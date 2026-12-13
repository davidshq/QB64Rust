# Tasks

Standing rules: AGENTS.md. This change differs in one way: the programs of group 1 are recorded from
`qb64pe.exe` and pass with today's compiler before any libqb file changes.

## 1. The console tests, first

- [x] 1.1 Write the console-only family `verification\v92_*` of design D6: `a1` the lock keys and
  `_CAPSLOCK _TOGGLE`; `a2` `PEEK(&H417)` and `PEEK(&H497)` after `DEF SEG = 0`; `a3` the mouse pointer words, each
  followed by `_MOUSEHIDDEN`, `_MOUSEDISABLED` and `ERR`, plus `_MOUSEINPUT`; `a4` `_UPTIME` by ranges; `a5` 100
  waits of `_DELAY 0.001` under 0.6 seconds; `a6` the DPI awareness by `DECLARE LIBRARY`. Record each from
  `qb64pe.exe` as the other families are. Verify: each recording exists, `a4` and `a5` print only `-1`, and no
  recording holds a path or a machine name.
- [x] 1.2 Put the six programs on `tests\verification\pass.list`, and `a5` and `a6` on `known.linux.list`
  (Windows only). Add the family's line to `verification\README.md`, saying what each program shows. Verify:
  `run_legacy_tests.py --suite verification` with `qb64rust` on the six programs passes them all with today's
  libqb, and `inputs` of `just quick` passes.
- [x] 1.3 Add the CLI test of design D6 to `crates\driver\tests\it\cli.rs`, Windows only: the symbol file of a
  `$CONSOLE:ONLY` program's build holds no `glfw` symbol, and a window program's holds one. Mark the console half
  as expected to fail until group 3 lands (`#[ignore]` with a reason naming this change). Verify: the window half
  passes under `cargo test -p qb64rust-driver --test it`.

## 2. The stand-ins

- [x] 2.1 Write `libqb\internal\c\libqb\src\qb64rust-glut-console.cpp` with the 11 functions of design D2's
  table, declared through `glut-emu.h` so that the signatures cannot drift, and the static object of design D3.
  Move the three `QB64_EMSCRIPTEN` stubs out of `window-console.cpp`. Verify: it compiles for Windows, for Linux
  in WSL, and for wasm (`check wasm` builds a console program).
- [x] 2.2 Edit `docs\reference\chapters\wasm-target.md`, which names the stubs in `window-console.cpp`, then run
  `reference.py render` and `reference.py --check`. Verify: `--check` reports 0 problems.

## 3. The links

- [x] 3.1 In `libqb\internal\c\libqb\build.mk`, link `glut-emu.o` with `libqb-objs-y$(DEP_CONSOLE_ONLY)` and
  `qb64rust-glut-console.o` with `libqb-objs-$(DEP_CONSOLE_ONLY)`. In `libqb\Makefile`, add `$(QB_CORE_LIB)` only
  when `DEP_CONSOLE_ONLY` is not `y`, and leave the wasm filter only `clipboard.a` to remove. Verify: the test of
  1.3 passes with its `#[ignore]` removed. `llvm-nm -u` of a console program's objects names no `GLUTEmu_` or
  `glfw` symbol that nothing defines. The six `v92` programs pass on Windows, and `a1` to `a4` in WSL.
- [x] 3.2 Run `reference.py --check`. It finds citations that the `Makefile` edit shifted (`meta-exeicon.md`,
  `meta-versioninfo.md`); move them with `tools\reference\shift_citations.py`. Verify: `--check` reports 0
  problems.
- [x] 3.3 Add a `DECISIONS.md` row for D1 and D3: console programs link stand-ins in place of the window code, and
  make the timer and DPI settings themselves. Add a `DIVERGENCES-QB64PE.md` row for D5: on macOS a console program
  no longer gets a Dock icon, read from GLFW's `cocoa_init.m` and not measured. Verify: both rows name this
  change.

## 4. `mouse.cpp` and the guard

- [x] 4.1 Remove the five `#ifndef DEPENDENCY_CONSOLE_ONLY` branches of `libqb\internal\c\libqb\src\mouse.cpp`
  (design D4). Verify: `a3` of `v92` still passes. A window program built first and a console program built
  second give the console program the same output as when it is built first.
- [x] 4.2 Move the citations of `mouse.cpp` that the edit shifted, in `_mousehidden.md`, `_mousedisabled.md`,
  `_mouseshow.md`, `_mousecursor.md` and the other mouse pages `reference.py --check` names. Read
  `_mousehidden.md` and `_mouseshow.md`: their sentences on `$CONSOLE:ONLY` must still be true, and now cite
  `v92_a3`. Verify: `--check` reports 0 problems.
- [x] 4.3 Add the guard of design D4 to `tools\libqb\test_same.py`: no source of an object `build.mk` names
  tests a `DEPENDENCY_` macro, except `network.cpp`. Verify: it passes, and it fails when one
  `#ifdef DEPENDENCY_CONSOLE_ONLY` is put back into `mouse.cpp`.
- [x] 4.4 Remove the known bug of `mouse.cpp` from `STATUS.md` and the matching item from `TODO.md`. Verify: no
  live document but this change names the bug.

## 5. Closing

- [x] 5.1 Run `check libqb-unit-coverage` and report in `tests\libqb\unit-coverage.md` what moved. Verify: the
  file names `qb64rust-glut-console.cpp`.
- [ ] 5.2 The next `just merge` builds every console-only program against the new link: its whole
  verification and corpus suites (user, 2026-12-12: the pragmatic engineer's view, not a run of about two hours
  in the VM now). The wasm filter is covered by `check wasm-slice` (passed 2026-12-12, 105 s), not by
  `wasm-verification`. Verify: no program fails at the merge that passed before.
- [x] 5.3 Update `STATUS.md`'s "Next": the next merge carries the run of 5.2. Verify: it says so.

## Workflow follow-up

- Sync the delta specs into `openspec\specs\compiler\pipeline\spec.md` and
  `openspec\specs\language\console-and-window\spec.md`, and archive the change.
