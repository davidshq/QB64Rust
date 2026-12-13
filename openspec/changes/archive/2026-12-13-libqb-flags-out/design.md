# Design

## Context

See `proposal.md` for why. What exists, read on 2026-12-12:

- **How `libqb.cpp` is built.** The `Makefile` adds `-DDEPENDENCY_<flag>` (or `-DDEPENDENCY_NO_<flag>`) to
  `CXXFLAGS` for each program flag, and adds one digit per flag to `QBLIB_NAME`: `GL`, `CONSOLE_ONLY`,
  `PRINTER`, `ICON`, `SCREENIMAGE`, `DEVICEINPUT`. The same `CXXFLAGS` reach `qbx.cpp`, which is compiled for
  each program, and the objects of `libqb\src\`, which are built once for every program and so must not test
  a flag (`DECISIONS.md` 2026-12-12, the ten units).
- **`common.h`** defines `DEPENDENCY_PRINTER`, `DEPENDENCY_ICON`, `DEPENDENCY_SCREENIMAGE` and
  `DEPENDENCY_SOCKETS` when neither the flag nor its `NO_` form is given, and `QB64_GUI` when
  `DEPENDENCY_CONSOLE_ONLY` is not. `QB64_GUI` also selects headers: GLAD and GL on every platform, and on
  Windows `windows.h` explicitly only when `QB64_GUI` is off.
- **The tests left**, by flag:
  - `QB64_GUI`: `libqb.cpp` lines 141 to 371 (stubs of `new_hardware_img` and its family, or the real
    ones), and `hardware-rendering.cpp`: `GLUT_IDLE_FUNC`'s frame timing and the whole renderer from line 113.
  - `DEPENDENCY_GL`: `display_lock_modal_count` and its use in `gui_modal_lock_begin` and `gui_modal_lock_end`
    (`libqb.cpp` 382 to 405); in `hardware-rendering.cpp` the declaration of `SUB__GL`, the early return when
    there is no new frame and no `SUB _GL` (line 1243), and the call of `SUB__GL` under the display lock (1294
    to 1317). Generated code defines `SUB__GL` only for a program with `SUB _GL` (sema asks for the part `Gl`,
    `crates\sema\src\check\proc.rs`).
  - `DEPENDENCY_CONSOLE_ONLY`: `sub_end` sets `screen_hide = 1` (`libqb.cpp` 3062), and `sub__icon` skips
    `GLUTEmu_WindowSetIcon`.
  - `DEPENDENCY_ICON`: `sub__icon` is defined only with it. Only generated code calls it.
  - `DEPENDENCY_DEVICEINPUT`: `QB64_GAMEPAD_INIT` at start-up, `QB64_GAMEPAD_POLL` in `MAIN_LOOP` (not on
    macOS) and in `GLUT_IDLE_FUNC` (macOS only), `QB64_GAMEPAD_SHUTDOWN` at exit. They are defined in
    `parts\input\game_controller\game_controller.cpp`, linked only with the flag.
  - `DEPENDENCY_SCREENIMAGE`: `func__screenimage` is defined only with it (`screen-capture.cpp` 1 to 99). Only
    generated code calls it.
  - `DEPENDENCY_PRINTER`: `sub__printimage` is the printer code or a stub (`screen-capture.cpp` 1194 to 1301).
    `libqb.cpp` (the `LPRINT` timeout in `MAIN_LOOP`, and at exit) and `text-output.o` call it in every program.
  - `_SCREENCLICK` and `_SCREENPRINT` (`screen-capture.cpp` 101 to 1193) test no flag.
- **Tests.** `tests\libqb\whole\hardware_rendering` has 15 checks, of the part a console program compiles.
  The whole suites ran 47.3% of `hardware-rendering.cpp`'s lines and 14.3% of `screen-capture.cpp`'s
  (`tests\libqb\coverage.md`). `_SCREENCLICK` and `_SCREENPRINT` call `SendInput` (Windows) or the macOS event
  functions at once, with no argument check before. `sub__printimage` checks the image handle (error 258), then
  opens the default printer.

## Goals / Non-Goals

**Goals:**

- One object of `libqb.cpp` (spec, "libqb.cpp is one object for every program"), and a check that keeps it so.
- Each piece of code that depended on a flag is chosen at link time by that flag, or reads a fact the
  per-program `qbx.cpp` gives it.

**Non-Goals:**

- No change to what any program does. No `DIVERGENCES-QB64PE.md` row.
- `_SCREENCLICK` and `_SCREENPRINT` do not move (D7). `libqb-cpp\` then keeps one file.
- The objects of `libqb\src\` keep getting the `-D` flags; only `libqb.cpp`'s rule drops them. Whether every
  object built once should drop them is a later step.
- No new driver flag and no new runtime part.

## Decisions

### D1. `libqb.cpp`'s rule removes the program flags, and a check keeps them out

The rule that compiles `libqb.cpp` (`libqb\Makefile`, `$(QBLIB)`) uses
`$(filter-out -DDEPENDENCY_%,$(CXXFLAGS))`, and `QBLIB_NAME` loses its six digits. `common.h` then gives the
defaults: `QB64_GUI` on, and `DEPENDENCY_PRINTER`, `DEPENDENCY_ICON`, `DEPENDENCY_SCREENIMAGE` and
`DEPENDENCY_SOCKETS` defined. Those four only select headers once D2 to D6 are done (`winspool.h`).

`tools\libqb\same.py` gets a mode `--flags-out` that preprocesses `libqb.cpp` once with every flag of
`FEATURES` and once with none, and fails if the two outputs differ. A `DEPENDENCY_` test added later then
makes `just quick` fail: a new `check` step runs the mode whenever `libqb.cpp` or a header it includes
changes. The spec scenario "A flag tested again" asks the check to name the file and
line: the mode keeps the line markers and prints the file and line of the first difference.

"Every flag" includes `DEP_CONSOLE_ONLY`, but with `QB64_GUI` defined on the command line, as `common.h` defines it
for the one object. Without that, `common.h`'s own choice of headers (GLAD and GL, `windows.h`, and the `int64`
macro, which changes every use of it) would make the texts differ, though `libqb.cpp` tests nothing. Only the
text of libqb's own files is compared: system headers that `common.h` chooses by a flag, such as `winspool.h`,
are left out.

*Alternative:* keep the digits and only stop testing the flags. Then nothing stops a new test from coming
back, and the variants stay. Rejected.

### D2. The hardware renderer is one source built two ways, chosen by `DEP_CONSOLE_ONLY`

`libqb-cpp\hardware-rendering.cpp` and `libqb.cpp`'s lines 141 to 371 become
`libqb\src\hardware-rendering.cpp`, their code unchanged, with includes in front. `build.mk` builds it twice,
as it builds `network.cpp`: `hardware-rendering.o` for window programs, and `hardware-rendering-console.o`,
compiled with `-DDEPENDENCY_CONSOLE_ONLY`, for console programs. `libqb-objs-y$(DEP_CONSOLE_ONLY)` and
`libqb-objs-$(DEP_CONSOLE_ONLY)` choose one, as they do for `window-gui.o` and `window-console.o`.

Whatever both halves share with `libqb.cpp` (the display frame, `hardware_img_handles`, the display-order
variables) goes in a header of `libqb\include\`, as `display-frame.h` did for `display.cpp`.

*Alternative:* a runtime test of "is there a window". The renderer's GUI half calls GL and `GLUTEmu_`
functions that a console program does not link (spec "A program without a window links no window code"), so
it cannot be in the console program's link at all. Rejected.

### D3. Whether a program has `SUB _GL` comes from `qbx.cpp`

`qbx.cpp` defines, under `#ifdef DEPENDENCY_GL`:

