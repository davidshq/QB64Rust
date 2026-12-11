# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.

- **Clean up libqb now that it is this project's code (option C; user, 2026-12-09; `DECISIONS.md`).** libqb is
  edited directly since the OpenSpec change `own-libqb`. The cleanup is mechanical first: remove what cannot
  affect a program, and move code without changing it (user, 2026-12-10). `libqb.cpp` includes the 18 files
  of `libqb\internal\c\libqb-cpp\` as one unit. **The moves wait on unit tests** (user, 2026-12-10): a file
  becomes a unit of its own, or its code otherwise moves, only after good unit tests in `tests\libqb\` cover
  it, aimed at the gaps that `tests\libqb\coverage.md` shows. `tests\libqb\unit-coverage.md` shows what a
  file's tests run of it. The x86 emulator is moved: it is the unit `libqb\src\x86-emulator.cpp` (2026-12-11). A move must leave `libqb.cpp`'s line numbers as
  they are, since reference pages cite them (`read: libqb\internal\c\libqb.cpp:490-509`): the emulator's
  `#include` line became that of `display-state.cpp`, which holds the lines that stood after it.
  `tests\libqb\whole\` has tests for `print-using.cpp` and `network.cpp`; a file not yet covered gets its
  tests there before it moves. Then: make some of those files units of their own (`PRINT USING`, the network
  code), and move the 30 lines that test a `DEPENDENCY_*` flag out of the
  rest, so that most of libqb is built once and not per program's flags. After that: the 892 `static` locals,
  the 628 `goto`s and the shared globals of `studies\03` §9.2. Check each step with `tools\libqb\same.py` (and `--linux` for code under
  a platform's `#ifdef`): a pure move needs no program runs. Do moves in batches of about five to ten, with one
  `just quick` per batch (user, 2026-12-09). A move into a new `.cpp` is never a pure move, since the order of
  static setup and inlining may change. *Against:* what the runtime does is then held only by our suites, no
  longer by being QB64pe's code (`studies\03` §9.2, §9.3).

