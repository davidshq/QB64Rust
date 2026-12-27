# Status and next steps

Updated 2026-12-26, after release 0.11.0.

This file holds the current state only. When a step is done, delete its line; its record is the change, the
commit and `DECISIONS.md`. Only "Waiting on the user" asks the user anything.

## Where we are

Pull request 48 (`6ca44375`, branch `fixing-things`) is the last release merged into `main`, as 0.11.0
(tag `v0.11.0`, 2026-12-26; `CHANGELOG.md`): the `TRY` block, `next` without `ON ERROR` and `RESUME`, the lint
`gosub-no-return`, QB64pe's later fixes, smaller programs, and fixes for conventional memory and for files on Linux.
The GitHub release has its six files, and the website shows it. No milestone is open.

The branch in progress is `fix-more-things`.

## Waiting on the user

A question left open is put again at the next merge into `main`.

- `studies\63` §6: which of the other features that would simplify Civil War Strategy to build, and in which
  order (2026-12-12). Rows 1, 2, 3 and 5 are built, and of row 4 the several results and `BYREF`; its
  default parameters are not.
- `studies\71` §9: four questions on databases (2026-12-20): the order (SQLite first, the others on request),
  PDS's ISAM left out, SQLite's own module before a shared interface, and C code in `[dependencies]`.
- `studies\74` §9: four questions on an MCP server, `qb64rust mcp` (2026-12-21): whether and when to build it,
  whether it may send the reference's pages from inside the binary (the ruling of 2026-12-01 says "there is no
  offline help"), `run` in the first step and `screen` in the second, and whether to tell grymmjack.

The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **`FINALLY` in the `TRY` block, and no "Continue?" in `next`**, as one OpenSpec change after 0.11.0 (`studies\77` §3 and §5;
  user, 2026-12-26).
- **Smaller programs: C++ streams and the name demangler are out of libqb** (OpenSpec change
  `libqb-without-streams`, released in 0.11.0). `studies\78` §9 has three open questions.
- **The text of `--list-extensions` for `TRYCATCH` is too narrow**, and so is its row in
  `docs\reference\chapters\extensions.md`: both name only the errors of files and devices and the program's own.
  `CATCH` takes every error that `ON ERROR` traps.
