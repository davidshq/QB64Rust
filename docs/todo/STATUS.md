# Status and next steps

Updated 2026-12-13, on branch `utf8-strings`.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 41 (`c6cc1af8`, branch `modules`) is the last merge into `main`, released as 0.6.0 (tag
`v0.6.0`): modules behind the `MODULES` extension, lists and maps behind `COLLECTIONS`, and calls of a SUB with
parentheses behind `CALLPARENS`, which the edition `next` turns on. Branch `utf8-strings` follows it and brings
release 0.7.0: UTF-8 strings with the standard module `Text`, chosen by the edition `next`; typed text as UTF-8;
the six topic guides; and libqb as this project's own code, split into units linked only where a program uses
them and built in `build\`. No milestone is open.

## Waiting on the user

A question left open is put again at the next merge into `main`.

- `studies\63` §6: which of the other features that would simplify Civil War Strategy to build, and in which
  order, and whether to write a study of the typed index (2026-12-12). Rows 1, 2, 3 and 5 are built, and
  of row 4 the several results and `BYREF`; its default parameters are not.

The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **Declarations with a value: the OpenSpec change `declare-with-value`**, built and archived 2026-12-13 on
  its branch. It adds the language extension `DIMINIT` (`DIM n AS LONG = 5`, `FOR i AS INTEGER = 1 TO 3`) to
  the edition `next`. Left: `check full` in the suites VM before its merge.
- **Compound assignment: the OpenSpec change `compound-assign`**, built 2026-12-14 on the branch
  `declare-with-value`. It adds the language extension `OPASSIGN` (`n += 1`, `a(i) -= 2`, `n *= 3`)
  to the edition `next`; its specs are merged into `openspec\specs\`. Left: the user's review, the archive, and
  `check full` with the branch's merge.
- **Interpolated strings: the OpenSpec change `string-interpolation`**, built 2026-12-14 on the branch
  `declare-with-value`. It adds the language extension `INTERPOLATION` (`$"{n} items"`, a number as
  `_TOSTR$` gives it) to the edition `next`; its specs are merged into `openspec\specs\`, and `check full`
  passed on 2026-12-14 but for `wasm-slice`. There four pages failed on `EBUSY`: another process held a
  file of the page's folder for a moment. `tools\wasm\browser.mjs` now tries such a read again for about
  6 s. Left: the user's review and the archive.
- **Return values: the OpenSpec change `return-value`**, built 2026-12-14 on the branch
  `declare-with-value`. It adds the language extension `RETURNVALUE` to the edition `next`: `RETURN value`
  in a FUNCTION, several results (`RETURNS (q AS LONG, r AS LONG)`, `q, r = DivMod(17, 5)`), and `RETURNS`
  in place of the header's `AS`. `GOSUB` and its forms are off there. Its specs are not yet merged. Left:
  `check full`, the user's review, and the archive.
- **Parameter passing: the OpenSpec change `parameter-passing`** (`studies\64`), built and archived
  2026-12-15 on the branch `declare-with-value`, its specs merged. It adds the language extension `PARAMS`
  to the edition `next`: every argument of a SUB or FUNCTION is a copy, a whole array included, and `BYREF`
  before the parameter and the argument shares the caller's variable (`Bump BYREF total&`). Left: `just
  merge` with the branch.
- **Review QB64pe's new commits at the next merge** (`AGENTS.md` working rule 7). Last reviewed: `c2b613582`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **libqb's coverage: the OpenSpec change `libqb-coverage`**, archived 2026-12-11. Its first whole run
  (2026-12-10, 94 minutes) found 61.8% of libqb's own lines run, 56.0% of its branches and 51.3% of its
  functions. The lowest, beside the font stub `stub_font.cpp` (0%), are `screen-capture.cpp` (14.3% of lines),
  `x86-emulator.cpp` (15.1%) and `clipboard.cpp` (18.1%). The `check` step `libqb-coverage` (`--where vm`, in no layer) runs the three whole
  suites against libqb compiled for clang's coverage. It writes `tests\libqb\coverage.md`, a summary
  per file of which of libqb's lines, branches and functions they reach. It is step 1 of libqb's tests; unit
  tests where the summary shows gaps, then sanitizers and fuzzing, follow as changes of their own. The libqb
  cleanup in `TODO.md` can use it. The step `libqb-unit-coverage` writes `tests\libqb\unit-coverage.md`: what
  the unit tests run of the files they are written for. Seventeen parts of `libqb.cpp` are units of their own,
  each after its tests in `tests\libqb\whole\`. Eight have a flag and link only into the programs that use them:
  the x86 emulator, `PRINT USING`, `DRAW`, graphics `GET` and `PUT`, `_PUTIMAGE`, the color functions, the
  network code and `INPUT`. Nine link into every program: images, fonts, the image functions, the display,
  drawing, file `GET` and `PUT`, text output, files and `SCREEN`. Only `screen-capture.cpp`, with
  `_SCREENCLICK` and `_SCREENPRINT`, stays in `libqb-cpp\` (`TODO.md`).
- **The guide's topic guides** (`studies\59` §9): six are built by the OpenSpec change `guide-topics`, written
  for the `next` edition, in `docs\guide\topics\` with 24 programs and 5 transcripts. All 20 tasks are
  done. Left: the user's review and the archive.
  The step `format-rewrites` now also checks the rewrite
  `CallParens` on its 1,182 programs: 641 s on the host on 2026-12-08, against 303 s at the last merge. The website's `main`
  on GitHub holds the cookbook's and the tutorial's build (`fac6745`). Its branch `earlier-docs`, not committed,
  keeps a copy of the documentation of release 0.5.0 (`DECISIONS.md` 2026-12-08).
- **The tutorial and the cookbook are rewritten for `next`** where that fits, as a change after `guide-topics`
  (user, 2026-12-08).
- **Dependencies per project** (`studies\50` §6.4 step 1): a `[dependencies]` table in `qb64rust.toml`, a lock
  file and `qb64rust fetch`, as an OpenSpec change after modules (`DECISIONS.md` 2026-12-06).
- Candidates for later are in `SOMEDAY.md`.

## Numbers at the last full runs

Pull request 41 (2026-12-09): `just merge` at `5b8342d9`, with the whole suites in the suites VM. Three steps
failed on one timeout each under parallel load, and each program or test passed alone: `v82_q2_locate_modes`,
the community program `Demo_05_moving_over_fullscreen_animated_background.bas` and `unit_tests::a_timeout`.

| Run | Result |
|---|---|
| Tests (nextest), fmt, clippy, doc | 1100 pass (189 skipped), clean |
| CLI tests that build | 165 pass, 1 timeout that passes alone (in the VM, 1188 s); `format-rewrites` (1 test, on the host) 780 s |
| Full corpus | 520 pass, 7 known failures, none failing |
| `slice.list` judged from it / without folding | 500 of 500 / 500 of 500 |
| Full upstream | 401 pass, 3 known failures (`const/math_funcs` D-031, `noprompt-continue-fatal` D-052, `http/read_example`); `pass.list` 401 of 401 |
| Full verification | 4603 pass, 57 known failures, none failing; `pass.list` 4593 of 4593 |
| qbasic / differential / call-site check | 143 of 143 / 65 of 65 / 2650 of 2650 equal |
| Format corpus / language reference's examples | 1344 of 1344 / 344 of 344 |
| Community programs | 4143 checked, 3224 pass (pass list 3225); 1 regression, a timeout that passes alone |
| Built-ins, coverage of Civil War Strategy's scripts, sandbox | pass (375 of 390 built-ins run); 10 of 10; 23 of 23 |
| Linux: tier 1 / corpus / upstream / verification | 1103 pass (160 ignored) / 495 pass, 12 known, 20 skipped / 401 pass, 3 known / 4566 pass, 70 known, 24 skipped |

## Known bugs

None.

### Not being fixed

The user decided not to fix these (`DECISIONS-SMALL.md`): the first three on 2026-12-08, each staying on
`tests\verification\known.list`, and the last on 2026-12-13. The reasons are from Claude's evaluations,
which the user took.

- `STATIC a(5, 5)` in a SUB beside a shared array `a` of one dimension compiles; QB64pe rejects it
  (`verification\v66_c22`). *Why not:* no program that QB64pe compiles is affected, and the local array
  hiding the shared one is a sensible meaning.
- `$COLOR:0` and then `SUB Red`: "name already in use" is reported in `internal\support\color\color0.bi`, not at
  `SUB Red` as QB64pe does (`verification\v45_x48`). *Why not:* the program is rejected with the right message
  either way, and the message names `Red`. It is 1 of the 18 rows the change `pin-rejection-line` looked at.
- A record variable and a dotted procedure name that starts with the record's name (`verification\v83`, found
  2026-12-04):
  - A main-module record `Words` with a field `Tidy` beside `FUNCTION Words.Tidy` compiles. QB64pe rejects it
    with "Unregistered SUB/FUNCTION encountered" (`v83_c1`).
  - A call of `SUB Words.Pad` beside a record `Words` compiles. QB64pe rejects it with "Syntax error" (`v83_c2`).

  *Why not:* no program that QB64pe compiles is affected, and QB64pe's two messages do not name a rule to
  copy. Look again if modules give such a dotted name a second meaning.
- `PAINT` with a tile on a 32-bit image writes each pixel's tile index (0 to 15) as one byte into pixels of 4
  bytes, so it fills the wrong bytes of the wrong pixels, as QB64pe does (`sub_paint`, `drawing.cpp`).
  `tests\libqb\whole\drawing.h` records its mode 32 tile scenes from `qb64pe.exe`. *Why not:* the writes
  stay inside the image and repeat every run, so no working program relies on it, and a fix would need a
  run-time switch in libqb or would change old programs' output.
