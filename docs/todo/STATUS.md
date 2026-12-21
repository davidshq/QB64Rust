# Status and next steps

Updated 2026-12-20, at the merge of release 0.9.0.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 44 (`505ea5cf`, branch `declare-with-value`) is the last release merged into `main`, as 0.8.0
(tag `v0.8.0`, 2026-12-16): five language extensions that the edition `next` turns on, `DIMINIT`
(`DIM n AS LONG = 5`, a `FOR` counter declared in its loop), `OPASSIGN` (`+=`, `-=`, `*=`), `INTERPOLATION`
(`$"{n} items"`), `RETURNVALUE` (`RETURN value`, several results, `GOSUB` off) and `PARAMS` (copied arguments,
`BYREF`), and two libqb overrun fixes (D-102, D-103). The GitHub release has its six files, and the website was
published at the tag. No milestone is open.

The branch `merge-pass-cache` is being merged as 0.9.0 (`CHANGELOG.md`): shared records (`REF TYPE`, `NEW`,
`NOTHING`), the edition `next` refusing older forms and unused labels, `qb64rust --sanitize address`, fixes
for list and map items removed while in use, the pass cache in `just merge`, and the merge on GitHub's runners.

## Waiting on the user

A question left open is put again at the next merge into `main`.

- `studies\63` §6: which of the other features that would simplify Civil War Strategy to build, and in which
  order (2026-12-12). Rows 1, 2, 3 and 5 are built, and of row 4 the several results and `BYREF`; its
  default parameters are not.
- `studies\71` §9: four questions on databases (2026-12-20): the order (SQLite first, the others on request),
  PDS's ISAM left out, SQLite's own module before a shared interface, and C code in `[dependencies]`.
- `studies\72` §10: six questions on an IDE of our own (2026-12-20): whether to have one beside the VS Code
  extension, which way to build it (the panel: native Rust on gpui first, a Tauri shell with a web user interface second), whether to build the
  prototype now, where it lives, which system first, and what happens to the branch `editor-side-panel`.