- **The rulings on the specification of `next` are to be built** (`studies\67` §7, `studies\69` §4; `DECISIONS.md`
  2026-12-18). All of Q1 to Q38 are ruled. The compile errors of Q12, Q14, Q27, Q29, Q30 and Q38 are built (spec
  `compiler/editions`, "Forms the next edition leaves out"), and so are the forms it allows of Q16, Q19, Q20, Q22
  and Q31 ("Forms only the next edition allows"). The rulings left change what programs do or need a design.
  `docs\specification\` holds all 14 chapters, the grammar and the appendixes. An open rule describes what the
  compiler does today. Conformance programs (`studies\67` §8 step 5) wait for the user's word.
- **No merge has used the pass cache yet** (archived OpenSpec change `merge-pass-cache`, task 5.2). The runs of
  2026-12-23 and 2026-12-26 saved their caches on GitHub under their own branches. GitHub lets a run read only the
  caches of its own branch and of `main`, so the first merge run of a new branch finds none and runs every program.
  Whether the cache should be saved for `main` is open. At the first merge that uses it, record the times of
  `verification-whole` and `linux-verification`, and how many programs were not run.
- **No merge run on GitHub's runners has passed yet** (OpenSpec change `merge-on-github`, task 6.1). The run for
  0.11.0 failed 4 steps on 9 programs whose recorded output was older than a change made on purpose. The recordings
  are corrected, and the 9 programs pass by them alone; the next merge run tries them all.
- **The precompiled headers have no size limit** (user, 2026-12-27). They took about 1.5 GB on that day; look
  again when they pass about 3 GB (`libqb\build\*\internal\c\qbx-pch`).
- **Review QB64pe's new commits at the next merge** (`AGENTS.md` working rule 7). Last reviewed: `a5007adca`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **Timeouts in the VM during a merge.** `libqb-unit` (120 s for a build) times out on programs that take seconds
  alone. A different set each run. The merge runs its steps one at a time, so no other step of it causes this. The
  likely cause was Microsoft Defender's scanning in the VM, which skips our folders since 2026-12-16 (`studies\66`
  §5.2): see at the next merge run in the VM whether they end. `community` checks such a program again alone.
- **The website's branch `earlier-docs`**, which keeps a copy of the documentation of release 0.5.0
  (`DECISIONS.md` 2026-12-08), is pushed but not merged into the website's `main`.
- **The tutorial and the cookbook are rewritten for `next`** where that fits, as a change after `guide-topics`
  (user, 2026-12-08).
- **Dependencies per project are built** (`studies\50` §6.4 step 1): the `[dependencies]` table, `qb64rust.lock`
  and `qb64rust fetch`, OpenSpec change `project-dependencies` (archived 2026-12-21). The steps after it:
  the editor's part (`studies\50` §6.4 step 2: completion, hover
  and an "add library" command), and a dependency's C or C++ part (the change's design, "Non-Goals").
- Candidates for later are in `SOMEDAY.md`.

## Numbers at the last full runs

Pull request 48 (2026-12-26): `check merge` at `cf7a748f` on GitHub's runners (run 52038190501), 1 h 23 min, with
no pass cache: the writers 7 min, then Windows 1 h 16 min and Linux 20 min side by side. On Windows 45 steps passed
and 2 failed (`verification-whole`, `verification-list`), on Linux 3 passed and 2 failed (`linux-corpus`,
`linux-verification`). All were recordings older than D-121, D-123, D-130 or D-132, corrected after that run. The
user merged and released with it (`DECISIONS-SMALL.md` 2026-12-26). One program failed under load and passed alone:
`v29_a_sound_queue` (verification).

| Run | Result |
|---|---|
| Tests (nextest), fmt, clippy, doc | 1340 pass (216 skipped), clean |
| CLI tests that build | 212 pass (290 s); `format-rewrites` (1 test) 527 s |
| Full corpus | 521 pass, 7 known failures, none failing |
| `slice.list` judged from it / without folding | 501 of 501 / 501 of 501 |
| Full upstream | 401 pass, 3 known failures; `pass.list` 401 of 401 |
| Full verification | 4733 pass, 54 known failures, 3 failing; `pass.list` 4722 of 4725 (10 min) |
| qbasic / differential / call-site check | 143 of 143 / 65 of 65 / 2650 of 2650 equal |
| Format corpus / language reference's examples | 1344 of 1344 / 348 of 348 |
| Community programs | 5049 checked, 3736 pass (pass list 3684), no regressions (5 min) |
| Built-ins, sandbox, libqb's unit tests | 376 of 390 built-ins run; sandbox 30 of 30; libqb 54 of 54 |
| `sanitize` / `wasm-slice` | 105 programs, no report / 36 of 36 |
| Linux: tests / corpus / upstream / verification | 1320 pass / 496 pass, 1 failing, 10 known, 21 skipped / 401 pass, 3 known / 4682 pass, 5 failing, 69 known, 34 skipped |

## Known bugs

- **No program builds on Windows when the path of the C++ toolchain holds a `$`, a `&` or a letter outside the
  Windows code page**, such as `C:\Users\Tom & Ann` (measured 2026-12-22 with the toolchain there: "is not
  recognized as an internal or external command"). libqb's copy in such a path was not tried. A space in either
  path works, and so does any character in the program's own folder (OpenSpec change `build-path-spaces`).
- **A program with a `DECLARE LIBRARY` library file does not link when the file's path holds a `&` or a letter
  outside the Windows code page** (measured 2026-12-22 with a `.a` file in folders named `a&b` and `日`). A `$` is
  refused with a message. Not tested: a shared library on Linux in a folder with a space, whose
  `-Wl,-rpath <folder>` has no quotes (`crates\driver\src\library.rs`).
- **The latest QB64pe compiles only with `--qb64pe-root <its folder>`** (measured 2026-12-24 with `a5007adca`).
  Without it, lines 35 and 52 of its `source\utilities\file.bas` give "LIBRARY not found", also when the build is
  started in its folder. They name headers from QB64pe's own folder (`source/utilities/filetime/filetime`), and we
  look in the QB64pe folder we find by default, not in the one being compiled. QB64pe 4.7.0 has no such lines.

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
