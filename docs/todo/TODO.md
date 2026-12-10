# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.

- **Clean up libqb now that it is this project's code (option C; user, 2026-12-09; `DECISIONS.md`).** libqb is
  edited directly since the OpenSpec change `own-libqb`. The cleanup is mechanical first: remove what cannot
  affect a program, and move code without changing it (user, 2026-12-10). `libqb.cpp` includes the 18 files
  of `libqb\internal\c\libqb-cpp\` as one unit. Next: make some of those files units of their own (the x86
  emulator, `PRINT USING`, the network code), and move the 30 lines that test a `DEPENDENCY_*` flag out of the
  rest, so that most of libqb is built once and not per program's flags. After that: the 892 `static` locals,
  the 628 `goto`s and the shared globals of `studies\03` §9.2. Check each step with `tools\libqb\same.py` (and `--linux` for code under
  a platform's `#ifdef`): a pure move needs no program runs. Do moves in batches of about five to ten, with one
  `just quick` per batch (user, 2026-12-09). A move into a new `.cpp` is never a pure move, since the order of
  static setup and inlining may change. *Against:* what the runtime does is then held only by our suites, no
  longer by being QB64pe's code (`studies\03` §9.2, §9.3).

