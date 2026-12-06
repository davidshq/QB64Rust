# Design: guide-tutorial

## Context

See `proposal.md` for why. The cookbook (OpenSpec change `guide-cookbook`, archived 2026-12-03) left what the
tutorial builds on:

- `tools\reference\reference.py`, section "The guide": `refresh_guide_page` writes `recipe:` blocks,
  `check_guide_page` and `check_guide` check the pages and the index, and `words_in` finds the words of the
  language in a program.
- `tests\guide\`: `recipes\`, one `pass.list`, and the step `guide-recipes`, which runs the corpus suite with
  `--corpus-root tests\guide` in the suites VM.
- `tools\screen\`: a window program is compared by the state of its screen at exit, after the keys of its `.keys`
  file. A key is given only when the program's `INKEY$` buffer is empty, so a program that waits for each key
  gets the same keys in the same order on every run.

What has been decided (user, 2026-12-03; `studies\59` §8): the guide lives in `docs\guide\`, the tutorial follows
the cookbook, and its reader has never programmed. `studies\59` §6 asks for about 8 to 10 chapters to a small game
of our own design, and §7 for small steps, a visible result at every step, and no line numbers or `GOTO`.

## Goals / Non-Goals

**Goals:**

- A reader who has never programmed can follow the chapters in order and finish with a game they wrote and
  understand.
- Every program a chapter shows is recorded and compared with QB64pe, and the test plays the finished game to
  its end.
- The check keeps the chapters in order: no chapter uses a word of the language before a chapter introduces it.

**Non-Goals:**

- Teaching every word of the language. The tutorial teaches what its game needs, and its last chapter points to
  the cookbook and the reference for the rest.
- Animation, sound, pictures from files and the mouse. The cookbook has recipes for them, and the last chapter
  links to those.
- Installing the tools. `docs\QUICKSTART.md` does that, and chapter 1 starts from where it ends.

## Decisions

### 1. The game is a maze game played key by key

"Gem Hunt" (a working name) is a grid of tiles: floor, walls, gems, a door and the player. An arrow key moves the
player one tile, and a wall stops the move. When the last gem is collected, the door opens. Walking through it
ends the level. The game counts the moves, and a file keeps the fewest moves of each level. The levels are `DATA`
lines of text in the program, so the reader can draw their own.

Why this game:

- **A test can play all of it.** Nothing in it depends on the clock or on chance. The program waits for each key,
  so a `.keys` script plays a level from its first move to the door, and the screen at the end is compared with
  QB64pe's. That is `studies\59` §4, "every program is a test", for the finished game and for every step to it.
- **It needs what a first tutorial should teach**: variables, `IF`, loops, a two-dimensional array, `SUB` and
  `FUNCTION`, `SELECT CASE`, `DATA`, drawing with `LINE` and `CIRCLE`, keys, and a file.
- **It is one file with no pictures to download.** The tiles are drawn with `LINE` and `CIRCLE`. A reader can type
  every line.
- **It is our own design.** No level, name or picture comes from an existing game.

*Alternative: an action game*, such as catching falling stars with a basket. It is livelier, and it teaches the
game loop, `_LIMIT`, `_DISPLAY` and `_KEYDOWN`. But what its screen shows at exit depends on how many frames
passed before each key arrived, and on `RANDOMIZE TIMER`. The test could then compare only the title screen, or
the program shown would need a fixed seed and a fixed number of frames, which no real game has. The cookbook's
recipes `steady-game-loop`, `move-a-sprite` and `random-numbers` already show those parts, each in a form a test
can compare. An action game can be a second tutorial later.

The panel on this choice (the roles of `studies\59` §7):

- **Pragmatic engineer.** The maze game. A tutorial whose last program is not tested will break without anyone
  seeing it.
- **QB64 engineer.** People who know QB64 expect a game loop with `_LIMIT` and `_DISPLAY`. Chapter 10 should link
  to those recipes, so that the reader finds them.
- **Compiler/languages engineer.** The maze game uses more of the core language (arrays, `DATA`, procedures) and
  fewer words that only QB64 has. That suits a first course.
- **Rust engineer.** No view on the game. No Rust is needed.
- **Test engineer.** The maze game. A key-by-key program is the kind `tools\screen` compares exactly.
- **Technical writer.** A game that changes only when a key is pressed is easier to explain: each line's effect
  can be seen one step at a time.
- **Teacher of beginners.** The maze game is less exciting at first sight, so chapter 1 must show a picture of the
  finished game as the goal. Letting the reader draw their own levels gives them something of their own early.

Recommended: the maze game. **Decided by the user on 2026-12-03: the maze game** ("maze game, go ahead").

### 2. Ten chapters

| # | Page | The idea | Words of the language it introduces | The program it ends with |
|---|---|---|---|---|
| 1 | `01-first-program.md` | A program is a list of instructions, run from the top | `PRINT`, `'`, `END` | Prints the game's title and a line about it |
| 2 | `02-variables.md` | A variable remembers a value; numbers and text | `OPTION _EXPLICIT`, `DIM`, `AS`, `INTEGER`, `STRING`, `LINE INPUT`, `INPUT`, `+ - * /` | Asks the player's name and how many gems to hunt, and answers with both |
| 3 | `03-decisions.md` | A program can choose | `IF`, `THEN`, `ELSEIF`, `ELSE`, `END IF`, `=`, `<>`, `<`, `>`, `AND`, `OR`, `UCASE$` | Asks "left or right?" and tells what the player finds |
| 4 | `04-loops.md` | A program can repeat | `DO`, `LOOP`, `UNTIL`, `WHILE`, `FOR`, `TO`, `NEXT`, `EXIT DO`, `STRING$` | A corridor in text: type `L` or `R` to walk to the gem, with the steps counted. The first small game |
| 5 | `05-a-window.md` | A window of pixels, with coordinates and colors | `SCREEN`, `_NEWIMAGE`, `_TITLE`, `CONST`, `_RGB32`, `LINE`, `CIRCLE`, `PAINT`, `_PRINTSTRING` | Draws one wall tile, one gem and the player |
| 6 | `06-keys.md` | Reading keys and moving | `INKEY$`, `_LIMIT`, `SELECT CASE`, `CASE`, `END SELECT`, `ASC`, `CHR$`, `LEN`, `CLS`, `SYSTEM` | The player walks around an empty room and cannot leave it |
| 7 | `07-the-map.md` | An array holds many values; a map is an array of tiles | arrays with `DIM`, `DATA`, `READ`, `MID$`, nested `FOR` | Draws a maze from `DATA` lines, and walls stop the player |
| 8 | `08-your-own-words.md` | A `SUB` or `FUNCTION` names a piece of the program | `SUB`, `FUNCTION`, `END SUB`, `END FUNCTION`, parameters, `DIM SHARED` | The same game as chapter 7, in procedures: `DrawMap`, `DrawTile`, `CanWalk`, `MovePlayer` |
| 9 | `09-gems-and-the-door.md` | The rules of a game are values that change | `TYPE`, `END TYPE`, `_TOSTR$` | One whole level: gems, the door that opens, the count of moves and the screen "You won" |
| 10 | `10-levels-and-a-best-score.md` | More data, and data that outlives the program | `RESTORE`, `OPEN`, `CLOSE`, `PRINT #`, `INPUT #`, `_FILEEXISTS`, `FREEFILE` | The finished game: three levels, the best count of each kept in a file, and "Play again?" |

