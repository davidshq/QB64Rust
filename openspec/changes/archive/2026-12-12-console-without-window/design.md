# Design

## Context

See `proposal.md` for why. What exists, read on 2026-12-12:

- **How a console program links today.** `build.mk` already swaps two pairs of objects on `DEP_CONSOLE_ONLY`:
  `window-gui.o` or `window-console.o`, and `main-thread-gui.o` or `main-thread-console.o`. `glut-emu.o` is
  linked into every program (`libqb-objs-y`), and the `Makefile` adds `$(QB_CORE_LIB)`, `parts\core\core.a`
  (GLFW and GLAD), to every link.
- **What still names the window code in a console program.** `llvm-nm -u` of the console build's objects lists
  11 functions of `glut-emu.cpp`:
  - `libqb.cpp` (`libqb_make_010000.o`): `GLUTEmu_WindowSetShouldClose`, from `GLUT_EXIT_FUNC`, which only
    the window's close button calls.
  - `keyboard.o`: `GLUTEmu_KeyboardIsKeyModifierSet`, `GLUTEmu_KeyboardToggleLockKeyState`,
    `GLUTEmu_KeyboardGetKeyName` and `GLUTEmu_WindowIsFocused`.
  - `mouse.o`: `GLUTEmu_MouseSetCursorMode`, `GLUTEmu_MouseGetCursorMode`, `GLUTEmu_MouseSetStandardCursor`,
    `GLUTEmu_MouseSetCustomCursor` and `GLUTEmu_MouseMove`.
  - Generated code: `GLUTEmu_TimeGet`, the callname of `_UPTIME` (`tools\builtins\builtins.json`).

  No part archive (`audio.a`, `image.a`, `font.a`, `clipboard.a`, `game_controller.a`, `data_processing.a`)
  names GLFW or a `GLUTEmu_` function. The console build of `libqb.cpp` names no GL or GLFW function.
- **Which of those calls run.** In a console program `libqb_is_glut_up()` is always false
  (`main-thread-console.cpp`). Every call in `mouse.cpp` and the lock-key words of `keyboard.cpp` sits behind
  `OPTIONAL_GLUT` or `NEEDS_GLUT`, and `GLUTEmu_KeyboardGetKeyName` and `GLUTEmu_WindowIsFocused` are called only
  from the window's keyboard callbacks. Three calls run without a guard:
  - `keyboard_update_shift_state` and the BIOS byte at `&H497` call `GLUTEmu_KeyboardIsKeyModifierSet`.
    `libqb.cpp:4489` calls it at start-up, with the comment "This call also instantiates the GLUTEmu singleton
    on the main thread".
  - `_UPTIME` calls `GLUTEmu_TimeGet`.
- **What creating the singleton does** (`GLUTEmu()`, `glut-emu.cpp:1747`): `timeBeginPeriod(1)` on Windows, then
  `glfwInit()`. GLFW's start-up has process-wide effects:
  - Windows (`win32_init.c:665-670`): per-monitor DPI awareness, V2 on Windows 10 1703 and later. It also makes a
    hidden helper window and loads the input DLLs, which no program can observe.
  - Linux (`x11_init.c:1256`): if `LC_CTYPE` is `"C"`, it is set from the environment. This happens before
    `XOpenDisplay`, so with or without a display. Every Linux program links `-lX11`, so `libX11.so.6` always
    loads.
  - macOS (`cocoa_init.m:549-605`): `[NSApplication sharedApplication]`, and with the menu bar hint on (GLFW's
    default) the activation policy "regular", which gives the process a Dock icon. `chdir` to a bundle's
    resources happens only inside an app bundle.
- **The answers with no window.** `KeyboardIsKeyModifierSet` reads `keyboardModifiers`, which only the window's
  callbacks set, so it is false. `isWindowFocused` starts false and `cursorMode` starts `Normal`
  (`glut-emu.cpp:2313`, `2328`). `WindowSetShouldClose`, `KeyboardGetKeyName` and the cursor setters check
  `window != nullptr` and only log. `TimeGet` is `glfwGetTime()`, counted from `glfwInit()` at start-up.
- **The wasm target already does this.** Its console programs leave out `glut-emu.o`, `core.a` and `clipboard.a`
  (`libqb\Makefile:491`), and `window-console.cpp` defines three stubs under `QB64_EMSCRIPTEN`:
  `GLUTEmu_KeyboardIsKeyModifierSet`, `GLUTEmu_KeyboardToggleLockKeyState` and `GLUTEmu_TimeGet` (OpenSpec
  change `wasm-console`). wasm-ld does not report the mouse functions, which only dead code names.
