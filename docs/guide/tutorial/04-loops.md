# 4. Loops

In this chapter you write your first game: walk along a corridor to a gem, one step at a time.

## Doing something a number of times

A game repeats the same few things again and again: show the maze, read a key, move. A
[loop](../../reference/glossary.md) runs lines more than once. [`FOR`](../../reference/entries/for.md) runs them
a set number of times:

```qb64
FOR n = 1 TO 5
    PRINT "Step"; n
NEXT
```

The first time round, `n` is 1. At [`NEXT`](../../reference/entries/for.md), `n` goes up by one, and the lines
run again, until `n` has been 5.

## Doing something while a condition holds

[`DO WHILE`](../../reference/entries/do.md) runs lines as long as a condition is true. It checks the condition
before each time round:

```qb64
DO WHILE gems > 0
    PRINT "Gems left:"; gems
    gems = gems - 1
LOOP
```

The line `gems = gems - 1` takes the value of `gems`, subtracts 1, and puts the result back. Without it, `gems`
would stay at 3, and the loop would never end.

Both loops in one program:

<!-- begin generated: tutorial:c04-count -->
```qb64
OPTION _EXPLICIT
DIM n AS INTEGER
DIM gems AS INTEGER

FOR n = 1 TO 5
    PRINT "Step"; n
NEXT

gems = 3
DO WHILE gems > 0
    PRINT "Gems left:"; gems
    gems = gems - 1
LOOP
PRINT "All gems found."
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
Step 1
Step 2
Step 3
Step 4
Step 5
Gems left: 3
Gems left: 2
Gems left: 1
All gems found.

Press any key to continue
```
<!-- end generated -->

## Until something happens

A game does not know in advance how many moves the player will take. It goes on until something happens. A
[`DO`](../../reference/entries/do.md) … [`LOOP UNTIL`](../../reference/entries/do.md) runs its lines, then checks
the condition, and stops when it is true:

```qb64
DO
LOOP UNTIL position = gemAt
```

[`EXIT DO`](../../reference/entries/exit.md) leaves a `DO` loop at once, from anywhere inside it. The game uses it
when the player types `Q` to quit:

```qb64
IF answer = "Q" THEN EXIT DO
```

## Drawing with text

The corridor is drawn with characters: `@` is the player, `.` the floor and `*` the gem.
[`STRING$`](../../reference/entries/string-str.md) makes a string of one character repeated, so
`STRING$(3, ".")` is `...`. The line that draws the corridor joins the pieces with `+`:

```qb64
PRINT "|" + STRING$(position - 1, ".") + "@" + STRING$(gemAt - position - 1, ".") + "*|"
```

When the player stands at 1, there is no floor behind (`STRING$(0, ".")` is empty), and 6 dots ahead.

## The whole program

The player answers `R` to step right and `L` to step left. The `AND` in the `ELSEIF` keeps the player from walking
off the left end of the corridor. The test typed some steps, a wrong letter and a step back, and reached the gem:

<!-- begin generated: tutorial:c04-corridor -->
```qb64
' Gem Hunt, chapter 4: walk along a corridor to the gem.
OPTION _EXPLICIT
DIM position AS INTEGER
DIM gemAt AS INTEGER
DIM moves AS INTEGER
DIM answer AS STRING

position = 1
gemAt = 8
moves = 0
DO
    ' Draw the corridor: the floor behind, the player, the floor ahead, the gem.
    PRINT "|" + STRING$(position - 1, ".") + "@" + STRING$(gemAt - position - 1, ".") + "*|"
    LINE INPUT "L, R or Q? ", answer
    answer = UCASE$(answer)
    IF answer = "Q" THEN EXIT DO
    IF answer = "R" THEN
        position = position + 1
        moves = moves + 1
    ELSEIF answer = "L" AND position > 1 THEN
        position = position - 1
        moves = moves + 1
    END IF
LOOP UNTIL position = gemAt

IF position = gemAt THEN
    PRINT "You found the gem in"; moves; "moves!"
ELSE
    PRINT "You leave the corridor without the gem."
END IF
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
|@......*|
L, R or Q? r
|.@.....*|
L, R or Q? r
|..@....*|
L, R or Q? r
|...@...*|
L, R or Q? l
|..@....*|
L, R or Q? x
|..@....*|
L, R or Q? r
|...@...*|
L, R or Q? r
|....@..*|
L, R or Q? r
|.....@.*|
L, R or Q? r
|......@*|
L, R or Q? r
You found the gem in 9 moves!

Press any key to continue
```
<!-- end generated -->

## Try it yourself

- Make the corridor longer, with the gem at 15.
- Count the answers that were not `L`, `R` or `Q`, and print how many there were at the end.
- Print how many steps are left to the gem, under the corridor.

## New words

- [`FOR … TO`](../../reference/entries/for.md) and [`NEXT`](../../reference/entries/for.md) run lines a set
  number of times.
- [`DO`](../../reference/entries/do.md) and [`LOOP`](../../reference/entries/do.md) run lines again and again.
  [`WHILE`](../../reference/entries/do.md) after `DO` checks a condition before each time round, and
  [`UNTIL`](../../reference/entries/do.md) after `LOOP` checks one after.
- [`EXIT DO`](../../reference/entries/exit.md) leaves a `DO` loop.
- [`STRING$`](../../reference/entries/string-str.md) makes a string of one character repeated.

Back: [3. Decisions](03-decisions.md). Next: [5. A window](05-a-window.md)