`studies\59` §6 said "about 8 to 10". Ten keeps each chapter to one idea. Chapters 1 to 4 run as text, and
chapters 5 to 10 in a window.

The table's lists of words are a plan. Writing a chapter may move a word to a neighboring chapter. The check of
decision 6 keeps the lists and the programs in step.

### 3. A chapter page

`docs\guide\tutorial\<nn>-<name>.md` holds, in this order:

1. A title, and one sentence on what the reader will make.
2. Sections that each add one step. A section explains, shows the lines to add, and shows the program so far when
   the step is large.
3. `## The whole program`: the program the chapter ends with, in a generated block.
4. `## Try it yourself`: two or three changes to make, described in words, with no code. An example: "Make the
   corridor 30 steps long."
5. `## New words`: each word of the language the chapter introduced, as a link to its page of the reference, with
   a few words on what it does. The terms of programming it introduced link to `docs\reference\glossary.md`.
6. A last line with links to the chapter before and the one after.

Chapter 1 also shows a picture of the game, written by `tools\screen\state_to_png.py` from the recorded state of
chapter 7's program. So the picture is what the test compares. As built, it is chapter 7's and not chapter 10's:
the screen chapter 10 leaves is the list of best counts, and a `state` step in the middle of a maze caught the
screen before the program had drawn the last key ("Moves: 18" after 20 keys), so it would depend on timing.

Advice goes under a heading "Tips", as on a recipe page, and each tip names its source.

*Alternative: exercises with worked answers.* Each answer would be one more recorded program, about 25 in all.
Changes described in words cost no test time. Answers can be added later if readers ask for them.

### 4. The programs

A chapter's programs are in `tests\guide\tutorial\`, named `c<nn>-<name>.bas`: `c04-corridor.bas`,
`c07-maze.bas`. A chapter may show several, one per large step, and the last is the one under "The whole
program". About 20 in all.

- A page embeds a program with `<!-- begin generated: tutorial:c04-corridor -->`. `refresh_guide_page` writes it
  with `example_block(name, TUTORIAL)`, as it writes a `recipe:` block.
