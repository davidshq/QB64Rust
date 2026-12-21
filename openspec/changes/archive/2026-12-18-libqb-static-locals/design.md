# Design

## Context

See `proposal.md` for why. What exists, read on 2026-12-17 at `c072497a`:

- **The statics.** A survey script, kept out of the repo, counted the `static` declarations inside function
  bodies, one per variable. Its parser misses a function whose header spans several lines, so the numbers are
  a floor:

  | Kind | Count | Example |
  |---|---|---|
  | No starting value | about 1,200 | `static int32 x1, y1, x2, y2;` in `drawing.cpp` |
  | With a starting value | 120 | `static uint32 a_n = 0;` and buffers `malloc`ed once, in `drawing.cpp`'s `PAINT` |
  | Array | 14 | `static uint8 *stack_s[8192];` in `draw.cpp` |
  | Constant table | 5 | |

  The most are in `drawing.cpp` (about 200), `libqb.cpp` (about 180), `files.cpp` (about 100), `display.cpp`
  (about 85), `shell.cpp` (about 75), `text-output.cpp` (74), `hardware-rendering.cpp` (about 70) and
  `graphics-get-put.cpp` (67).
- **When a libqb function can be entered again while it runs.** `error()` only sets `new_error`
  (`error_handle.cpp`). Generated code calls `fix_error()`, and with it the BASIC handler, at the next
  statement, after the libqb function has returned. Four functions call `evnt()` while they wait, and `evnt()`
  can run an `ON TIMER` or `ON KEY` handler, which may call them again: `sub_sleep` and `func_input`
  (`INPUT$`) in `libqb.cpp`, `sub__delay` and `sub__limit` in `datetime.cpp`. A `SUB _GL` runs on the window's
  thread and may call any libqb function at the same time as `QBMAIN` (`studies\03` §9.2 item 2).
- **The stack.** `QBMAIN` runs on a thread started with the default stack: 1 MB on Windows
  (`threading-windows.cpp`, `_beginthreadex` with size 0). BASIC recursion uses the same stack, and
  `libqb_check_stack` raises error 256 at each SUB's entry when less than 256 KB is left. A libqb function
  is called from the top of that stack and returns before the next SUB starts.
- **Warnings today.** With each unit's flags from the build, every libqb source compiles with no warning from
  clang's `-Wuninitialized`, `-Wsometimes-uninitialized` and `-Wconditional-uninitialized` except five:
  `new_mode` in `graphics.cpp`'s `_DEPTHBUFFER` (line 242), `w` in `text-output.cpp`'s `qbs_print` (815),
  `tempDest` in `sub_clsDest` (1171), `x` in `libqb.cpp`'s `convert_unicode` (351) and `cp` in its
  `SCREEN` function (2040). Each is set and read under the same condition, or set for every value a caller
  passes, so none is read unset.
- **Unit tests.** `tests\libqb\unit-coverage.md` lists 25 files that have unit tests, with the share of their
  lines the tests run: 100% for `draw.cpp`, `graphics-get-put.cpp`, `colors.cpp` and `screenimage.cpp`, about
  90% or more for `putimage.cpp`, `drawing.cpp`, `image-api.cpp`, `images.cpp`, `fonts.cpp`, `display.cpp` and
  `input.cpp`, down to 37% for `network.cpp`. `libqb.cpp`, `shell.cpp`, `gfs.cpp`, `keyboard.cpp`,
  `hexoctbin.cpp`, `file-fields.cpp`, `datetime.cpp` and the string files have none.

## Goals / Non-Goals

**Goals:**

- The working variables of the covered files are plain locals, so that each call has its own, and clang
  checks that each is set before it is read.
- A check keeps every libqb source free of the three warnings.

**Non-Goals:**

- No change to what a program does. No `DIVERGENCES-QB64PE.md` row.
- No `goto` is removed. Many are the C idiom for a shared exit (`goto error`); the others are loops and
  retries written as jumps. Rewriting them changes the structure of the code, so it needs a review per
  function and a design of its own: a later change.
- The shared globals stay (`studies\03` §9.2 item 5). Passing the image to draw on, instead of the global
  `write_page`, is a redesign (`studies\03` §9.3), not a cleanup.
- The statics of `libqb.cpp`, `libqb-cpp\screen-capture.cpp` and the other files without unit tests stay.
  Their tests come first (user, 2026-12-10); converting them is a later change. `libqb.cpp` gets only the two
  starting values the check needs (task 1.2).
- No variable moves between functions or files.

## Decisions

### D1. Which statics become plain locals

A `static` inside a function becomes a plain local when all of these hold:

1. It has no starting value in its declaration.
2. It is a number, a pointer or a small record (64 bytes or less). An array, or a record larger than that,
   stays `static` (D3).
3. Once it is a local, clang gives no warning for it, or each warning is settled by D2.
4. Its address does not leave the function. clang's warnings do not follow a pointer passed to a call, so a
   local whose address is taken (`&x`) is read by hand: the call it goes to must set it before reading it.
