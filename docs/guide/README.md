# The QB64Rust guide

How to do common things in QB64Rust's BASIC. The [language reference](../reference/README.md) says what each word
does in every case; this guide shows one good way to do a task, and links to the reference for the rules. New to
BASIC? The [glossary of BASIC terms](../reference/glossary.md) explains the words used here.

## The tutorial

For someone who has never programmed. Ten chapters, read in order, build a maze game called Gem Hunt. Each
chapter adds one idea and ends with a program that runs, and the tests run every program the chapters show.

1. [Your first program](tutorial/01-first-program.md): `PRINT`, and what to do when something is wrong.
2. [Variables](tutorial/02-variables.md): names for values, text and numbers, and reading what the player types.
3. [Decisions](tutorial/03-decisions.md): `IF`, and comparing values.
4. [Loops](tutorial/04-loops.md): doing things again, and a first game in text.
5. [A window](tutorial/05-a-window.md): pixels, colors, and drawing the game's tiles.
6. [Keys](tutorial/06-keys.md): the game loop, and walking with the arrow keys.
7. [The map](tutorial/07-the-map.md): arrays, and a maze read from `DATA` lines.
8. [Your own words](tutorial/08-your-own-words.md): `SUB` and `FUNCTION`.
9. [Gems and the door](tutorial/09-gems-and-the-door.md): a user type, and a maze you can win.
10. [Mazes and a best score](tutorial/10-levels-and-a-best-score.md): three mazes, and a file that keeps the best
    counts.

## Topic guides

For someone who has finished the tutorial, or who knows BASIC and wants one area explained. Each guide covers one
area of making a game, in several steps, and ends by adding it to Gem Hunt. Read the tutorial to learn to
program, a topic guide to learn an area, and a recipe for one task.

The topic guides' programs are written for the edition `next`, as a new project is; the tutorial and the
cookbook are written in the language QB64pe takes ([Editions](../reference/chapters/editions.md)), but for the recipe
[Carry on when a file is missing](cookbook/catch-a-missing-file.md), which uses `TRY`.

- [Pictures and sprites](topics/pictures-and-sprites.md): tiles from one picture file, transparent pixels, a
  background on an image of its own, and Gem Hunt drawn with pictures.
- [Keyboard, mouse and controllers](topics/keyboard-mouse-controllers.md): what `INKEY$`, `_KEYHIT` and `_KEYDOWN`
  each give, keys held down, clicks, a game controller, and one `FUNCTION` that asks all three which way to go.
- [Sound and music](topics/sound-and-music.md): a sound for an event, music that loops under the game, and a tune
  with `PLAY` that plays while the game goes on.
- [Saving and loading data](topics/saving-and-loading.md): settings in a text file, a saved game in a binary file,
  best scores in a random file, a file that is damaged or old, and Gem Hunt that saves.
- [Growing a program](topics/growing-a-program.md): SUBs that take parameters, records in place of arrays side by
  side, a project file, modules, the warnings, a first unit test, and Gem Hunt in three files.
- [Finding a bug](topics/finding-a-bug.md): the compiler's message, a wrong answer, the warnings, `_ASSERT`, the call
  stack of a runtime error, the debugger, and a unit test that finds a bug planted in Gem Hunt.

## The cookbook

Short recipes, one task each. Every recipe is a complete program: the tests compile and run it, and compare its
output with QB64pe's.

### Text and input

- [Read a line of text](cookbook/read-a-line.md): ask a question and read the whole answer.
- [Read a number safely](cookbook/read-a-number.md): ask again until the answer is a number in range.
- [Show a menu](cookbook/menu.md): a numbered menu that repeats until Quit.
- [Wait for a key](cookbook/wait-for-a-key.md): wait for any key, and tell which one it was.
- [Read the arrow keys](cookbook/arrow-keys.md): move something around the window with the arrow keys.

### Files

- [Read a whole file](cookbook/read-a-whole-file.md): all at once, or line by line.
- [Write lines to a file](cookbook/write-lines.md): make a text file, one line at a time.
- [Add a line to a file](cookbook/append-a-line.md): add to the end of a file and keep what it holds.
- [List the files in a folder](cookbook/list-files.md): the names that match a pattern, in order.
- [Save a high score](cookbook/save-high-score.md): keep the best score in a file between runs.

### The screen

- [Make a window of a chosen size](cookbook/window-of-a-size.md): its size in pixels and its title.
- [Print text in color](cookbook/text-in-color.md): the 16 text colors and the backgrounds.
- [Draw shapes](cookbook/draw-shapes.md): lines, boxes, circles and dots in a window.
- [Show a picture](cookbook/show-an-image.md): load a PNG file and put it on the screen.
- [Move a sprite without flicker](cookbook/move-a-sprite.md): draw each frame whole, then show it.
- [Run a game loop at a steady speed](cookbook/steady-game-loop.md): move, draw and wait, 60 times a second.
- [Switch to full screen](cookbook/full-screen.md): fill the whole display, and go back to a window.

### Sound

- [Play a sound file](cookbook/play-a-sound-file.md): load a sound once and play it on a key.
- [Play a tune](cookbook/play-a-tune.md): notes with `PLAY`, tones with `SOUND`.

### Data

- [Sort an array](cookbook/sort-an-array.md): put numbers in order with an insertion sort.
- [Split a string](cookbook/split-a-string.md): cut a line at each comma into an array.
- [Keep related values together](cookbook/a-record-type.md): a `TYPE` for a player's name, score and lives.
- [Make random numbers](cookbook/random-numbers.md): dice, a number in a range, a random pick from a list.
- [Format numbers](cookbook/format-numbers.md): money, decimal places, percentages, leading zeros.
- [Keep a value in range](cookbook/keep-in-range.md): hold a value between two limits.

### Time

- [Measure how long something takes](cookbook/measure-time.md): time a piece of work.
- [Count down](cookbook/countdown.md): one number a second, then "Go!".

### Errors

- [Carry on when a file is missing](cookbook/catch-a-missing-file.md): catch a run-time error and go on.
