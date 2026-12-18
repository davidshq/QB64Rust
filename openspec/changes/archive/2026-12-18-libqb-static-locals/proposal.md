# Proposal

## Why

Most of libqb's functions declare their working variables `static`: `static int32 x1, y1, x2, y2, i, …`. That
was a common speed trick when the code was written. It makes the functions non-reentrant, and it hides
mistakes from the compiler: a `static` starts at 0 and keeps its last value, so clang cannot warn when one is
read before it is set, and cannot warn when one is never used. `studies\03` §9.2 item 2 counts 892 such lines.
This is the next step of the libqb cleanup in `TODO.md` (option C, user, 2026-12-09).

A survey on 2026-12-17 (`count_statics.py`, design "Context") found, in the functions of `libqb.cpp`,
`libqb-cpp\` and `libqb\src\`: about 1,200 variables declared `static` without a starting value, 120 with one,
14 arrays and 5 constant tables. One line often declares several variables, so this is more than the 892 lines.

A trial on `libqb\src\draw.cpp` (design D1) made its 35 working variables plain locals. clang then found three
that were never used and two that it could not prove set before use. One of the two (`r` in `sub_draw`) is unset
for a screen mode no page has; the other is a false alarm. `tests\libqb\whole\draw` passed: 679 checks.

## What Changes

- In each libqb file that its unit tests cover, the `static` working variables become plain locals. Unused
  ones are removed.
- clang's warnings for a variable read before it is set are settled one by one, by reading the code: a
  starting value where a path is impossible or the warning is a false alarm, each with a comment that says
  why.
- What stays `static`: a variable with a starting value that carries state between calls, a large array or
  buffer, and a constant table. Each keeps its place.
- A `check` step, `libqb-uninitialized`, compiles every libqb source with those warnings as errors, so that a
  converted file stays clean. The five warnings libqb has today, in `graphics.cpp`, `text-output.cpp` and
  `libqb.cpp` (all false alarms), get starting values first.
- Files without unit tests that run the changed functions wait: their tests come first, as with moves (user,
  2026-12-10). They are listed in `tasks.md` and stay `static` in this change.
- Every program's pass key changes once, at the merge.

Not in this change: the `goto`s (`studies\03` §9.2 item 6) and the shared globals (item 5). Both change the
structure of the code rather than where a value lives, and need designs of their own (design "Non-Goals").

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `compiler/pipeline`: a new requirement that libqb's own sources compile without clang's warnings for a
  variable read before it is set.

## Impact

- `libqb\internal\c\libqb\src\*.cpp`: the files of task groups 2 to 4. `libqb.cpp` gets two starting values
  for the check, and keeps its statics, as `libqb-cpp\` does (no unit tests run them yet).
- `tools\libqb\uninitialized.py` (new) with its unit tests, and its step in `tools\check\steps.py`.
- `tools\reference\shift_citations.py` after each group, since reference pages cite lines of these files.
- No change to what a program does, so no `DIVERGENCES-QB64PE.md` row. The one exception would be a function
  that relied on a value left from its last call; any such case found is kept `static` and named in
  `DECISIONS.md`.
