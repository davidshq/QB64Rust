# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.

- **Invalid UTF-8 with encoding 8 gives the same result on every platform (user, 2026-12-13, after 0.7.0).**
  In a code page 437 program, `_UPRINTWIDTH("a" + CHR$(195), 8)` is 0 on Windows and 8 on Linux. QB64pe's
  `ConvertUTF8` in `libqb\internal\c\libqb\include\unicode.h` calls `std::wstring_convert::from_bytes`: libc++
  (llvm-mingw, Windows) throws on the lone lead byte at the end and the result is cleared, while libstdc++ (GCC,
  Linux) returns the complete characters before it. By working rule 8, take one value: clear the result when
  `converted()` is not the whole length, so every platform gives 0 as QB64pe's Windows recording does. Then a
  `DIVERGENCES-QB64PE.md` row, and `v89_d2_uprintstring_cp437` leaves `tests\verification\known.linux.list`.
  It changes a libqb header, so it waited for the release's `just merge` to end.

- **A `$STRINGS` line in an `$IF` branch that is not taken is refused too (user, 2026-12-13, after 0.7.0).**
  Design D2 of `utf8-strings` refuses a `$STRINGS` line between `$IF` and `$END IF`, but the parser refuses it
  only in a branch that is taken (`strings_line` in `crates\syntax\src\parser\meta.rs`). In one not taken, such as
  `$IF LINUX THEN` on Windows, the line gets no error. The program's strings are right all the same: the scan
  before the parse (`crates\syntax\src\strings.rs`) passes over every `$IF` block. Found by the release's merge,
  where `tests\frontend\strings_in_if_errors.bas` with `$IF WIN` published nothing on Linux; the test now uses a
  branch taken everywhere. Refuse the line in every branch, and add a `check-fail` test with a branch not taken.
  It changes the compiler, and so every pass key, so it waited for the release's `just merge` to end.

- **`check` stops running steps that a change cannot reach (user, 2026-12-13; an OpenSpec change, first after
  0.7.0).** The rerun of the 0.7.0 merge took about an hour where 25 to 30 minutes would have done, for two causes
  in `tools\check`:
  1. A snapshot is an input of steps that never read it. `cli` and `format-rewrites` take all of `RUST`
     (`steps.py`), so a changed `crates\driver\tests\it\snapshots\strings_in_if_errors.check-fail.snap` ran both
     (27 minutes), though they run only `#[ignore]` tests and that snapshot belongs to `frontend.rs`.
  2. A needed step's fingerprint passes to every step that needs it (`inputs_of`, `check.py`). `linux-sync` takes
     nearly the whole tree, so any commit runs `linux-corpus` and `linux-upstream` again, and stops
     `linux-verification` from being re-judged when only `known.linux.list` changed (`can_rejudge` needs the run
     fingerprint unchanged): 17 minutes for a judgment of seconds.

  The fix, kept to these two rules:
  - A `.snap` is an input of a step only when the module its `source:` line names has a test the step runs. A
    snapshot whose `source:` line cannot be read counts as an input of every step, as now.
  - A step may name a need as ordering-only (`linux-sync`): its fingerprint does not pass on. A test in
    `tools\check\test_check.py` holds each such dependent's own inputs to cover every file the sync copies, as the
    judge lists have one.
  - A test of `make_plan` on stored records, with today's change set (the snapshot, `strings_in_if_errors.bas`,
    `known.linux.list`): `linux-verification` is re-judged, and `cli`, `format-rewrites`, `linux-corpus` and
    `linux-upstream` stand. A failed step whose run fingerprint did not change still runs.
  - `tools\check\README.md` asks for a `just merge --force` now and then, such as before a large release, to
    catch an input the narrowing missed.

  Other broad inputs (`RUST` in other steps, `tests\**` in `linux-sync`) are left until `check history` shows
  which steps run again most often without a failure. The change's large run goes in its last task only.

