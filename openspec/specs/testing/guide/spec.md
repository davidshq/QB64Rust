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

### Requirement: A tutorial chapter page
Each chapter of the tutorial SHALL be one page `docs\guide\tutorial\<nn>-<name>.md`, where `<nn>` is its two-digit
place in the order. It SHALL have a title, one sentence on what the reader will make, sections that each add one
step, then the headings "The whole program", "Try it yourself" and "New words", and a last line that links to the
chapter before and the chapter after. "New words" SHALL list each word of the language the chapter introduces, as
a link to the word's page of the reference.

#### Scenario: The chapter on loops
- **WHEN** the page `04-loops.md` is read
- **THEN** it shows the program `c04-corridor` under "The whole program", lists `DO`, `LOOP` and `FOR` under "New
  words" with links to their pages, and links to `03-decisions.md` and `05-a-window.md` in its last line

### Requirement: A chapter's programs are recorded programs
Each program a chapter shows SHALL be `tests\guide\tutorial\c<nn>-<name>.bas`, recorded with `qb64pe.exe` under the
same conventions as a recipe's program and held to `tests\guide\pass.list`. Each SHALL run in a window, without
`$CONSOLE:ONLY` and without a `.stdin` file, and SHALL have a keys file that types the reader's answers and plays
it to its end, so that the recording is the screen a reader would reach.

#### Scenario: A chapter's program that asks a question
- **WHEN** `c02-gems` asks the player's name and the keys file types `Sam` and Enter
- **THEN** the recorded screen holds `What is your name? Sam`, and `render` shows that row on the page below the
  program

#### Scenario: The finished game
- **WHEN** the step `guide-recipes` runs `tutorial/c10-gem-hunt`
- **THEN** its keys file plays every level to the door, and the screen at exit is compared with QB64pe's

#### Scenario: A chapter's program stops matching
- **WHEN** `qb64rust` leaves another screen than the `.screen` of a chapter's program
- **THEN** the step `guide-recipes` fails for that program

### Requirement: Code quoted in a chapter is tested code
A fenced `qb64` block of a chapter page outside a generated block SHALL hold only lines that occur, in the same
order, in one program the page embeds, leading blanks aside. The guide check SHALL fail otherwise, naming the page
and the first line that no program holds.

#### Scenario: A quoted line that no program holds
- **WHEN** a chapter's text shows `PRINT "Hello, "; name` and its programs hold `PRINT "Hello, " + playerName`
- **THEN** the check fails, naming the page and the quoted line

### Requirement: A chapter uses only words already introduced
Each word of the language that a chapter's program uses SHALL be listed under "New words" of that chapter or of an
earlier one. The guide check SHALL fail otherwise, naming the program and the word.

#### Scenario: A word used too early
- **WHEN** `c03-which-way.bas` uses `SELECT CASE`, which chapter 6 introduces
- **THEN** the check fails, naming `c03-which-way` and `SELECT CASE`

