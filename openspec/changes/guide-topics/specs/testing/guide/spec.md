# Spec Delta: testing/guide

## ADDED Requirements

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
- **THEN** the step `guide-recipes` fails for that program

#### Scenario: The game with pictures
- **WHEN** the step `guide-recipes` runs the version of Gem Hunt that draws its tiles from a picture file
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

## MODIFIED Requirements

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
