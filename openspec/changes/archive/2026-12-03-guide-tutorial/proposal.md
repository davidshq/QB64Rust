# Proposal: guide-tutorial

## Why

The guide has a cookbook of 28 recipes, but nothing teaches the language from the first line. The quick start
stops once a first program runs, and a recipe assumes its reader can already program. The user decided on
2026-12-03 that the tutorial is the guide's second part, written for someone who has never programmed
(`studies\59` §8, answers 2 and 3).

## What Changes

- A new folder `docs\guide\tutorial\` holds the tutorial: 10 chapters, read in order, from `PRINT "Hello"` to a
  finished small game of our own design. Each chapter adds one idea and ends with a program that runs.
- The game is a maze game on a grid, with the working name "Gem Hunt". The player walks with the arrow keys,
  collects every gem, and leaves by a door that then opens. The game counts the moves and keeps the best count of
  each level in a file. It has no clock and no chance, so a test can play it from the first key to the last
  (`design.md`, decision 1). This choice is the change's one open question for the user.
- Each chapter's programs live in `tests\guide\tutorial\`. They are recorded with `qb64pe.exe` and compared with
  `qb64rust`, as the recipes are. There are about 20 programs, all in a window, each compared by its screen after
  a script of keys that types the reader's answers (`design.md`, decision 4).
- `tools\reference\reference.py` learns the tutorial:
  - `render` embeds each program in its chapter, in a `tutorial:<name>` block.
  - `--check` holds a chapter to the rules a recipe page has, and to three more. A piece of code quoted in the
    text must be lines of a program the chapter shows. A program may use only the words of the language that its
    chapter or an earlier one lists as new. Each chapter must link to the one before and the one after.
- `docs\guide\README.md` lists the chapters in order, above the cookbook.
- The check step `guide-recipes` runs the tutorial's programs with the recipes, from the same `pass.list`.
- `docs\QUICKSTART.md`, "Next steps", links to the tutorial's first chapter.
- A word of BASIC that a chapter uses and the glossary lacks goes into `docs\reference\glossary.md` first. A fact
  that a chapter needs and the reference lacks goes into the reference's page first.

Not in this change: the topic guides (`studies\59` §6, step 3), a second tutorial with an action game, exercises
with worked answers, a VS Code walkthrough, and running the chapters' programs in the browser.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `testing/guide`: gains the tutorial. What a chapter page holds, where its programs live, what `render` writes on
  it, what the check rejects on it, and where the index lists it.

## Impact

- New files: `docs\guide\tutorial\` (10 pages) and `tests\guide\tutorial\` (about 20 programs with their
  recordings).
- `tools\reference\reference.py` and `tools\reference\test_reference.py`, `tools\reference\README.md`.
- `tests\guide\README.md` and `tests\guide\pass.list`.
- `tools\check\steps.py`: no new step. The step `guide-recipes` already reads `tests/guide/**`.
- `docs\guide\README.md`, `docs\QUICKSTART.md`, `docs\reference\glossary.md`, `docs\LAYOUT.md`, `CHANGELOG.md`.
- `..\qb64rust-website`: its `build.py` already builds every page under `docs\guide\`. A task checks the
  chapters' order and links on the built site, after the website's branch `guide-cookbook` is committed.
- Machine time: about 20 more programs in the `full` run, in the suites VM, all with a window.
