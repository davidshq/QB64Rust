# 1. Your first program

In this chapter you write a program that shows the title of a game.

## What you will make

Over ten chapters you will write a game called Gem Hunt. A maze fills the window. You walk through it with the
arrow keys and collect every gem. When the last gem is gone, a door opens, and you leave by it. The game counts
your moves and remembers your best count for each maze.

![The first maze of Gem Hunt: gray walls, green gems, a brown door and the yellow player](gem-hunt.png)

The picture is the screen a test of chapter 7's program leaves.

You do not need to know anything about programming. Each chapter adds one idea, and each ends with a program that
runs. Type the programs in yourself rather than copying them: typing them is how they start to make sense.

## Before you start

You need QB64Rust. The [quick start](../../QUICKSTART.md) shows how to install it, and how to build and run a
program in VS Code. When this tutorial says "run the program", it means that step.

## A program is a list of instructions

Make a new file called `hello.bas`, type this line and the one under it, and run it:

<!-- begin generated: tutorial:c01-hello -->
```qb64
PRINT "Hello!"
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
Hello!

Press any key to continue
```
<!-- end generated -->

A window opens and shows `Hello!`. You have written a program.

A program is a list of instructions, and the computer carries them out one at a time, from the top down. Each
instruction is called a [statement](../../reference/glossary.md).

- [`PRINT`](../../reference/entries/print.md) writes a line of text in the window. The text goes between double
  quotes. Text in quotes is called a [string](../../reference/glossary.md).
- [`END`](../../reference/entries/end.md) ends the program. The window then says "Press any key to continue" at
  the bottom, and waits, so that you can read what the program wrote. Press a key, and the window closes.

## When something is wrong

Change `PRINT` to `PRNT` and run the program again. It does not run. Instead, the compiler (the part of QB64Rust
that turns your text into a program) says what is wrong and where:

```text
hello.bas:1:1: error: `PRNT` is no statement and no SUB
```

`1:1` means line 1, column 1. The computer cannot guess what you meant, so every word must be spelled exactly.
Put `PRINT` back, and the program runs again. Every programmer sees messages like this every day. Read the
message, look at the line it names, and fix it.

## Comments and empty lines

A line that starts with an apostrophe `'` is a [comment](../../reference/glossary.md). The computer skips it. It
is a note for the people who read the program, you among them. A `PRINT` with nothing after it writes an empty
line.

## The whole program

The title screen of Gem Hunt:

<!-- begin generated: tutorial:c01-title -->
```qb64
' Gem Hunt, chapter 1: the title of the game.
PRINT "G E M   H U N T"
PRINT
PRINT "Walk through the maze, collect every gem,"
PRINT "and leave by the door."
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
G E M   H U N T

Walk through the maze, collect every gem,
and leave by the door.

Press any key to continue
```
<!-- end generated -->

## Try it yourself

- Add a line at the end that writes your own name as the game's author.
- Draw a line of stars `*` above and below the title.
- Move the `END` up, between two `PRINT` lines. Which lines still run?

## New words

- [`PRINT`](../../reference/entries/print.md) writes text in the window.
- [`'`](../../reference/entries/rem.md) starts a comment, which the computer skips.
- [`END`](../../reference/entries/end.md) ends the program, once a key is pressed.

Next: [2. Variables](02-variables.md)
