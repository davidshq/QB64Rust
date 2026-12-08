# Status and next steps

Updated 2026-12-06, on branch `modules`.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 40 (`1930e1df`, branch `after-pr-30`) is the last merge into `main`, released as 0.5.0 (tag
`v0.5.0`): editions, macOS on Apple silicon, the cookbook and the tutorial, and the first language extension,
`ENUM`. Branch `modules` follows it with modules behind the `MODULES` extension. No milestone is open.

## Waiting on the user

A question left open is put again at the next merge into `main`.

Nothing. The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **Review QB64pe's new commits at the next merge** (`CLAUDE.md` working rule 7). Last reviewed: `c2bf9d357`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **The guide** (`studies\59`): the cookbook is built (OpenSpec change `guide-cookbook`, archived 2026-12-03).
  The website builds it on its branch `guide-cookbook`, committed but not merged into the website's `main`. The
  tutorial is built (OpenSpec change `guide-tutorial`, archived 2026-12-03): 10 chapters to a maze game. The
  website shows its picture on its branch `guide-tutorial`, also committed but not merged. Topic guides come after.
- **Editions** (OpenSpec change `edition-next`, built, archived 2026-12-05): `edition = "next"` in `qb64rust.toml` is the
  modern language, and a new project gets it. Its integration test in VS Code runs in `vscode-extension.yml`. The
  first frozen edition waits on the user's decision.
- **macOS** (OpenSpec change `m8-macos`, archived 2026-12-06): built on GitHub's `macos-15` runner, and the three
  suites pass there. The check on a Mac on Apple silicon waits in `TODO-HUMAN.md`
  for a person who has one; the change does not wait for it.
- **Modules** (`studies\62`, its ten questions answered 2026-12-06): built as the OpenSpec change `modules`, archived
  2026-12-06. The bug `v83_c4` is fixed.
- **Lists and maps** (`studies\62` §5.3, §7 step 2): built as the OpenSpec change `lists-and-maps`, not yet
  archived. **Unicode strings, stage 1, come next**, as an OpenSpec change; stages 2 and 3 after it.
- **Dependencies per project** (`studies\50` §6.4 step 1): a `[dependencies]` table in `qb64rust.toml`, a lock
  file and `qb64rust fetch`, as an OpenSpec change after modules (`DECISIONS.md` 2026-12-06).
- Candidates for later are in `SOMEDAY.md`.

## Flaky tests

Run a failing test again alone before treating it as real. None of these is the compiler's.

- A CLI test in the suites VM: one failed at each of three merges, a different one each time.
- A debugger CLI test: `lldb-server` loses the connection after a single step in about one session in seventy.
- `s75_sound_wait` crashed once under load.
- `screen/g12_game.files` can time out late in a long run at `--jobs 8`, in its `SHELL "copy …"`.
- `tools\wasm\browser.mjs` once took over ten minutes to exit after it finished (2026-11-28).
- `verification\v32_d33_free_zero_size` frees a block twice, as libqb does; whether it crashes depends on the heap.
- `verification\v39_a_handles`, `v39_b_new_mem` and `v46_a_play_v0` depend on the sound device; they are on
  `known.list` as `varies`.
- `verification\v49_d_clipboard` and other clipboard programs fail when Windows holds the clipboard open; they run
  only in the suites VM and CI.
- On macOS, `verification\v42_a_timer` sometimes counts one tick more, as QB64pe's macOS build does, and
  `s74_sound_queue` depends on the sound device. Both are listed as `varies`, in `known.macos.list` and in
  the Linux list that macOS also reads.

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

- `STATIC a(5, 5)` in a SUB beside a shared array `a` of one dimension compiles; QB64pe rejects it
  (`verification\v66_c22`).
- `$COLOR:0` and then `SUB Red`: "name already in use" is reported in `internal\support\color\color0.bi`, not at
  `SUB Red` as QB64pe does (`verification\v45_x48`).
- A record variable and a dotted procedure name that starts with the record's name (`verification\v83`, found
  2026-12-04):
  - A main-module record `Words` with a field `Tidy` beside `FUNCTION Words.Tidy` compiles. QB64pe rejects it
    with "Unregistered SUB/FUNCTION encountered" (`v83_c1`).
  - A call of `SUB Words.Pad` beside a record `Words` compiles. QB64pe rejects it with "Syntax error" (`v83_c2`).
- `TYPE Words.Rec` is reported as "not supported yet". QB64pe rejects it with "Expected TYPE typename"
  (`v83_b3`).
- On the wasm target, which is 32-bit, `_SIZE_OF_OFFSET` is 8 and `_OFFSET_MIN`, `_OFFSET_MAX`, `_UOFFSET_MIN`
  and `_UOFFSET_MAX` have 64-bit values and types (found 2026-12-04). QB64pe's `beforefirstline.bi` gives 4 and
  32-bit `LONG` values under `$IF 32BIT`. The table keeps the Windows 64-bit branch, as `_STR_NAT_EOL` did until
  it was fixed for Linux and macOS (`crates\sema\src\check\auto.rs`, `auto_value`).
- In a one-line `IF`, a `DIM` or `REDIM` with an `AS` clause before `ELSE` is refused: `IF x THEN REDIM
  a(0) AS LONG ELSE y = 2` gives "not supported yet: operator `=`" at the `=` after `ELSE` (found
  2026-12-07, also in the build of 2026-12-06). QB64pe compiles it (`verification\v85_d6` in its first form).