- **Clean up libqb now that it is this project's code (option C; user, 2026-12-09; `DECISIONS.md`).** libqb is
  edited directly since the OpenSpec change `own-libqb`. The cleanup is mechanical first: remove what cannot
  affect a program, and move code without changing it (user, 2026-12-10). `libqb.cpp` includes the 1 file
  left in `libqb\internal\c\libqb-cpp\` as one unit. **The moves wait on unit tests** (user, 2026-12-10): a file
  becomes a unit of its own, or its code otherwise moves, only after good unit tests in `tests\libqb\` cover
  it, aimed at the gaps that `tests\libqb\coverage.md` shows. `tests\libqb\unit-coverage.md` shows what a
  file's tests run of it. Seven parts are units of their own with a flag: the x86 emulator
  (`libqb\src\x86-emulator.cpp`), `PRINT USING` (`libqb\src\print-using.cpp`), `DRAW`
  (`libqb\src\draw.cpp`, 2026-12-12), graphics `GET` and `PUT` (`libqb\src\graphics-get-put.cpp`,
  2026-12-12, split from file `GET` and `PUT`), `_PUTIMAGE`
  (`libqb\src\putimage.cpp`, 2026-12-12), the color functions (`libqb\src\colors.cpp`, 2026-12-12) and the
  network code
  (`libqb\src\network.cpp`, built with the sockets or without; `libqb\include\connections.h` holds the
  handle and stream records it shares with `libqb.cpp`). `input.cpp` has a flag too, as has `shell.cpp`
  (2026-12-12). Nine more are units every program links
  (2026-12-12): `images.cpp`, `fonts.cpp`, `image-api.cpp`, `display.cpp`, `drawing.cpp`,
  `file-get-put.cpp`, `text-output.cpp`, `files.cpp` and `screen.cpp`. `_SCREENIMAGE` and `_ICON` are
  units linked only where used (`screenimage.cpp`, `icon.cpp`), and `_PRINTIMAGE` is `printimage.cpp` or
  `printimage-stub.cpp`, chosen by `DEP_PRINTER` (2026-12-12, OpenSpec change `libqb-flags-out`).
  `screen-capture.cpp` stays in `libqb-cpp\` with `_SCREENCLICK` and `_SCREENPRINT`, which test no flag.
  The hardware renderer is `libqb\src\hardware-rendering.cpp`, one source built two ways by
  `DEP_CONSOLE_ONLY`, with `libqb\include\qb64rust-hardware-rendering.h`, the state it shares with
  `libqb.cpp` (2026-12-12, `libqb-flags-out`). A header that a unit shares with `libqb.cpp` is a
  prerequisite of both in `libqb\Makefile`, as `connections.h` and `display-frame.h` are. Reference pages cite lines of libqb's files
  (`read: libqb\internal\c\libqb.cpp:454-473`), so after a move that adds or removes lines of a cited file,
  run `tools\reference\shift_citations.py` before the commit: it compares with `HEAD` and moves the
  citations by the lines that changed above them (written at the user's request, 2026-12-11). A file not
  yet covered gets its tests in `tests\libqb\whole\` before it moves. A unit that only some programs use is
  linked only into them, by a flag of its own (the driver's `OWN_PARTS`: `DEP_PRINT_USING`, `DEP_DRAW`,
  `DEP_COLORS`, `DEP_HEX_OCT_BIN`, `DEP_SHELL`, `DEP_INPUT` and eight more, as `DEP_SOCKETS`), so
  that a change to it leaves the other programs' pass keys as they were. The move and the flag are made in
  one change, so that the pass keys change once (user, 2026-12-12). A file gets a flag only
  where nothing every program links calls it: search libqb for callers of each of its functions. `libqb.cpp`
  is one object for every program, `libqb_make.o`, and tests no flag (2026-12-12, `libqb-flags-out`); the
  `check` step `libqb-flags-out` fails if a test of a `DEPENDENCY_*` macro comes back. Next: the 892 `static` locals,
  the 628 `goto`s and the shared globals of `studies\03` §9.2. Check each step with `tools\libqb\same.py` (and `--linux` for code under
  a platform's `#ifdef`): a pure move needs no program runs. Do moves in batches of about five to ten, with one
  `just quick` per batch (user, 2026-12-09). A move into a new `.cpp` is never a pure move, since the order of
  static setup and inlining may change. *Against:* what the runtime does is then held only by our suites, no
  longer by being QB64pe's code (`studies\03` §9.2, §9.3).

