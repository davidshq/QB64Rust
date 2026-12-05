# Status and next steps

Updated 2026-11-30, on branch `after-pr-30`.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 33 (`c93c492f`) is the last merge into `main`. Branch `after-pr-29` follows it with the change
`project-init` (built, not archived), the lints `never-set` and `single-fraction`, key presses and sound on a wasm
page, and a window of the screen's size at any display scale on Windows (D-079). Branch `after-pr-30`, started
from the same commit, holds the change `extensions-switch-enum` (built and archived): the first language
extension, `ENUM` as a checked type, behind the `$EXTENSIONS` line and the `[extensions]` table. No milestone is
open.

## Waiting on the user

A question left open is put again at the next merge into `main`.

1. **Libraries per project** (`studies\50` §7): whether dependencies in `qb64rust.toml` are the next change for
   libraries, and how a library is named.
2. **A standard library** (`studies\52` §4): whether to have one, in which form, and whether others' code may be
   shipped or fetched.
3. **Libraries of other languages** (`studies\53` §8): whether a program may need a Python folder beside it,
   whether to build the Python probe, and whether stronger C interop comes first.
4. **Modules, Unicode strings and collections** (`studies\62` §10): ten questions on one design for the three.
   Its §8 says what the design suggests for questions 1 to 3 above.

## Next

- **Review QB64pe's new commits at the next merge** (`CLAUDE.md` working rule 7). Last reviewed: `35f943174`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **The guide** (`studies\59`): the cookbook is built (OpenSpec change `guide-cookbook`, archived 2026-12-03).
  The website builds it on its branch `guide-cookbook`, which waits for the user's commit. The tutorial is built
  (OpenSpec change `guide-tutorial`, archived 2026-12-03): 10 chapters to a maze game. The website shows its picture on
  its branch `guide-tutorial`, which waits for the user's commit. Topic guides come after.
- **Editions** (OpenSpec change `edition-next`, built, archived 2026-12-05): `edition = "next"` in `qb64rust.toml` is the
  modern language, and a new project gets it. Its integration test in VS Code runs in `vscode-extension.yml`. The
  first frozen edition waits on the user's decision.
- **macOS** (OpenSpec change `m8-macos`): built on GitHub's `macos-15` runner, and the three suites pass there.
  Left: the closing runs (task 10.2). The check on a Mac on Apple silicon waits in `TODO-HUMAN.md` for a person
  who has one; the change does not wait for it.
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
  - In a SUB with a local record `Words` that has a field `Tidy`, `Words.Tidy` calls `FUNCTION Words.Tidy`.
    QB64pe reads the field (`v83_c4`). This one gives a wrong value.
  - A main-module record `Words` with a field `Tidy` beside `FUNCTION Words.Tidy` compiles. QB64pe rejects it
    with "Unregistered SUB/FUNCTION encountered" (`v83_c1`).
  - A call of `SUB Words.Pad` beside a record `Words` compiles. QB64pe rejects it with "Syntax error" (`v83_c2`).
- `TYPE Words.Rec` is reported as "not supported yet". QB64pe rejects it with "Expected TYPE typename"
  (`v83_b3`).
- On the wasm target, which is 32-bit, `_SIZE_OF_OFFSET` is 8 and `_OFFSET_MIN`, `_OFFSET_MAX`, `_UOFFSET_MIN`
  and `_UOFFSET_MAX` have 64-bit values and types (found 2026-12-04). QB64pe's `beforefirstline.bi` gives 4 and
  32-bit `LONG` values under `$IF 32BIT`. The table keeps the Windows 64-bit branch, as `_STR_NAT_EOL` did until
  it was fixed for Linux and macOS (`crates\sema\src\check\auto.rs`, `auto_value`).