5. In the four functions that call `evnt()`, the variable is read by hand: it must not carry a value from
   before the wait to after it that a handler's call is meant to change.

A static that is never read or written is removed.

*Why:* a static with no starting value that is always set before it is read gives the same result as a
local. Each call already overwrote it, so no call saw an earlier one's value. clang proves "set before read"
for most of them. The trial on `draw.cpp` showed the method finds what reading finds: `r` in `sub_draw`.

*Alternative not taken:* give every converted local `= 0`. That would silence the warnings without reading
the code. It would also hide the cases the warnings exist to find.

### D2. How a warning is settled

When clang warns that a converted local may be read unset, the code is read, and one of these is done:

- **A false alarm**, where the variable is set and read under the same condition (`dp_mult` in `draw_num`):
  a starting value, with a short comment saying where it is set.
- **An impossible path**, where it is unset only for an input no caller passes (`r` in `sub_draw`, unset for
  screen modes 3 to 6): a starting value that fits the other cases, with a comment naming the path.
- **A path the program can reach**, where the old code read the value left by an earlier call: the variable
  stays `static`, with a comment saying so, and a `DECISIONS.md` row names the function. Fixing what it does
  is a separate change with its own row in `DIVERGENCES-QB64PE.md`.

### D3. What stays static

- A variable with a starting value: it carries state between calls on purpose (`PAINT`'s queues, the
  buffers `malloc`ed once).
- An array, and a record over 64 bytes. They would add to the frame on the 1 MB stack that BASIC recursion
  shares, and some are large (`sub_draw`'s three stacks are 96 KB together).
- A constant table.

Each keeps its place and its declaration. The scalars are the bulk (about 1,200 of 1,340), and the hazard
of §9.2 item 2 is about them. Making the stateful ones safe for a second caller is part of the globals'
redesign.

### D4. The check: `tools\libqb\uninitialized.py`, step `libqb-uninitialized`

A new script compiles each of libqb's own sources with the toolchain's clang, with `-fsyntax-only`, every
warning off but `-Wuninitialized`, `-Wsometimes-uninitialized` and `-Wconditional-uninitialized`, and those as
errors. It prints each warning with its file and line, and exits 1 if there is one. The sources are those of
`libqb\internal\c\libqb\src\` and `libqb.cpp`, each with every feature on and with every one off, so that both
objects of a pair (`network.cpp` and its stub) are read.

- It runs every file every time, not a list of converted files, so a new file is covered when it is added.
  The five existing warnings are settled first (task 1.2), so the step passes from its first run.
- The compile flags are those `same.py` already reads from `make -n -B` for each unit, so a file sees the
  same defines as in a build. Only the flags that select warnings are changed.
- It is a `check` step in the quick layer, like `libqb-flags-out`: about 12 seconds, its inputs all of
  `libqb\` and the two scripts. It needs the toolchain and runs on the host.
- It adds nothing to the `Makefile`. The objects are built with the same flags as before, so the check
  changes no pass key.

*Alternative not taken:* `-Werror=…` in the `Makefile`. GCC on Linux has its own warning
(`-Wmaybe-uninitialized`) that depends on the optimizer and gives false alarms that clang does not, so a
Linux build could fail on a warning no Windows run sees.

### D5. How each file is checked

For each converted file: the check of D4, then the file's unit tests in `tests\libqb\whole\` pass, run alone
with the compiler (`tests\libqb\whole\README.md`). `same.py` does not apply: this is a change of code, not a
move. The whole suites run once, at the next merge into `main` (`AGENTS.md` working rule 6), which also runs
the Linux and macOS builds.

A function is converted only when its unit tests run it. `tests\libqb\unit-coverage.md` gives only totals
per file. The functions come from the report the `check` step `libqb-unit-coverage` writes beside it,
`target\coverage\libqb-unit\report.txt`, which lists each file's functions and lines not run (about a minute
on the host). A function the tests do not run keeps its statics; the file's task names it.

## Risks / Trade-offs

- **A static that carried a value on a path the tests do not run** → clang's warnings cover every path, run
  or not. Only a value passed through a pointer (D1 point 4) or kept across `evnt()` (point 5) escapes them,
  and those are read by hand.
- **A `SUB _GL` or event handler that relied on sharing a value with `QBMAIN`'s call** → no such use is
  known. It would be a data race today, with no defined result.
- **A larger frame for each converted function** → up to a few hundred bytes, inside the 256 KB that
  `libqb_check_stack` keeps. A program that recurses until error 256 may reach a different depth at the
  same line only if it calls a converted function from its deepest SUB within those few hundred bytes: not
  found in the suites' recorded outputs, checked at the merge.
- **Speed** → a local in a register is as fast as a static, or faster. Measured only by the suites' times.
- **Every program's pass key changes** → once, at the merge, as for any libqb change.

## Migration Plan

Task groups 1 to 3 are on one branch, handed over as one commit per group with its own
`just quick`. The whole suites run at the next merge into `main`. Rollback is `git revert` of a group.

## Open Questions

None. The files without unit tests get their tests and their conversion in the next change (user,
2026-12-17: "next change for the untested files").