```cpp
extern const int32_t qb64rust_has_sub_gl = 1;
void qb64rust_call_sub_gl() { SUB__GL(); }
```

and otherwise `extern const int32_t qb64rust_has_sub_gl = 0` and an empty `qb64rust_call_sub_gl`. The
`extern` is needed: a `const` at namespace scope otherwise has internal linkage in C++, and the renderer could
not link to it unless the header's declaration came first. The renderer's
`#ifndef DEPENDENCY_GL` early return becomes `if (!qb64rust_has_sub_gl)`, and its `#ifdef DEPENDENCY_GL`
block becomes `if (qb64rust_has_sub_gl) { … qb64rust_call_sub_gl(); … }`. The `goto abort_gl` and its label
stay inside the block. The declarations go in a header of `libqb\include\` that `qbx.cpp` and the renderer
include.

`display_lock_modal_count` and the two modal-lock functions lose their `#ifdef`. Without a `SUB _GL` nothing
raises `display_lock_request`, so the test `display_lock_request > display_lock_confirmed` is false and the
count is read nowhere: the code does nothing a program can see.

*Alternative:* generated code defines the value and the call. That needs the code generator to change and
every IR snapshot of a `SUB _GL` program to change. `qbx.cpp` is compiled for each program already, and already
tests `DEPENDENCY_SHELL` for `CHAIN` (`DECISIONS.md` 2026-12-12). Chosen for that reason.

### D4. `_PRINTIMAGE` is a pair; `_SCREENIMAGE` and `_ICON` are objects of their own

- `libqb\src\printimage.cpp` holds the printer's `sub__printimage`, and `libqb\src\printimage-stub.cpp` the
  stub. `build.mk` links `printimage.o` with `DEP_PRINTER` and the stub without it. Both are this project's
  split of QB64pe's code, so the files keep QB64pe's text and say where they came from.
