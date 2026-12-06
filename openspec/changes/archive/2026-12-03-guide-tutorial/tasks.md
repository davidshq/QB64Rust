# Tasks

Standing rules: CLAUDE.md. What this change does differently: every program is written for this tutorial, with no
QB64pe wiki text or code. A fact a chapter needs that the reference lacks goes into the reference's page first,
with its source. A term a chapter uses that `docs\reference\glossary.md` lacks goes into the glossary first.

The user chose the maze game on 2026-12-03 (design, decision 1).

The word-order check (task 1.1) refuses a chapter written before the chapters whose words it uses. So chapters 2
to 5 (tasks 3.1 and 3.2) were written before chapter 6, and the user's review (task 2.3) comes after chapter 6.

## 1. The tool

- [x] 1.1 `tools\reference\reference.py`, section "The guide": the constant `TUTORIAL = tests/guide/tutorial`,
  and `tutorial:<name>` blocks written by `refresh_guide_page` (design 4). `check_guide_page` and `check_guide`
  learn a chapter page (design 6): code quoted in the text, the words' order from "New words", the chain of
  chapters and its order in the index, and a program no chapter shows. `overlap()` adds the tutorial's programs.
  Verify: new cases in `tools\reference\test_reference.py`, one per scenario of `specs\testing\guide\spec.md` (a
  quoted line no program holds, a word used too early, a chapter out of the chain, a chapter missing from the
  index, a chapter's program no page shows, a stale `tutorial:` block);
  `python -m unittest tools\reference\test_reference.py` passes, and `reference.py --check` passes with no
  chapter yet.
  Done, with one addition: `render` writes the text a chapter's window shows at the end (design 4), with its own
  test case.
- [x] 1.2 `tools\reference\README.md`, "The guide": the chapter page's layout, `tutorial:` blocks and what the
  check rejects. `tests\guide\README.md`: a row for `tutorial\c<nn>-<name>.bas`, and the lines `tutorial/<name>`
  of `pass.list`. Verify: `reference.py --check` passes.

## 2. The first chapters, one of each kind

- [x] 2.1 Chapter 1, `01-first-program.md`, with its programs, and the tutorial's section of
  `docs\guide\README.md`. Record the programs with `qb64pe.exe`
  (`run_legacy_tests.py --record --corpus-root tests\guide --glob "c01-*.bas"`), add them to `pass.list` and run
  them with `qb64rust`. Verify: `reference.py render` and `--check` pass, and the programs pass by the runner's
  corpus suite with `--corpus-root tests\guide`. The picture of the finished game is added in task 3.6.
- [x] 2.2 Chapter 6, `06-keys.md`: the first program that reads keys in a loop and
  redraws, with its `.keys` script and `.screen` state (design, first risk). Verify: it passes with `qb64rust` on
  three runs in a row, so that nothing in it depends on timing. If it does not, stop and put the finding to the
  user before the other window chapters are written.
  Done: `c06-walk` passed four runs in a row.
- [x] 2.3 The user reads chapters 1 and 6 for their voice and their size of step, before chapters 7 to 10 are
  written. Verify: the user's answer, and what it changes written into design 3 or 5, and into chapters 1 to 6.
  Not done as planned: the user asked for the whole tutorial ("why did you not finish?", 2026-12-03), so chapters
  7 to 10 were written without this stop. The user's reading of all ten comes at the review of the change.

## 3. The other chapters

- [x] 3.1 Chapters 2, 3 and 4 (variables, decisions, loops), each program with a `.keys` script that types the
  reader's answers (design 4). Verify: recorded, on `pass.list`, passing with `qb64rust`; `--check` passes.
- [x] 3.2 Chapter 5 (a window): the tiles drawn with `LINE`, `CIRCLE` and `PAINT`. Verify: as 3.1, by its
  `.screen`.
- [x] 3.3 Chapters 7 and 8 (the map; `SUB` and `FUNCTION`). The program of chapter 8 leaves the same screen as
  chapter 7's after the same keys. Verify: as 3.1, and the two `.screen` files are equal.
  Done: the two `.screen` files are byte for byte equal.
- [x] 3.4 Chapter 9 (gems, the door, winning): its `.keys` script plays the level to the door. Verify: as 3.1, and
  the recorded screen is "You won" with the count of moves.
  Done: "You won in 79 moves! Press Esc." The moves of every maze come from a scratch solver that reads the
  program's `DATA` lines and walks to the nearest gem each time, then to the door.
- [x] 3.5 Chapter 10 (three levels, the best counts in a file, "Play again?", "Where next"): its `.keys` script
  plays all three levels, and its `.files` folder holds a starting file of best counts. Verify: as 3.1; the
  recorded screen shows a best count read from the file and one the run improved.
  Done: the file starts with 100, 10 and 0; the run takes 79, 112 and 88 moves; the screen ends with best counts
  of 79, 10 and 88.
- [x] 3.6 The picture of the finished game in chapter 1, written by `tools\screen\state_to_png.py` from
  `c10`'s recorded state, with the command that makes it in `tests\guide\README.md`. Verify: the picture shows the
  screen `c10` records, and `--check` passes with the link to it.
  Done from `c07-maze`'s state instead, which shows the maze; why is in design 3.
- [x] 3.7 The reference and the glossary: each fact or term a chapter relies on that they lack is added, with its
  source, then `reference.py render`. Verify: `--check` passes, and the pages changed are named in this task when
  it is done. Done: `docs\reference\glossary.md` gained "Loop" and "Pixel" (chapters 4 and 5). The other facts the
  chapters rely on were in the reference already, such as `_RGB32` giving an `_UNSIGNED LONG` (`_rgb32.md`).
- [x] 3.8 Read the ten chapters in order as their reader would, with each "Try it yourself" change made in a
  scratch copy of the chapter's program. Verify: each change can be made with the words introduced so far, and
  each one that cannot is reworded or moved to a later chapter.
  Done 2026-12-03 (user: "finish 3.8, build each exercise"). The 28 changes that need code were each made in a
  scratch copy of the chapter's program, built with `qb64rust -c`, and checked for words of the language that no
  "New words" up to that chapter lists: all 28 built, none used a word too early. Two changes ask only what
  happens (chapter 2, a word typed for a number; chapter 3, `rite`) and need no program. What it changed:
  - Chapter 4: "RR" for two steps was replaced, since it could pass the gem and give `STRING$` a negative count.
  - Chapter 6: three exercises were rewritten. Counting the moves needed a number turned into a string for
    `_PRINTSTRING`, which no chapter up to 6 teaches, so "let Q end the game" replaced it. The W, A, S, D hint
    now says it needs a `SELECT CASE` of its own, not a `CASE`.
  - Chapter 10: maze 4 now says to delete `gemhunt.txt` first. With the old file of three counts, `LoadBest`
    reads past its end, which raises error 62 (`openspec\specs\language\file-io\spec.md`).
  The 28 programs were then run with `qb64rust` on the host (user, 2026-12-03), each with a keys script that
  plays its change, and every exit screen showed the change working. They were not compared with QB64pe.
- [x] 3.9 `reference.py overlap` on the guide. Verify: it reports nothing.

## 4. The whole guide in the suites VM

- [x] 4.1 `check guide-recipes --where vm`: 28 recipes and about 20 chapter programs, more than 20 programs, so
  in the VM (working rule 6). Verify: all pass, or each failure is fixed or explained in `tests\guide\README.md`.
  Done 2026-12-03: passed in 209 s, 28 recipes and 20 chapter programs.

## 5. The website

- [x] 5.1 After the website's branch `guide-cookbook` is committed: build `..\qb64rust-website` against this
  checkout (design 7). If `build.py` must change (to copy the picture, or to order the chapters), change it on a
  branch of its own there, following its rules. Verify: the built site shows the ten chapters in order with
  working links between them, and the picture in chapter 1; the website's tests pass.
  Done on the website's branch `guide-tutorial`, not committed: `build.py` copies a picture a page shows into the
  site (its spec `site-build` gains a requirement). Its 70 tests pass, and a build against this checkout wrote 507
  pages with the ten chapters and the picture.

## 6. Records

- [x] 6.1 `docs\QUICKSTART.md`, "Next steps": a link to chapter 1. `docs\LAYOUT.md`: the rows of `docs\guide\`
  and `tests\guide\`. `CHANGELOG.md`, "Unreleased": the tutorial. `DECISIONS.md`: a row for the game chosen.
  `studies\59`: what this change built. `STATUS.md`, "Next". Verify: `just quick` passes.

## Workflow follow-up

- Archive the change once the user has reviewed it. The topic guides are a later change (`studies\59` §6, step 3).
