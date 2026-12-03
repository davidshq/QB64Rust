# Tasks

Standing rules: CLAUDE.md. What this change does differently: every recipe is written for this guide, with no
QB64pe wiki text or code (design 6). A fact a recipe needs that the reference lacks goes into the reference's page
first, with its source.

## 1. The tool and the tests

- [x] 1.1 `tools\reference\reference.py`: the section "The guide" (design 1). `example_block` takes the folder as a
  parameter. Add `recipe_block`, `refresh_guide_page`, `check_guide_page` and `check_guide_index`. Call them from
  `check()` and `render()`, and add the guide's pages and recipes to `overlap()`. Verify: new cases in
  `tools\reference\test_reference.py`, one per scenario of `specs\testing\guide\spec.md` (a stale program, a recipe
  with no program, a program no page shows, a link that leads nowhere, a tip without a source, a `TODO`, a page
  missing from the index, a copied program); `python -m unittest tools\reference\test_reference.py` passes.
- [x] 1.2 `tests\guide\`: `recipes\`, an empty `pass.list` and a `README.md` modeled on `tests\reference\README.md`.
  `tools\check\steps.py`: `docs/guide/**` and `tests/guide/**` become inputs of `reference`, and a new `full` step,
  `guide-recipes` (design 4). Verify: `tools\check\test_check.py` covers the new step, and `check status` lists it.
- [x] 1.3 `tools\reference\README.md`: a section on the guide (the page layout, `recipe:` blocks, what the check
  rejects). `openspec\specs\testing\check-workflow\spec.md`, if it lists the steps: add `guide-recipes`.
  `DECISIONS.md`: a row for the guide's tool and step. Verify: `reference.py --check` passes with an empty guide.

## 2. The first recipes, one of each kind

- [x] 2.1 `docs\guide\README.md`, the index, and three console recipes: `read-a-line` (with `.stdin`),
  `save-high-score` (with `.files` if it reads a starting file) and `sort-an-array`. Record them with `qb64pe.exe`,
  add them to `pass.list` and run them with `qb64rust`. Verify: `reference.py render` and `--check` pass, and the
  three pass by the runner's corpus suite with `--corpus-root tests\guide`.
- [x] 2.2 One window recipe, `draw-shapes`, recorded with a `.screen` state, and `arrow-keys`, with a `.keys`
  script (design 5). Verify: both pass with `qb64rust`. If the corpus suite cannot run them under `--corpus-root`,
  fix the runner, with a test in `tools\legacy_tests\`, or stop and ask the user whether the window recipes become
  `.norun`.
- [x] 2.3 One recipe that is not run, `full-screen`, with its `.norun` reason. Verify: its page says "Not run" and
  gives the reason, and `--check` passes.

## 3. The other recipes

- [x] 3.1 Text, input and files: `read-a-number`, `menu`, `wait-for-a-key`, `read-a-whole-file`, `write-lines`,
  `append-a-line`, `list-files`. Verify: recorded, on `pass.list`, passing with `qb64rust`; `--check` passes.
- [x] 3.2 Screen and sound: `window-of-a-size`, `show-an-image`, `move-a-sprite`, `steady-game-loop`,
  `text-in-color`, `play-a-sound-file`, `play-a-tune`. Verify: as 3.1.
- [x] 3.3 Data, time and errors: `split-a-string`, `a-record-type`, `random-numbers`, `format-numbers`,
  `measure-time`, `countdown`, `catch-a-missing-file`, `keep-in-range`. Verify: as 3.1, and none of the outputs
  depends on the clock or chance (design 5).
- [x] 3.4 The tips: each claim of advice gets a probe program or a line of libqb as its source. A claim that cannot
  be given one is dropped. A probe program goes into `verification\` with its family's line in
  `verification\README.md`. Verify: `--check` passes, with every "Tips" paragraph sourced.
  Done: every tip names an existing source (a spec requirement, a recorded program or a line of libqb); no new
  probe program was needed. Two tips were dropped for want of a source (loading an image once, a faster sort), and
  one was rewritten after a scratch probe showed it wrong (`TIMER(0.001)` in a `DOUBLE` keeps whole milliseconds
  with both compilers, so `TIMER`'s precision is not a `SINGLE`'s).
- [x] 3.5 The reference: each fact a recipe relies on that its word's page lacks is added to that page, with its
  source, then `reference.py render`. Verify: `--check` passes, and the pages changed are named in this task when
  it is done. Done: `docs\reference\entries\_sndplay.md`, that `_SNDPLAY` of a playing sound starts it again
  (libqb `audio.cpp:3036-3056`).
- [x] 3.6 `reference.py overlap` on the guide. Verify: it reports nothing.

## 4. The whole cookbook in the suites VM

- [x] 4.1 `check guide-recipes --where vm`. Verify: all 28 recipes pass, or each failure is fixed or explained in
  `tests\guide\README.md`.

## 5. The website

- [x] 5.1 In `..\qb64rust-website`, on a branch of its own, following its own rules: `build.py` builds
  `docs\guide\` into the site's "guide" section (design 7), and the link to `docs\GLOSSARY.md` is renamed
  "Compiler glossary". Verify: the website's tests pass, and a build against this checkout shows the guide's
  index and a recipe, with no link that leads nowhere.
  Done 2026-12-03 on the website's branch `guide-cookbook`, not committed yet. `docs\GLOSSARY.md` also moved
  to the address `docs/compiler-glossary/`, because the reference's new `glossary.md` takes `docs/glossary/`
  and the build refuses two pages at one address. The website's 69 tests pass, and a build against this
  checkout wrote 497 pages with the guide's index and 28 recipes.

## 6. Records

- [x] 6.1 `docs\LAYOUT.md`: rows for `docs\guide\` and `tests\guide\`. `docs\QUICKSTART.md`, "Next steps": a link
  to the cookbook. `CHANGELOG.md`, "Unreleased": the cookbook. `studies\59`: what this change built. `STATUS.md`,
  "Next". Verify: `just quick` passes.

## Workflow follow-up

- Archive the change once the user has reviewed it. The tutorial and the topic guides are later changes
  (`studies\59` §6).
