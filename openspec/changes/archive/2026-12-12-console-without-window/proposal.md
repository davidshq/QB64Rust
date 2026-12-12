# Proposal

## Why

Every `$CONSOLE:ONLY` program links the window code: `glut-emu.o` (2,797 lines of `libqb\src\glut-emu.cpp`) and
GLFW with GLAD in `parts\core\core.a`. A program's pass key holds the bytes of every libqb object it links. So a
change to `glut-emu.cpp` runs all 4,356 console-only programs of `verification\` again, with the 427 of the corpus
and the 357 of the upstream suite, though none of them opens a window. `glut-emu.cpp` had 6 commits since
2026-10-01, more than any other candidate of the review of what libqb links into every program (2026-12-12).

The same split fixes a known bug (`STATUS.md`). `libqb\src\mouse.cpp` tests `DEPENDENCY_CONSOLE_ONLY`, but its
object is built once and kept for every program. When a console program is the first build after `mouse.cpp`
changes, `_MOUSEHIDE`, `_MOUSESHOW`, `_MOUSECURSOR`, `_MOUSEHIDDEN` and `_MOUSEDISABLED` do nothing in every window
program after it.

The window code is not dead in a console program today. At start-up `keyboard_update_shift_state` creates the
`GLUTEmu` singleton (`libqb.cpp:4489`). That runs `glfwInit()`, which on Windows sets the process to per-monitor
DPI awareness (`parts\core\glfw\src\win32_init.c:666-670`). The singleton also sets the Windows timer to 1 ms
(`timeBeginPeriod(1)`, `glut-emu.cpp:1753`). Both are process-wide: one affects `_DESKTOPWIDTH` on a scaled
display, the other how closely `SLEEP`, `_DELAY` and `_LIMIT` keep time. Leaving the code out must keep both.

## What Changes

- A console-only program links a small object of this project's own, `libqb\src\qb64rust-glut-console.cpp`,
  in place of `glut-emu.o`, and links no `core.a`. The object defines the 11 `GLUTEmu_*` functions that the code
  every program links still names: what `glut-emu.cpp` answers when no window was made. On Windows it also makes
  the two process-wide settings GLFW and the singleton made: the 1 ms timer and the DPI awareness.
- The three stubs that the wasm target keeps in `window-console.cpp` under `QB64_EMSCRIPTEN` move into the new
  object and serve every platform.
- `mouse.cpp` loses its five `#ifndef DEPENDENCY_CONSOLE_ONLY` branches. Each function already returns at
  `OPTIONAL_GLUT` when no window is up, so a console program gets the same answers. `mouse.o` is then one object
  for every program, which fixes the known bug.
- Before any code moves: verification programs recorded from `qb64pe.exe` for what a console program answers
  through this code. They cover the lock keys, the BIOS bytes at `&H417` and `&H497`, the mouse words, `_UPTIME`,
  the timer's resolution and the process's DPI awareness.
- Not changed: window programs, the wasm target's window programs, `clipboard.a` (it does not use GLFW, and a
  console program may call `_CLIPBOARD$`), and every other libqb object.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `compiler/pipeline`: a program without a window links neither `glut-emu.o` nor `core.a`, and `mouse.o` is the
  same object for every program.
- `language/console-and-window`: what a program without a window answers for the window's keyboard and mouse
  words, and that it keeps the timer's resolution and the DPI awareness a QB64pe console program has.

## Impact

- `libqb\internal\c\libqb\build.mk` (which objects a console program links), `libqb\Makefile` (`core.a` and the
  wasm target's list of objects it leaves out).
- `libqb\internal\c\libqb\src\qb64rust-glut-console.cpp` (new), `window-console.cpp` (its wasm stubs leave),
  `mouse.cpp`.
- A new verification family of console programs, recorded from `qb64pe.exe`.
- Every pass key changes once: `build.mk`, the `Makefile` and `mouse.o` change for every program. Console
  programs then no longer key on `glut-emu.o` or `core.a`.
- No change to the compiler's crates. `DEP_CONSOLE_ONLY` already exists.
