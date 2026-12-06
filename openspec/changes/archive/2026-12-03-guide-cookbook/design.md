# Design: guide-cookbook

## Context

See `proposal.md` for why. The reference already has what the cookbook needs:

- `tools\reference\reference.py`:
  - `example_block` embeds a program, its `.files` sources and its output in a page.
  - `check_chapter` checks a chapter's sources, links, embedded examples and `TODO`s.
  - `overlap` compares the reference's pages and examples with the wiki cache.
- `tests\reference\`: the examples, recorded under the golden corpus's conventions, with a `pass.list`.
- `tools\check\steps.py`:
  - the step `reference` (`quick`) runs `reference.py --check`;
  - the step `reference-examples` (`full`, suites VM) runs the corpus suite with `--corpus-root tests\reference`.
- `tools\legacy_tests\run_legacy_tests.py`: the corpus suite already compares `.screen` states and runs `.keys`
  scripts, which the `tests\corpus\screen\` programs use. No reference example uses them yet.

## Goals / Non-Goals

**Goals:**

- 28 recipes, each a recorded program, with a page that the check keeps in step with the program.
- No new tool and no new test runner: the cookbook reuses the reference's.

**Non-Goals:**

- The tutorial and the topic guides. The layout leaves room for them: `docs\guide\tutorial\` and
  `docs\guide\topics\` later, under the same check.
- Sources for every sentence. Only advice needs one (decision 3).

## Decisions

### 1. `reference.py` learns the guide; no separate tool

A new section of `reference.py`, "The guide", holds the guide's code:

- constants `GUIDE = docs/guide` and `RECIPES = tests/guide/recipes`;
- `recipe_block(name)`, which is `example_block` given the folder (`example_block` takes the folder as a
  parameter, with `EXAMPLES` as its default);
- `refresh_guide_page(text)`, which rewrites the `recipe:` blocks as `refresh_chapter` rewrites `example:` blocks;
- `check_guide_page(path, requirements, rows)` and `check_guide_index()`.

`check()` and `render()` call them after the chapters. `overlap()` adds the guide's pages to `page_files()`'s and
the recipes to the examples.

*Alternative:* a separate `tools\guide\guide.py` that imports `reference.py`. That means two tools and two steps
that share most of their code, and an import of a script that is not a package. The guide is small enough to sit
beside the chapters.

### 2. A recipe's name is its page's name

The page `docs\guide\cookbook\save-high-score.md` embeds `recipe:save-high-score`, whose program is
`tests\guide\recipes\save-high-score.bas`. Each recipe has exactly one program, so the name needs no `_<n>`. Hyphens
are safe: the reference's examples already use them (`left-str_1.bas`).

### 3. Sources only under "Tips"

"How it works" explains the program shown above it. The program and its recorded output are the evidence, and
the links lead to the reference's sourced rules. A tip is a claim beyond the program, such as "`_DONTBLEND` draws
faster", so each paragraph or list item under "Tips" ends with a `src:` comment, checked by `check_src`. A tip
that cannot be given a source (a probe program or a line of libqb) is left out.

*Alternative:* a source for every paragraph, as in a chapter. Most "How it works" paragraphs would name only their
own program, which adds noise and no check.

### 4. The tests

`tests\guide\` copies `tests\reference\`'s layout: `recipes\`, `pass.list` and a `README.md`. In
`tools\check\steps.py`:

- the step `reference` adds `docs/guide/**` and `tests/guide/**` to its inputs;
- a new step `guide-recipes` (`FULL`, `vm=True`) is `reference-examples` with `tests/guide` and its own results
  folder, `target/legacy-tests-guide`.

### 5. Recording

Recipes are recorded with `run_legacy_tests.py --record --corpus-root tests\guide`, in batches by `--glob`. A
batch stays under 20 programs on the host (working rule 6). Window recipes are recorded and run as the
`tests\corpus\screen\` programs are. The first window recipe is recorded first, to confirm that the corpus suite's
`.screen` and `.keys` handling works under `--corpus-root` (task 2.2).

A recipe's output must not depend on the clock, the machine or chance:

- a random recipe seeds `RANDOMIZE` with a fixed number;
- a timing recipe prints only whether the time stayed under a bound;
- a recipe that needs a person, such as full screen or a sound, gets a `.norun` file with its reason, and its page
  says "Not run".

### 6. The recipes

28 recipes, 9 of them with a window (marked W). Chosen from `studies\59` §6:

| Area | Recipes |
|---|---|
| Text and input | `read-a-line`, `read-a-number`, `menu`, `wait-for-a-key` (W), `arrow-keys` (W) |
| Files | `read-a-whole-file`, `write-lines`, `append-a-line`, `save-high-score`, `list-files` |
| Screen | `window-of-a-size` (W), `draw-shapes` (W), `show-an-image` (W), `move-a-sprite` (W), `steady-game-loop` (W), `text-in-color` (W), `full-screen` (W, not run) |
| Sound | `play-a-sound-file` (not run), `play-a-tune` (not run) |
| Data | `sort-an-array`, `split-a-string`, `a-record-type`, `random-numbers`, `format-numbers` |
| Time | `measure-time`, `countdown` |
| Data, continued | `keep-in-range` (named `check-a-value` until task 3.3, which found the name vague) |
| Errors | `catch-a-missing-file` |

Every program is written for this guide; none is taken from the QB64pe wiki or another project.

### 7. The website

`..\qb64rust-website\build.py` lists its sources in a table. The guide is added as one source folder:
`docs/guide/` becomes `docs/guide/` on the site, in the "guide" section. That is a change in the website's repo,
made on a branch there under its own rules (task 5).

## Risks / Trade-offs

- **[Risk] A window recipe does not run under `--corpus-root`.** → Task 2.2 records one first. If it does not
  run, the fix goes into the runner, or the window recipes become `.norun` until it does.
- **[Risk] A recipe uses a word whose page lacks a fact the recipe relies on.** → The fact goes into the
  reference's page first, with its source (`studies\59` §3).
- **[Trade-off] The test time of `full` grows by 28 programs**, 9 of them window programs. → They run in the suites
  VM, only in `full`.
- **[Risk] Two pages on the website called "Glossary".** The reference's new glossary and `docs\GLOSSARY.md` are
  both in the site. → Task 5 also renames the site's link to `docs\GLOSSARY.md` to "Compiler glossary".