- **Tests.** Of the 4,356 console-only programs of `verification\`, `_CAPSLOCK` appears in 7, `_MOUSEHIDE` in 4,
  `_UPTIME` in 3, `_DESKTOPWIDTH` in 2, and `_MOUSEHIDDEN`, `_MOUSEDISABLED`, `_MOUSEMOVE`, `_MOUSEINPUT` and
  `PEEK(&H417)` in none. No program tests the timer's resolution or the DPI awareness.

## Goals / Non-Goals

**Goals:**

- A console program links no `glut-emu.o` and no `core.a`, and answers as before.
- Every object that console and window programs both link is built without `DEPENDENCY_CONSOLE_ONLY`, so the
  order of builds cannot change it.
- What a console program answers through this code is recorded from `qb64pe.exe` before the code moves.

**Non-Goals:**

- `clipboard.a`. It does not use GLFW, and `_CLIPBOARD$` works in a console program on Windows.
- The other tests of `DEPENDENCY_*` flags in `libqb.cpp` and `libqb-cpp\` (a later step in `TODO.md`).
- GLFW's log lines. With logging on, a console program no longer logs GLFW's start-up.
- `tools\libqb\same.py` builds without `DEPENDENCY_CONSOLE_ONLY` and does not see the new file. It is new code,
  not moved code, so `same.py` has nothing to compare it with.

## Decisions

### D1. A console object of stand-ins in place of `glut-emu.o`

The stand-ins go in a new file, `libqb\internal\c\libqb\src\qb64rust-glut-console.cpp`. `build.mk` links it in
place of `glut-emu.o`, as it already swaps `window-console.o` for `window-gui.o`:

```make
libqb-objs-y$(DEP_CONSOLE_ONLY) += $(PATH_LIBQB)/src/glut-emu.o
libqb-objs-$(DEP_CONSOLE_ONLY) += $(PATH_LIBQB)/src/qb64rust-glut-console.o
```

The `Makefile` adds `$(QB_CORE_LIB)` only when `DEP_CONSOLE_ONLY` is not `y`. The wasm target's filter keeps
leaving out `clipboard.a`; `glut-emu.o` and `core.a` are no longer there to filter.

The file is this project's, named `qb64rust-*`, because libqb's own functions call it (`AGENTS.md` working rule
22). The three wasm stubs move out of `window-console.cpp` into it and serve every platform.

*Alternatives.* `#ifdef DEPENDENCY_CONSOLE_ONLY` inside `glut-emu.cpp`: rejected, because an object of
`libqb\src\` is built once for every program, which is the bug this change fixes in `mouse.cpp`. Weak definitions
that `glut-emu.o` overrides: rejected, because weak symbols in COFF objects behave differently between linkers,
and the console link would still need `glut-emu.o` to be absent. Guards in `keyboard.cpp` and `mouse.cpp` that
skip the calls: rejected, because the calls would still be named, and the link would still need the functions.

### D2. Each stand-in answers what `glut-emu.cpp` answers with no window

| Function | Stand-in | `glut-emu.cpp` with no window |
|---|---|---|
| `GLUTEmu_WindowSetShouldClose` | nothing | logs "Window not created" |
| `GLUTEmu_WindowIsFocused` | `false` | `isWindowFocused`, which starts false |
| `GLUTEmu_KeyboardIsKeyModifierSet` | `false` | `keyboardModifiers`, which only the window sets |
| `GLUTEmu_KeyboardToggleLockKeyState` | `false`, nothing toggled | never reached: `OPTIONAL_GLUT` returns first |
| `GLUTEmu_KeyboardGetKeyName` | `nullptr` | logs, `nullptr` |
| `GLUTEmu_MouseSetCursorMode`, `GLUTEmu_MouseMove` | nothing | never reached |
| `GLUTEmu_MouseSetStandardCursor`, `GLUTEmu_MouseSetCustomCursor` | `false` | never reached |
| `GLUTEmu_MouseGetCursorMode` | `Normal` | `cursorMode`, which starts `Normal`; never reached |
| `GLUTEmu_TimeGet` | seconds since the file's static start-up, by `std::chrono::steady_clock` | `glfwGetTime()`, counted from `glfwInit()` at start-up |

`_UPTIME` starts counting a little earlier, at static start-up instead of after `command_initialize`. The
difference is the time `main` takes to reach `libqb.cpp:4489`, well under a millisecond.

### D3. The process settings that GLFW and the singleton made

A static object in `qb64rust-glut-console.cpp` makes them at static start-up, before `main`:

- **Windows:** `timeBeginPeriod(1)`, undone by `timeEndPeriod(1)` in its destructor, as `~GLUTEmu()` does. Then
  the DPI awareness in GLFW's order: `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)`
  where `user32.dll` has it, else `SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE)` where `shcore.dll`
  has it, else `SetProcessDPIAware()`. The first two are looked up with `GetProcAddress`, as GLFW does
  (`loadLibraries`), so that the program still starts on older Windows.
- **Linux:** if `setlocale(LC_CTYPE, NULL)` is `"C"`, `setlocale(LC_CTYPE, "")`.
- **macOS:** nothing. The Dock icon that GLFW gives a console program is not kept (D5).

Static start-up runs before `main`, earlier than the singleton did. Nothing between the start of `main` and
`libqb.cpp:4489` reads the timer resolution, the DPI or the locale. `command_initialize` only copies `argv`.

*Alternatives.* Making the settings in the stand-in of `GLUTEmu_KeyboardIsKeyModifierSet` on its first call, which
is exactly when the singleton made them: rejected, because a reader of the stand-in would not expect it. Dropping
the settings with a `DIVERGENCES-QB64PE.md` row: rejected. On Windows the default timer is 15.6 ms, so 100 waits
of `_DELAY 0.001` would take about 1.6 seconds instead of about 0.15. Working rule 8 covers values that depend on
the machine, and this one depends on our build instead.

### D4. `mouse.cpp` without its `DEPENDENCY_CONSOLE_ONLY` branches

The five `#ifndef DEPENDENCY_CONSOLE_ONLY` blocks in `sub__mousehide`, `sub__mouseshow`, `sub__mousecursor`,
`func__mousehidden` and `func__mousedisabled` lose their `#else` branches. Each function's window branch starts
with `OPTIONAL_GLUT`, which returns at once in a console program. So the answers stay the same: nothing done, and
`0` (`QB_FALSE`) from the two functions. `sub__mouseshow` and `sub__mousecursor` test `is_error_pending()` before
the block, so that stays the same too. `mouse.o` is then one object for every program, which fixes the known bug.

