# Status and next steps

Updated 2026-12-09, on branch `modules`.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 40 (`1930e1df`, branch `after-pr-30`) is the last merge into `main`, released as 0.5.0 (tag
`v0.5.0`): editions, macOS on Apple silicon, the cookbook and the tutorial, and the first language extension,
`ENUM`. Branch `modules` follows it and brings release 0.6.0: modules behind the `MODULES` extension, lists and
maps behind `COLLECTIONS`, and calls of a SUB with parentheses behind `CALLPARENS`, which the edition `next` turns
on. No milestone is open.

## Waiting on the user

A question left open is put again at the next merge into `main`.

Nothing. The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **Review QB64pe's new commits at the next merge** (`CLAUDE.md` working rule 7). Last reviewed: `80161e090`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **Unicode strings, stage 1, come next** (`studies\62` §7), as an OpenSpec change; stages 2 and 3 after it.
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

## Flaky tests

Run a failing test again alone before treating it as real. None of these is the compiler's.

- A CLI test in the suites VM: one failed at each of three merges, a different one each time.
- A debugger CLI test: `lldb-server` loses the connection after a single step in about one session in seventy.
- `tools\wasm\browser.mjs` once took over ten minutes to exit after it finished (2026-11-28).
- `verification\v32_d33_free_zero_size` frees a block twice, as libqb does; whether it crashes depends on the heap.

## Numbers at the last full runs

Pull request 30 (2026-11-14): `just merge` at `02d38879`, with the whole suites in the suites VM.

| Run | Result |
|---|---|
| Tests (nextest), fmt, clippy, doc | 837 pass (156 skipped), clean |
| CLI tests that build | 134 pass, none failing (in the VM, 641 s); `format-rewrites` (1 test, on the host) 303 s |
| Full corpus | 518 pass, 7 known failures, none failing |
| `slice.list` judged from it / without folding | 498 of 498 / 498 of 498 |
| Full upstream | 401 pass, 3 known failures (`const/math_funcs` D-031, `noprompt-continue-fatal` D-052, `http/read_example`); `pass.list` 401 of 401 |
| Full verification | 4393 pass, 72 known failures, none failing; `pass.list` 4384 of 4384 |
| qbasic / differential / call-site check | 143 of 143 / 65 of 65 / 2650 of 2650 equal |
| Format corpus / language reference's examples | 1344 of 1344 / 333 of 333 |
| Community programs | 3977 checked, 3019 pass (3018 on the list, 1 new pass); 0 regressions |
| Built-ins, coverage of Civil War Strategy's scripts, sandbox | pass (375 of 390 built-ins run); 10 of 10; 14 of 14 |
| Linux: tier 1 / corpus / upstream / verification | 845 pass (129 ignored) / 493 pass, 12 known, 20 skipped / 401 pass, 3 known / 4359 pass, 86 known, 20 skipped |

## Known bugs

None that is to be fixed.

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
