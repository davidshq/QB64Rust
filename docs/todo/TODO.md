# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.

- **Clean up libqb now that it is this project's code (option C; user, 2026-12-09; `DECISIONS.md`).** libqb is
  edited directly since the OpenSpec change `own-libqb`. Next: the 892 `static` locals, the 628 `goto`s and the
  shared globals of `studies\03` §9.2. Check each step with `tools\libqb\same.py` (and `--linux` for code under
  a platform's `#ifdef`): a pure move needs no program runs. Do moves in batches of about five to ten, with one
  `just quick` per batch (user, 2026-12-09). A move into a new `.cpp` is never a pure move, since the order of
  static setup and inlining may change. *Against:* what the runtime does is then held only by our suites, no
  longer by being QB64pe's code (`studies\03` §9.2, §9.3).