A new check keeps it so. It fails when the source of any object `build.mk` names, linked into every program or by
a flag, tests a `DEPENDENCY_` macro: each is built once under its name. `network.cpp` is allowed, because
`build.mk` builds it two ways under two names.
The check goes in `tools\libqb\test_same.py`, beside the check of `FEATURES`, since both read `build.mk` and the
driver as text.

### D5. macOS keeps no Dock icon

A console program on macOS no longer calls `glfwInit()`, so it no longer becomes a "regular" application with a
Dock icon. No program output changes. It gets a `DIVERGENCES-QB64PE.md` row. It is not measured, since no Mac
runs here, so the row says it is read from GLFW's source (`cocoa_init.m:604`).

### D6. Tests first, recorded from `qb64pe.exe`

A new verification family, `verification\v92_*`, holds console-only programs for the scenarios of the delta spec
`language/console-and-window`:

- the lock keys, before and after `_CAPSLOCK _TOGGLE`;
- `PEEK(&H417)` and `PEEK(&H497)` after `DEF SEG = 0`;
- `_MOUSEHIDE`, `_MOUSESHOW` with and without a style, `_MOUSEMOVE`, `_MOUSECURSOR`, `_MOUSEHIDDEN`,
  `_MOUSEDISABLED` and `_MOUSEINPUT`, each followed by `ERR`;
- `_UPTIME`, by ranges, not exact values;
- 100 waits of `_DELAY 0.001`, printed as one `-1` or `0` for "under 0.6 seconds";
- the DPI awareness, by `DECLARE LIBRARY` calls of `GetThreadDpiAwarenessContext` and
  `GetAwarenessFromDpiAwarenessContext`, Windows only.

Each is recorded from `qb64pe.exe` and passes with today's compiler before D1 to D4 are built. The family's line
in `verification\README.md` says what it shows. The two Windows-only programs get the `known.linux.list` lines
their kind of program has.

The link of D1 is checked by a test in `crates\driver\tests\it\cli.rs`, on Windows only. It builds
`$CONSOLE:ONLY` and `PRINT "hi"` and reads the symbol file the build keeps (`<exe>.sym` in the build folder): it
holds no `glfw` symbol. A window program's symbol file holds them.

## Risks / Trade-offs

- **A call path in a console program that reaches the window code and was not found** → The link finds it: an
  undefined `GLUTEmu_` or `glfw` symbol fails the build of every console program that names it. The verification
  and corpus suites build all 4,783 console-only programs at the merge.
- **A stand-in answers differently from `glut-emu.cpp`** → D2's table was read from the code, and the family of D6
  is recorded before the change and must still pass after it.
- **The timer test is about time** → Its threshold of 0.6 seconds is 4 times what 100 waits of 1 ms take with
  the 1 ms timer, and a third of what they take without it. A run under heavy load that misses it passes when run
  alone, which the runner already forgives.
- **The DPI awareness on the suites VM** → The VM's display is not scaled, so `_DESKTOPWIDTH` cannot show the
  difference. The program of D6 reads the awareness itself, which does not depend on the scale.
- **Every pass key changes once** → `build.mk`, the `Makefile` and `mouse.o` change. Land it before the next
  merge's `just merge`, with the other libqb changes of 2026-12-12, so that the suites run once for all of them.

## Migration Plan

Nothing to migrate. Rollback is reverting the change. Programs built before it keep working, since a program
holds the libqb code it was linked with.

## Open Questions

- The exact Windows build where `SetProcessDpiAwarenessContext` first exists is not needed: D3 looks it up
  rather than testing the version, so the order matches GLFW's on every build.