### Requirement: A topic guide page
Each topic guide SHALL be one page `docs\guide\topics\<name>.md`. It SHALL have a title, a first paragraph that
says what the reader will build, sections that each add one step, and a last heading "In the reference" with at
least one link to a chapter of `docs\reference\chapters\`. It SHALL link to the reference's page of each word it
explains rather than repeat the word's rules. A paragraph of advice SHALL begin with `**Tip.**` and end with a
`src:` comment that names its source.

#### Scenario: The guide on pictures
- **WHEN** the page `pictures-and-sprites.md` is read
- **THEN** it says in its first paragraph what the reader will build, shows its programs, and ends with "In the
  reference", which links to the chapter `images.md`

#### Scenario: Advice on a page
- **WHEN** a guide says that an image should be freed when the program is done with it
- **THEN** the paragraph begins with `**Tip.**` and its `src:` comment names a program or a page that shows it

### Requirement: A topic guide's programs are written for the next edition
Each program a topic guide shows SHALL be `tests\guide\topics\<name>.bas`, written for the edition `next` and
built with it. It SHALL NOT need a `$EXTENSIONS` line or `OPTION _EXPLICIT`, since the edition gives both. It
is not recorded with `qb64pe.exe`.

#### Scenario: A program with a list
- **WHEN** a guide's program declares a list and has no `$EXTENSIONS` line
- **THEN** the step builds it in the edition `next`, runs it, and compares its output with the reviewed recording

#### Scenario: A program that the next edition refuses
- **WHEN** a guide's program uses a variable it does not declare
- **THEN** it does not build, and the step fails for it

### Requirement: A topic guide's program is judged by a reviewed recording
The recording of a topic guide's program SHALL be what `qb64rust` printed or left on the screen, under the same
file conventions as a recipe's program. It SHALL be accepted only after it was read and found to be what the
page says the program does. The program SHALL be held to `tests\guide\topics\pass.list`. No program SHALL
depend on the clock, the machine or chance in what it records.

#### Scenario: A guide's program stops matching
- **WHEN** `qb64rust` leaves another screen or prints other text than the recording of a topic guide's program
- **THEN** the step `guide-topics` fails for that program

#### Scenario: The game with pictures
- **WHEN** the step `guide-topics` runs the version of Gem Hunt that draws its tiles from a picture file
- **THEN** its keys file plays a maze to the door, and the screen at exit is compared with the reviewed recording

### Requirement: A topic guide's program that cannot be run
A program of a topic guide that cannot run without a person or a device SHALL have a `.norun` file that says
why, and the page SHALL say that it is not run. It SHALL still build in the edition `next`.

#### Scenario: A program that needs a game controller
- **WHEN** a guide shows a program that reads a game controller
- **THEN** the program has a `.norun` file that says a controller is needed, and the page says the program is not
  run

### Requirement: Code quoted in a topic guide is tested code
A fenced `qb64` block of a topic guide outside a generated block SHALL hold only lines that occur, in the same
order, in one program the page embeds, leading blanks aside. The guide check SHALL fail otherwise, naming the
page and the first line that no program holds.

#### Scenario: A quoted SUB that the program no longer holds
- **WHEN** a guide's text quotes a `SUB` of its game and the program's `SUB` has since changed a line
- **THEN** the check fails, naming the page and the first quoted line the program does not hold

### Requirement: A transcript is a tested text
A page of the guide MAY show what a tool prints for one of its programs: the compiler's warnings, the result of
`qb64rust test`, or the message of a run-time error with its call stack. Such a text SHALL be a transcript: a
file `tests\guide\topics\<name>.transcript` beside a file `<name>.cmd`, which holds the commands that print it.
A test SHALL run the commands and fail when what they print differs from the transcript. A page SHALL NOT show
a tool's output in any other way.

#### Scenario: A warning's words change
- **WHEN** the compiler's message for the warning `unused-procedure` changes and a transcript holds the old message
- **THEN** the transcript's test fails, naming the transcript

#### Scenario: A call stack
- **WHEN** a transcript's commands build a program with `--call-trace` and run it, and the program stops with
  a run-time error in a `SUB`
- **THEN** the transcript holds the error's message and its call stack, and the test compares them

### Requirement: What render writes on a recipe page
`reference.py render` SHALL write each recipe's program between `<!-- begin generated: recipe:<name> -->` and
`<!-- end generated -->`, without a first line `$CONSOLE:ONLY`, followed by the source files of its `.files`
folder and its recorded output, or the reason it is not run. It SHALL write a chapter's program the same way
between `<!-- begin generated: tutorial:<name> -->` and `<!-- end generated -->`, from `tests\guide\tutorial\`,
and a topic guide's program the same way between `<!-- begin generated: topic:<name> -->` and
`<!-- end generated -->`, from `tests\guide\topics\`. It SHALL write a transcript's commands and its text
between `<!-- begin generated: transcript:<name> -->` and `<!-- end generated -->`.

#### Scenario: A program is edited
- **WHEN** a recipe's `.bas` changes and `render` runs
- **THEN** the page shows the new program

#### Scenario: A chapter's program is edited
- **WHEN** `tests\guide\tutorial\c07-maze.bas` changes and `render` runs
- **THEN** the page `07-the-map.md` shows the new program

#### Scenario: A topic guide's program is edited
- **WHEN** a program of `tests\guide\topics\` changes and `render` runs
- **THEN** the topic guide that embeds it shows the new program

#### Scenario: A transcript is recorded again
- **WHEN** a `.transcript` file changes and `render` runs
- **THEN** the page that embeds it shows the commands and the new text

### Requirement: The text a chapter's window shows
When the recorded screen of a chapter's program ends as a text page, `render` SHALL write the rows that page shows
below the program, with trailing blanks dropped and each run of blank rows shown as one.

#### Scenario: A screen with blank rows
- **WHEN** a chapter's recorded screen has two text rows with three blank rows between them
- **THEN** the page shows the two rows with one blank line between them

### Requirement: The guide check
`reference.py --check` SHALL fail, naming the page and the cause, when a page of `docs\guide\`: shows a program
or a transcript that differs from what `render` writes; names a recipe, a chapter's program, a topic guide's
program or a transcript with no file; has a program in `tests\guide\recipes\`, `tests\guide\tutorial\` or
`tests\guide\topics\`, or a transcript, that no page shows; has a relative link that leads nowhere; has a
paragraph or list item under "Tips", or a paragraph that begins with `**Tip.**`, without a `src:` comment, or a
source that does not exist; or holds `TODO`. It SHALL fail for a topic guide that has no heading "In the
reference", or none with a link to a chapter of the reference.

#### Scenario: A tip without a source
- **WHEN** a paragraph under "Tips" has no `src:` comment
- **THEN** the check fails, naming the page and the start of the paragraph

#### Scenario: A tip in a topic guide without a source
- **WHEN** a paragraph of a topic guide begins with `**Tip.**` and has no `src:` comment
- **THEN** the check fails, naming the page and the start of the paragraph

#### Scenario: A program no page shows
- **WHEN** `tests\guide\recipes\old-recipe.bas` exists and no page embeds it
- **THEN** the check fails, naming the program

#### Scenario: A chapter's program no page shows
- **WHEN** `tests\guide\tutorial\c05-old.bas` exists and no chapter embeds it
- **THEN** the check fails, naming the program

#### Scenario: A topic guide without its last heading
- **WHEN** a page of `docs\guide\topics\` has no heading "In the reference"
- **THEN** the check fails, naming the page and the heading

### Requirement: The guide index
`docs\guide\README.md` SHALL list every chapter of the tutorial in order, with one line each, every topic guide,
with one line each, and every recipe page, grouped by area, with one line each. The guide check SHALL fail when
a chapter, a topic guide or a recipe page is not listed, when the chapters are listed out of order, when a
chapter's last line does not link to the chapter before and the chapter after, or when a chapter lacks one of
the headings "The whole program", "Try it yourself" and "New words".

#### Scenario: A new recipe not listed
- **WHEN** `docs\guide\cookbook\countdown.md` is added and the index does not link to it
- **THEN** the check fails, naming the page

#### Scenario: A chapter out of the chain
- **WHEN** `06-keys.md` links to `05-a-window.md` and to no next chapter, and `07-the-map.md` exists
- **THEN** the check fails, naming `06-keys.md`

#### Scenario: A topic guide not listed
- **WHEN** `docs\guide\topics\sound-and-music.md` is added and the index does not link to it
- **THEN** the check fails, naming the page

### Requirement: The guide's overlap with the wiki
`reference.py overlap` SHALL compare the pages and programs of `docs\guide\` and `tests\guide\` with the QB64pe
wiki cache by the same rule as the reference's pages, and SHALL fail on the same runs of words or lines.

#### Scenario: A copied program
- **WHEN** a recipe's program shares 6 lines of code with a wiki page's code
- **THEN** `overlap` fails, naming the recipe and the wiki page