- Every program runs in a window, with no `$CONSOLE:ONLY`, so the test runs exactly what the reader types. It has
  a `.keys` script and a `.screen` state. The script types the reader's answers (`text Sam`, `key enter`) and
  ends with `repeat space`, which answers `END`'s "Press any key to continue".
  - *Why not console programs with a `.stdin` file*, as first planned: a program whose standard input is a file
    never gets past `END`'s prompt (`tools\legacy_tests\README.md`; libqb's `sub_end` waits for a key event of the
    console). Five programs of chapters 2 to 4 timed out so on their first recording. The tutorial's text
    programs must end with `END`, or the reader's window closes before they can read it.
  - When the window ends as text (chapters 1 to 4), `render` writes the rows it shows below the program, typed
    answers included. A run of blank rows is shown as one. So the page still shows what the reader will see.
  - `SLEEP` is not taught in chapter 5: the keys script does not wake it, and the first recording timed out. The
    window programs of chapter 5 end with `END`, as the text programs do.
- The script of `c09` plays the level to the door. The script of `c10` plays all three levels, and its `.files`
  folder holds a starting file of best counts, so that the test reads the file and writes it.
- The runner needs no change. It finds programs in every folder under its `--corpus-root`, and
  `tests\guide\pass.list` gains lines `tutorial/<name>`.

### 5. Style of the programs

The programs show one good way, as the guide does everywhere (`studies\59` §3):

- `OPTION _EXPLICIT` from chapter 2 on, and every variable declared with `DIM … AS`. A misspelled name is then an
  error the reader sees at once (`studies\60` row 4).
- No line numbers, no `GOTO`, no `GOSUB` (`studies\59` §7). No type suffixes on variables.
- The programs of chapters 1 to 5 end with `END`, so that the window stays open with "Press any key to continue".
  From chapter 6 on, the game ends with `SYSTEM` once the player chooses to quit. Chapter 6 explains the
  difference.
- Names say what they hold: `playerRow`, `gemsLeft`, `CONST TILE = 32`.
- A program stays under about 150 lines, so that the finished game fits in the reader's head. As built, the
  finished game is about 260 lines, most of them the `SUB`s of chapters 8 and 9, which the reader already knows by
  then, and 33 `DATA` lines of mazes.

### 6. What the check adds for a chapter

`check_guide_page` already checks a page's generated blocks, links, tips and `TODO`s. For a page of
`docs\guide\tutorial\` it also checks:

- **Code quoted in the text.** A fenced `qb64` block outside a generated block holds only lines that occur, in
  the same order, in one of the programs the page embeds. Leading blanks are ignored. So the text cannot show a
  line that no test has run.
- **Words in order.** The words of the language a program uses (`words_in`) must each be listed under "New
  words" of the program's chapter or of an earlier chapter. The check names the program and the word.
- **The chain.** Each chapter's last line links to the chapter before and the one after, by the pages' numbers.
  `docs\guide\README.md` lists the chapters in the same order.
- **A program no page shows**, as for recipes: each `tests\guide\tutorial\*.bas` is embedded by one chapter.

*Alternative: no check of the words' order, only care in writing.* The order is what makes a tutorial work for a
beginner, and a later edit to chapter 3 could use a word chapter 7 introduces without anyone seeing it. The check
is about 30 lines beside `check_guide_page`, and its cost that stays is small.

### 7. The website

`..\qb64rust-website\build.py` already builds every page under `docs\guide\` into the site's "guide" section. The
task there is to build the site against this checkout and confirm the chapters' order, their links and the
picture of chapter 1. If the picture needs `build.py` to copy image files from `docs\guide\`, that is a change on a
branch there, after the branch `guide-cookbook` is committed (working rule 18).

## Risks / Trade-offs

- **[Risk] A `.keys` script and a program that redraws after each key.** → Task 2.2 records chapter 6's program
  first. It is the first program that reads keys in a loop, and the cookbook's `arrow-keys` recipe already passes
  in that form. Done: `c06-walk` passed with `qb64rust` on four runs in a row.
- **[Trade-off] Every program has a window**, about 20 instead of 12, since no program reads a `.stdin` file
  (decision 4). → The window programs of the first six chapters took 4 to 15 s each to record on the host.
- **[Risk] The check of the words' order flags words that need no teaching**, such as `THEN` or `TO`. → A word
  that is part of a statement is listed with its statement under "New words" (`IF … THEN`), and the check reads
  every word of such a line.
- **[Risk] The reader has no result to look at in chapters 1 to 4, before the window.** → Chapter 1 shows the
  picture of the finished game, and chapter 4 ends with a small game in text.
- **[Trade-off] The maze game shows no animation.** → Chapter 10 ends with "Where next", which links to the
  recipes `steady-game-loop`, `move-a-sprite`, `play-a-tune` and `random-numbers`.
- **[Trade-off] The `full` run grows by about 20 programs**, 12 with a window. → They run in the suites VM, only
  in `full`.
- **[Risk] A chapter says something the reference does not.** → The fact goes into the reference's page first,
  with its source, as for a recipe.

## Open Questions

1. **Which game** (decision 1): answered on 2026-12-03, the maze game.
2. **The game's name.** Answered on 2026-12-03, after review: the name "Gem Hunt" is kept.
