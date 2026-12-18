# Status and next steps

Updated 2026-12-16, after release 0.8.0.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 44 (`505ea5cf`, branch `declare-with-value`) is the last release merged into `main`, as 0.8.0
(tag `v0.8.0`, 2026-12-16): five language extensions that the edition `next` turns on, `DIMINIT`
(`DIM n AS LONG = 5`, a `FOR` counter declared in its loop), `OPASSIGN` (`+=`, `-=`, `*=`), `INTERPOLATION`
(`$"{n} items"`), `RETURNVALUE` (`RETURN value`, several results, `GOSUB` off) and `PARAMS` (copied arguments,
`BYREF`), and two libqb overrun fixes (D-102, D-103). The GitHub release has its six files, and the website was
published at the tag. No milestone is open.

## Waiting on the user

A question left open is put again at the next merge into `main`.

- `studies\63` §6: which of the other features that would simplify Civil War Strategy to build, and in which
  order (2026-12-12). Rows 1, 2, 3 and 5 are built, and of row 4 the several results and `BYREF`; its
  default parameters are not.

The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **The language specification for `next`: the user reads it** (OpenSpec change `language-specification`,
  `studies\67`). `docs\specification\` holds three chapters (`01-notation.md`, `02-source-text.md`,
  `07-expressions.md`) and `grammar.md`, the grammar of the whole core language, which a test holds to the parser
  over 3,886 programs. The user then decides whether to write the other eleven chapters, whether to add
  conformance programs, and how to rule on the open questions Q1 to Q11 of `studies\67` §7.
- **`REF TYPE`, records shared by reference, for `next`** (`studies\65`; user, 2026-12-16): an OpenSpec change.
  Its first step is a prototype of counted references and the collector for circles.
- **The next merge into `main` is run as `just merge --force`** (archived OpenSpec change `merge-pass-cache`,
  task 5.1). The pass cache is empty, so it takes about as long as a plain merge, fills the cache and sets the first
  date of an uncached run. The merge after it is the first to use the cache: record its times of
  `verification-whole` and `linux-verification`, and how many programs were not run (task 5.2).
- **After that merge, check the precompiled header** (archived OpenSpec change `qbx-precompiled-header`, task
  4.1). The merge is its first run with Linux's g++, macOS's clang and the `--debug` builds of `cli`. Then count
  the folders under `qbx-pch` in the folders of objects; a limit on them is added only if they pile up (its
  design D5).
- **Review QB64pe's new commits at the next merge** (`AGENTS.md` working rule 7). Last reviewed: `9667a743b`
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
- **libqb's `static` working variables: the OpenSpec change `libqb-static-locals`**, archived
  2026-12-18. The 17 files with unit tests have plain locals, and the `check` step `libqb-uninitialized`
  keeps libqb free of reads before a set. Its whole-suite run is the next merge
  into `main`. The files without unit tests are the next change (`TODO.md`).
- **The window tests of libqb in the VM.** `tests\libqb\whole\icon_window` and `hardware_rendering_window`
  pass on the host but stop with "Failed to initialize window" in the suites VM, on the hidden desktop of
  `press_any_key.py`, where the runner's screen programs open their windows. Found by the 0.7.0 merge.
- **Timeouts in the VM during a merge.** `libqb-unit` (120 s for a build) times out on programs that take seconds
  alone. A different set each run. The merge runs its steps one at a time, so no other step of it causes this. The
  likely cause was Microsoft Defender's scanning in the VM, which skips our folders since 2026-12-16 (`studies\66`
  §5.2): see at the next merge whether they end. `community` checks such a program again alone.
- **The guide's topic guides** (`studies\59` §9): six are built by the OpenSpec change `guide-topics`, written
  for the `next` edition, in `docs\guide\topics\` with 24 programs and 5 transcripts, archived 2026-12-11.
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
