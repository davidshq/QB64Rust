# Status and next steps

Updated 2026-12-10, on branch `utf8-strings`.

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

- `studies\63` §6: which of the features that would simplify Civil War Strategy to build, and in which order,
  and whether to write a study of the typed index (2026-12-12).

The questions of `studies\50`, `52`, `53` and `62` were answered on 2026-12-06 (`DECISIONS.md`).

## Next

- **Review QB64pe's new commits at the next merge** (`AGENTS.md` working rule 7). Last reviewed: `80161e090`
  (`docs\todo\UPSTREAM-REVIEW.md`).
- **A program without a window links no window code: the OpenSpec change `console-without-window`**,
  archived 2026-12-12 with one task open: the next `just merge` builds every console-only program against
  the new link (task 5.2). Verify there: no program fails that passed before.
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
- **`libqb.cpp` is one object for every program: the OpenSpec change `libqb-flags-out`**, archived
  2026-12-13 with one task open: the next `just merge` runs the suites in the VM (task 5.3), which includes
  the icon, printer, screen image, `SUB _GL` and screen programs of steps 2 to 4. Verify there: no program
  fails that passed before.
- **libqb's objects are built in `libqb\build\`: the OpenSpec change `libqb-build-folder`**, archived
  2026-12-13. One folder per
  way of building (platform, the driver's flags, toolchain), so nothing is written among the sources. The
  wasm and coverage builds no longer copy libqb's sources. The release's `just merge` is its large run.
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

- `PRINT` onto an image smaller than one character, such as `_NEWIMAGE(4, 4, 32)` made `_DEST`, crashes the
  program now and then: about 1 run in 6, with a segmentation fault, or with heap corruption (0xC0000374) and
  others. QB64pe 4.7.0 does the same: built with `qb64pe.exe`, a program of this kind crashed in 6 of 10 runs. It
  is in libqb, so both compilers share it. Found on 2026-12-11 while writing `tests\reference\examples\_blend_2`; not
  yet looked into.
- `_RED`, `_GREEN` and `_BLUE` of a color above 255 on a text image, screen page 0 included, read past the
  image's palette of 256 entries: a text image's mask is 65535, but its palette has 256 colors. QB64pe 4.7.0
  does the same, since the code is libqb's: built with `qb64pe.exe`, `_RED(65535, img)` on a `_NEWIMAGE(8, 8, 0)`
  crashed, and `_GREEN(65535, 0)` and `_BLUE(65535, 0)` gave 32 and 78. Found on 2026-12-12 while writing
  `tests\libqb\whole\colors`, which does not ask these; not yet looked into.
- `PAINT` with a tile string of more than 64 bytes writes past the tile's array: `sub_paint` (`drawing.cpp`)
  copies the tile into `static uint8 tile[8][64]` without checking its length. A 65-byte tile in `SCREEN 2`
  crashed `qb64pe.exe` (2026-12-12). Found while writing `tests\libqb\whole\drawing`, which does not ask it.
- `INPUT` of an `&H`, `&O` or `&B` number into an `_INTEGER64` compares it with `max`, a local that only the
  branch for 32 bits and less sets (`qbs_input`, `input.cpp`). So the limit is whatever the stack held:
  `qb64pe.exe` accepted up to 44 bits, QB64Rust up to `&HF`, and the digits after it are refused as typed.
  Found on 2026-12-12 while writing `tests\libqb\whole\input`, which does not ask it.
- File `GET` of a variable-length string from a `RANDOM` record reads up to 2 bytes (8 for a string over
  32767 bytes) past the record: `sub_get2` (`file-get-put.cpp`) checks the room left with the static `x2`,
  which is never set, instead of `x`. The extra bytes come from past the record's buffer and vary between runs.
  Found on 2026-12-12 while writing `tests\libqb\whole\file_get_put`, which checks only the bytes in the record.
- `NPO2_texture_generate` (`libqb.cpp`, the window build) writes one pixel past its buffer for an image whose
  width is a power of two and whose height is not, such as 4 by 3, when the buffer is exactly the size of the
  result. It repeats the bottom row with one pixel more, for a right-hand column the image does not have.
  QB64pe's code is the same. It runs only when the graphics driver refuses a texture of that size. Found on
  2026-12-12 while writing `tests\libqb\whole\hardware_rendering`, which grows the buffer first.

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