The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **The rulings on the specification of `next` are to be built** (`studies\67` §7, `studies\69` §4; `DECISIONS.md`
  2026-12-18). All of Q1 to Q38 are ruled. The compile errors of Q12, Q14, Q27, Q29, Q30 and Q38 are built (spec
  `compiler/editions`, "Forms the next edition leaves out"). Next are the forms to allow: Q16, Q19, Q20, Q22 and Q31.
  `docs\specification\` holds all 14 chapters, the grammar and the appendixes. An open rule describes what the
  compiler does today. Conformance programs (`studies\67` §8 step 5) wait for the user's word.
- **Shared records (`REF TYPE`) are built**: the extension `REFTYPES` of the edition `next`, archived OpenSpec
  change `ref-type`. Its large run is the next merge's.
- **The next merge into `main` is run as `just merge --force`** (archived OpenSpec change `merge-pass-cache`,
  task 5.1). The pass cache is empty, so it takes about as long as a plain merge, fills the cache and sets the first
  date of an uncached run. The merge after it is the first to use the cache: record its times of
  `verification-whole` and `linux-verification`, and how many programs were not run (task 5.2).
- **That merge runs on GitHub's runners** (OpenSpec change `merge-on-github`, task 6.1; user, 2026-12-20).
  Until `merge.yml` is on `main`, `rust.yml` calls it: `gh workflow run rust.yml --ref <branch> -f merge=true
  -f merge_force=true`. Record the GitHub run's time beside the local 3 h 10 min, and compare its failures with
  the last local merge. A program that fails only on GitHub is put to the user.
- **After that merge, check the precompiled header** (archived OpenSpec change `qbx-precompiled-header`, task
  4.1). The merge is its first run with Linux's g++, macOS's clang and the `--debug` builds of `cli`. Then count
  the folders under `qbx-pch` in the folders of objects; a limit on them is added only if they pile up (its
  design D5).
- **Review QB64pe's new commits at the next merge** (`AGENTS.md` working rule 7). Last reviewed: `a33d8e464`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **libqb's tests**: unit tests where `tests\libqb\coverage.md` shows gaps, then sanitizers and fuzzing, as
  changes of their own. The libqb cleanup is in `TODO.md`, and its rules in `docs\LIBQB.md`.
- **libqb's `static` working variables are plain locals** (archived OpenSpec change `libqb-static-locals`,
  and `DECISIONS.md` 2026-12-19 for the files that had no unit tests). The `check` step `libqb-uninitialized`
  keeps libqb free of reads before a set. The whole-suite run of both, with the loopback network tests, is the
  next merge into `main`. Next: the `goto`s and the shared globals (`TODO.md`).
- **The window tests of libqb in the VM.** `tests\libqb\whole\icon_window` and `hardware_rendering_window`
  pass on the host but stop with "Failed to initialize window" in the suites VM, on the hidden desktop of
  `press_any_key.py`, where the runner's screen programs open their windows. Found by the 0.7.0 merge. `hardware_drawing` and
  `libqb_end_window` open a window too and have not run there yet.
- **The step `sanitize` has not passed whole yet** (`DECISIONS.md` 2026-12-20). Its first run in the VM passed 95
  of 96 programs with no report. `v98_d1_ways_out` timed out, and passed on the host once the runner left libqb's
  log off. The next `check full` or merge runs the step again.
- **Timeouts in the VM during a merge.** `libqb-unit` (120 s for a build) times out on programs that take seconds
  alone. A different set each run. The merge runs its steps one at a time, so no other step of it causes this. The
  likely cause was Microsoft Defender's scanning in the VM, which skips our folders since 2026-12-16 (`studies\66`
  §5.2): see at the next merge whether they end. `community` checks such a program again alone.
- **The website's branch `earlier-docs`**, which keeps a copy of the documentation of release 0.5.0
  (`DECISIONS.md` 2026-12-08), is pushed but not merged into the website's `main`.
- **The tutorial and the cookbook are rewritten for `next`** where that fits, as a change after `guide-topics`
  (user, 2026-12-08).
- **Dependencies per project** (`studies\50` §6.4 step 1): a `[dependencies]` table in `qb64rust.toml`, a lock
  file and `qb64rust fetch`, as an OpenSpec change after modules (`DECISIONS.md` 2026-12-06).
- Candidates for later are in `SOMEDAY.md`.

## Numbers at the last full runs

Pull request 44 (2026-12-16): `just merge` at `b095cdd2`, with the whole suites in the suites VM, 2 h 56 min.
45 steps passed and `v37-libs` stood. `sandbox` failed on `mousemove_readback`, which read 0, 0 after
`_MOUSEMOVE` in a graphics screen; it passed alone, and `just merge` again ran only `sandbox`, which passed: 27 of 27. Programs that
failed under load and passed alone: `v42_a_timer` (verification) and `k07_inkey_modifiers` (Linux corpus).
The fix to the community check after `b095cdd2` was not run in a merge (user, 2026-12-16; `DECISIONS-SMALL.md`).

| Run | Result |
|---|---|
| Tests (nextest), fmt, clippy, doc | 1174 pass (204 skipped), clean |
| CLI tests that build | 179 pass (in the VM, 469 s); `format-rewrites` (1 test, on the host) 958 s |
| Full corpus | 520 pass, 7 known failures, none failing |
| `slice.list` judged from it / without folding | 500 of 500 / 500 of 500 |
| Full upstream | 401 pass, 3 known failures; `pass.list` 401 of 401 |
| Full verification | 4694 pass, 54 known failures, none failing; `pass.list` 4683 of 4683 (42 min in the VM) |
| qbasic / differential / call-site check | 143 of 143 / 65 of 65 / 2650 of 2650 equal |
| Format corpus / language reference's examples | 1344 of 1344 / 348 of 348 |
| Community programs | 4143 checked, 3225 pass (pass list 3225), no regressions (27 min) |
| Built-ins, sandbox | 376 of 390 built-ins run; sandbox 27 of 27 in the second run |
| Linux: corpus / upstream / verification | 495 pass, 12 known, 20 skipped / 401 pass, 3 known / 4645 pass, 70 known, 33 skipped |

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
