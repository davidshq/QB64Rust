# 2. Variables

In this chapter the game asks for your name and how many gems you will hunt for, and answers with both.

## A name for a value

A program needs to remember things: your name, your score, where you stand in the maze. It keeps each one in a
[variable](../../reference/glossary.md), a value with a name. This line makes a variable called `playerName`
that holds a string:

```qb64
DIM playerName AS STRING
```

[`DIM`](../../reference/entries/dim.md) makes a variable, and `AS` says what kind of value it holds, its
[type](../../reference/glossary.md). [`STRING`](../../reference/entries/string.md) is the type for text.

A program that asks for your name and greets you:

<!-- begin generated: tutorial:c02-name -->
```qb64
OPTION _EXPLICIT
DIM playerName AS STRING
PRINT "What is your name?"
LINE INPUT playerName
PRINT "Hello, " + playerName + "!"
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
What is your name?
Sam
Hello, Sam!

Press any key to continue
```
<!-- end generated -->

[`LINE INPUT`](../../reference/entries/line-input.md) waits while you type, until you press Enter. What you typed
goes into the variable. The test above typed `Sam`. When you run the program, type your own name.

In the last `PRINT`, the `+` joins strings together, so `"Hello, " + playerName + "!"` becomes `Hello, Sam!`.
Notice that `playerName` has no quotes: it means the value in the variable, not the word "playerName".

## Declare every variable

The first line, [`OPTION _EXPLICIT`](../../reference/entries/option.md), asks the compiler to check that every
variable was made with `DIM` before it is used. Without it, a misspelled name such as `gmes` would quietly become
a new variable that holds 0, and the score would come out as 0. With it, the compiler stops at the misspelling and
names it. Every program from here on starts with this line.

## Numbers

A variable of the type [`INTEGER`](../../reference/entries/integer.md) holds a whole number. These lines read a
number and work out a score from it:

```qb64
INPUT "How many gems will you hunt for"; gems
points = gems * 10
```

[`INPUT`](../../reference/entries/input.md) is like `LINE INPUT`, but it reads a number into a number variable.
With a semicolon after the question, it adds a question mark to it. The second line is an assignment: it works
out `gems * 10` and puts the result in `points`. In a program, `*` means times and `/` means divided by. `+` and
`-` add and subtract.

## Printing several things on one line

A semicolon `;` in a `PRINT` puts the next thing straight after the last one, on the same line:

```qb64
PRINT "Each gem is worth 10 points, so"; gems; "gems are worth"; points; "points."
```

`PRINT` writes a number with a space after it, and a space before it where a minus sign would go. That is why
there are spaces around `5` and `50` in the window below, though the strings have none at their ends.

## The whole program

<!-- begin generated: tutorial:c02-gems -->
```qb64
' Gem Hunt, chapter 2: the player's name and the size of the hunt.
OPTION _EXPLICIT
DIM playerName AS STRING
DIM gems AS INTEGER
DIM points AS INTEGER

PRINT "G E M   H U N T"
PRINT
LINE INPUT "What is your name? ", playerName
INPUT "How many gems will you hunt for"; gems
points = gems * 10
PRINT
PRINT "Good luck, " + playerName + "."
PRINT "Each gem is worth 10 points, so"; gems; "gems are worth"; points; "points."
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
G E M   H U N T

What is your name? Sam
How many gems will you hunt for? 5

Good luck, Sam.
Each gem is worth 10 points, so 5 gems are worth 50 points.

Press any key to continue
```
<!-- end generated -->

## Try it yourself

- Ask how many lives the player wants, and print it.
- Make each gem worth 25 points.
- Type a word instead of a number when the program asks how many gems. What happens?

## New words

- [`OPTION _EXPLICIT`](../../reference/entries/option.md) makes the compiler check that every variable is
  declared.
- [`DIM … AS`](../../reference/entries/dim.md) makes a variable of a type.
- [`STRING`](../../reference/entries/string.md) is the type for text, and
  [`INTEGER`](../../reference/entries/integer.md) the type for whole numbers.
- [`LINE INPUT`](../../reference/entries/line-input.md) reads a line of text into a variable.
- [`INPUT`](../../reference/entries/input.md) reads a number into a variable.
- `+`, `-`, `*` and `/` are [operators](../../reference/glossary.md): they add, subtract, multiply and divide.
  `+` also joins strings.

Back: [1. Your first program](01-first-program.md). Next: [3. Decisions](03-decisions.md)
