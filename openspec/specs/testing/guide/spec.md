# testing/guide Specification

## Purpose
A guide beside the language reference, starting with a cookbook of short, working recipes for common tasks. Each
recipe's program is recorded and compared like the reference's examples, and a tool checks every page, so that
the guide never shows a program that does not run.

## Requirements

### Requirement: A recipe page
Each recipe SHALL be one page `docs\guide\cookbook\<name>.md`, named after its program. It SHALL have a title that
names the task, one sentence on what the program does, the program, then the headings "How it works" and, where
it gives advice, "Tips". It SHALL link to the reference's page of each word it explains rather than repeat the
word's rules.

#### Scenario: A recipe that saves a high score
- **WHEN** the page `save-high-score.md` is read
- **THEN** it shows the program `save-high-score`, its output, and links to the pages of `OPEN`, `WRITE` and
  `INPUT`

### Requirement: A recipe's program is a recorded program
Each recipe's program SHALL be `tests\guide\recipes\<name>.bas`, recorded with `qb64pe.exe` under the golden
corpus's conventions (`.output`, `.stdin`, `.files`, `.screen`, `.keys`, `.external`, `.norun`) and held to
`tests\guide\pass.list`. A program the recording cannot run without a person SHALL have a `.norun` file that says
why, and its page SHALL say that it is not run.

#### Scenario: A recipe's output changes
- **WHEN** `qb64rust` prints something other than a recipe's `.output`
- **THEN** the step `guide-recipes` fails for that recipe

#### Scenario: A recipe with a window
- **WHEN** a recipe draws in a window
- **THEN** its recording is the screen state at exit, and the step compares it

### Requirement: What render writes on a recipe page
`reference.py render` SHALL write each recipe's program between `<!-- begin generated: recipe:<name> -->` and
`<!-- end generated -->`, without a first line `$CONSOLE:ONLY`, followed by the source files of its `.files`
folder and its recorded output, or the reason it is not run.

#### Scenario: A program is edited
- **WHEN** a recipe's `.bas` changes and `render` runs
- **THEN** the page shows the new program

### Requirement: The guide check
`reference.py --check` SHALL fail, naming the page and the cause, when a page of `docs\guide\`: shows a program
that differs from what `render` writes; names a recipe with no program; has a program in `tests\guide\recipes\`
that no page shows; has a relative link that leads nowhere; has a paragraph or list item under "Tips" without a
`src:` comment, or a source that does not exist; or holds `TODO`.

#### Scenario: A tip without a source
- **WHEN** a paragraph under "Tips" has no `src:` comment
- **THEN** the check fails, naming the page and the start of the paragraph

#### Scenario: A program no page shows
- **WHEN** `tests\guide\recipes\old-recipe.bas` exists and no page embeds it
- **THEN** the check fails, naming the program

### Requirement: The guide index
`docs\guide\README.md` SHALL list every recipe page, grouped by area, with one line each. The guide check SHALL
fail when a recipe page is not listed.

#### Scenario: A new recipe not listed
- **WHEN** `docs\guide\cookbook\countdown.md` is added and the index does not link to it
- **THEN** the check fails, naming the page

### Requirement: The guide's overlap with the wiki
`reference.py overlap` SHALL compare the pages and programs of `docs\guide\` and `tests\guide\` with the QB64pe
wiki cache by the same rule as the reference's pages, and SHALL fail on the same runs of words or lines.

#### Scenario: A copied program
- **WHEN** a recipe's program shares 6 lines of code with a wiki page's code
- **THEN** `overlap` fails, naming the recipe and the wiki page
