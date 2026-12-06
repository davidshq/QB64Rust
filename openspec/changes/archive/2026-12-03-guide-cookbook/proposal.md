# Proposal: guide-cookbook

## Why

The documents teach the compiler and describe the language, but none answers "how do I …?". The quick start stops
once a first program runs. The reference says what each word does in every case, not which words to combine for a
task. People and AI assistants both need short, working programs for common tasks. The user decided on
2026-12-03 to write a guide beside the reference, cookbook first, as this change (`studies\59` §8;
`DECISIONS.md` 2026-12-03).

## What Changes

- A new folder `docs\guide\` holds the guide. This change writes its first part, the cookbook:
  `docs\guide\README.md`, the guide's index, and one page per recipe in `docs\guide\cookbook\`. There are 25 to
  30 recipes, chosen from the list in `studies\59` §6.
- Each recipe is one task, one complete program, its output, a short explanation that links to the reference,
  and, where one applies, a piece of working advice with its source.
- Each recipe's program lives in `tests\guide\recipes\`. It is recorded with `qb64pe.exe` and compared with
  `qb64rust` under the golden corpus's conventions, as the reference's examples are. A program with a window is
  compared by its screen state (`.screen`), with a keys file where it reads keys.
- `tools\reference\reference.py` learns the guide. `render` embeds each recipe's program and output in its page.
  `--check` fails on a stale program, a missing program, a link that leads nowhere, a paragraph without a source,
  or a `TODO`. `overlap` compares the guide with the QB64pe wiki cache, as it does the reference.
- Two `check` steps cover it. The step `reference` reads `docs\guide\**` and `tests\guide\**` as inputs. A new
  `full` step, `guide-recipes`, runs the recipes in the suites VM against `tests\guide\pass.list`.
- The website builds `docs\guide\` into its documentation. That is a change in `..\qb64rust-website`, made on a
  branch there and listed as a task here.
- A fact a recipe needs that the reference lacks goes into the reference's page first.

Not in this change: the tutorial and the topic guides (`studies\59` §6, steps 2 and 3), a VS Code walkthrough,
and running the recipes in the browser.

## Capabilities

### New Capabilities

- `testing/guide`: the guide's pages and their programs. What a recipe page holds, where its program lives, how
  the program is recorded and compared, and what the page check rejects.

### Modified Capabilities

None. The reference's own requirements (`testing/language-reference`) do not change. The guide reuses its tool,
but has requirements of its own.

## Impact

- New files: `docs\guide\`, `tests\guide\`.
- `tools\reference\reference.py` and its tests, `tools\reference\README.md`.
- `tools\check\steps.py`: the inputs of `reference`, and the new step `guide-recipes`.
- `..\qb64rust-website\build.py`: one more source folder.
- `docs\LAYOUT.md`: rows for `docs\guide\` and `tests\guide\`.
- Machine time: 25 to 30 small programs in the `full` run, in the suites VM. The window recipes cost the most, so
  the cookbook keeps them to about a third.