- `libqb\src\screenimage.cpp` holds `func__screenimage`, linked only with `DEP_SCREENIMAGE`, with no stub:
  only generated code calls it, and a program that calls it is built with the flag (the built-in's
  `dependency` in `builtins.json`).
- `libqb\src\icon.cpp` holds `sub__icon`, linked only with `DEP_ICON`. Its `#ifndef DEPENDENCY_CONSOLE_ONLY`
  goes: `qb64rust-glut-console.cpp` gets a `GLUTEmu_WindowSetIcon` that does nothing, which is what the console
  build did.

The objects need no entry in the driver's `OWN_PARTS`: their flags are the old compiler's, which `make_flags`
passes already.

### D5. The game controller gets a stub object

`parts\input\game_controller\game_controller-stub.cpp` defines `QB64_GAMEPAD_INIT`, `QB64_GAMEPAD_POLL` and
`QB64_GAMEPAD_SHUTDOWN` doing nothing. The `Makefile` links it when `DEP_DEVICEINPUT` is off, beside where it
adds `game_controller.a` when it is on. `libqb.cpp` and the renderer then call the three functions without a
test. On macOS the poll stays in `GLUT_IDLE_FUNC` and out of `MAIN_LOOP`; that test is of `QB64_MACOSX`, a
platform macro that is the same for every program on one platform.

### D6. `sub_end` asks the window object whether to hide the screen

`window-gui.cpp` and `window-console.cpp`, chosen by `DEP_CONSOLE_ONLY`, each define
`void window_end_program_screen()`: the console one sets `screen_hide = 1`, the window one does nothing.
`sub_end` calls it where the `#ifdef` was. The declaration goes in `window.h`.

*Alternative:* drop the line because a console program starts with `screen_hide` set. `window-console.cpp`'s
`_SCREENSHOW` clears it, so a console program can reach `sub_end` with it clear. Rejected.

### D7. `_SCREENCLICK` and `_SCREENPRINT` stay where they are

The user's ruling (2026-12-12: "stay"). They test no flag, so this change does not need to move them. Moving them would need unit tests first (user,
2026-12-10), and a test of either sends real mouse or keyboard input to the desktop it runs on. Those tests
could only run in the suites VM. So `libqb-cpp\screen-capture.cpp` keeps only these two functions, still
included by `libqb.cpp`. A later change may make them a part of their own with tests run in the VM.

### D8. The tests before the moves

Each moved piece first gets checks in `tests\libqb\whole\`, values recorded from `qb64pe.exe`, as the earlier
moves did. What they can ask safely on the host:

- The renderer (D2): `hardware_rendering` grows to cover the window half's functions that need no window
  (`new_hardware_img` and its family, `sub__displayorder`, the display-order variables). The renderer itself
  needs a window and stays covered by the corpus's screen programs (`tests\corpus\screen\`) and the
  verification programs that draw.
- `_PRINTIMAGE` (D4): the stub, and the printer's handle checks (error 258 for a freed or unknown image). The
  rest opens the default printer and is not run.
- `_SCREENIMAGE` (D4): the size of the image it returns with and without coordinates, the clipping of
  coordinates outside the desktop, and that the handle can be freed. Reading the desktop changes nothing on it.
- `_ICON` (D4): the error for a bad handle, in a console program and a window program.
- The game controller stub (D5) and D6 change no code that moves, so they need no unit test; the
  device programs (`v47_b_devices`, `v61_m_stick`, `v61_m_strig` and others) and the console-only and `END`
  programs (`v59_a5_console_only`, `v61_m_end`, `v26_e_end` and others) cover them (tasks 1.1 and 1.2).

`tests\libqb\unit-coverage.md` reports what the new checks run. What cannot run on the host is named there as
not covered.

## Risks / Trade-offs

- [The static setup order in `libqb.cpp` changes when code moves out] → each move is one step with its own
  `just quick`, and the moved code keeps its statics in the order they were.
- [A program with `SUB _GL` behaves differently with a runtime test than with the compiled-out code] → the
  test reads a `const` of `qbx.cpp`; the `v`-families with `SUB _GL` and the screen suites run in the suites
  VM before the archive.
- [`common.h`'s defaults now apply to `libqb.cpp`: `DEPENDENCY_PRINTER` includes `winspool.h` in every build]
  → header only. The `--flags-out` check of D1 confirms that nothing else differs.
- [Every pass key changes once] → as in the earlier libqb changes; the suites at the next `just merge` run
  everything again anyway.

## Migration Plan

The steps follow the tasks, each a commit of its own with its tests first: D5 and D6 (no move), D3, D4, D2, and
D1 last, when no test is left. Rolling back a step is reverting its commit; the pass keys change again.
