# Status and next steps

Updated 2026-12-09, on branch `modules`.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 40 (`1930e1df`, branch `after-pr-30`) is the last merge into `main`, released as 0.5.0 (tag
`v0.5.0`): editions, macOS on Apple silicon, the cookbook and the tutorial, and the first language extension,
`ENUM`. Branch `modules` follows it and brings release 0.6.0: modules behind the `MODULES` extension, lists and
maps behind `COLLECTIONS`, calls of a SUB with parentheses behind `CALLPARENS`, which the edition `next` turns
on, and Unicode strings with the standard module `Text`. No milestone is open.

## Waiting on the user

A question left open is put again at the next merge into `main`.

Nothing. The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **Review QB64pe's new commits at the next merge** (`AGENTS.md` working rule 7). Last reviewed: `80161e090`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **Unicode strings, stage 1: the OpenSpec change `utf8-strings`** (`studies\62` §7) is built: UTF-8
  strings, `FOR EACH` over a string, the standard module `Text` and two lints. Its specs are synced into
  `openspec\specs\`; it waits for the user's review, then it is archived.
- **libqb as this project's code: the OpenSpec change `own-libqb`** (option C, `DECISIONS.md` 2026-12-09).
  libqb is edited directly; the edit files and `copy_libqb.py` are gone; a program's pass key takes the
  compiled libqb it links; `tools\libqb\same.py` says whether a libqb step is a pure move. Built but for one
  `verification` run in the suites VM; then it is archived. The cleanup that follows is in `TODO.md`.
- **Unicode strings, stages 2 and 3: the OpenSpec change `utf8-screen`**, the text screen and a graphics
  screen in one change (`DECISIONS.md` 2026-12-09). A second change follows for the keyboard, a Windows
  console's code page and UTF-8 strings in the `next` edition, with the edition last.
- **The guide's topic guides** (`studies\59` §9) come after the cookbook and the tutorial. Six of them are
  proposed as the OpenSpec change `guide-topics`, written for the `next` edition, not built. Its programs
  call a SUB as `Show(3, 4)`, which compiles in `next` since the OpenSpec change `call-parens` (the extension
  `CALLPARENS`, built 2026-12-08). The step `format-rewrites` now also checks the rewrite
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

- `verification\v32_d33_free_zero_size` frees a block twice, as libqb does, so whether it crashes depends on
  the heap. Whether to fix it is not decided.

### Not being fixed

The user decided on 2026-12-08 not to fix these (`DECISIONS-SMALL.md`). Each stays on
`tests\verification\known.list`. The reasons are from Claude's evaluation of that day, which the user took.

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
