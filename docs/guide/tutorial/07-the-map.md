# 7. The map

In this chapter the program reads a whole maze from lines of text, draws it, and lets the walls stop the player.

## Many values under one name

A maze of 15 columns and 11 rows has 165 tiles. A variable for each would be 165 variables. An
[array](../../reference/glossary.md) is one name for many values of the same type, each found by a number:

<!-- begin generated: tutorial:c07-array -->
```qb64
OPTION _EXPLICIT
DIM gemName(1 TO 3) AS STRING
DIM i AS INTEGER

gemName(1) = "ruby"
gemName(2) = "diamond"
gemName(3) = "sapphire"

FOR i = 1 TO 3
    PRINT "Gem"; i; "is a " + gemName(i) + "."
NEXT
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
Gem 1 is a ruby.
Gem 2 is a diamond.
Gem 3 is a sapphire.

Press any key to continue
```
<!-- end generated -->

`DIM gemName(1 TO 3) AS STRING` makes three strings, `gemName(1)` to `gemName(3)`. The number in the parentheses
is called a [subscript](../../reference/glossary.md), and it can be a variable: inside the `FOR` loop,
`gemName(i)` is a different gem each time round. See [`DIM`](../../reference/entries/dim.md) for the rules.

## A grid of tiles

An array can have two subscripts, a row and a column, like the squares of a chessboard. This makes a grid of 3
rows and 5 columns:

```qb64
DIM tile(1 TO 3, 1 TO 5) AS STRING
```

`tile(2, 4)` is the tile in row 2, column 4.

## Reading the map from DATA lines

Typing `tile(1, 1) = "#"` 165 times would be no fun. The maze is written in the program as it looks, one line of
text for each row, on [`DATA`](../../reference/entries/data.md) lines:

```qb64
DATA "#####"
DATA "#*.*#"
DATA "#####"
```

`#` is a wall, `.` floor and `*` a gem. [`READ`](../../reference/entries/read.md) takes the next value from the
`DATA` lines and puts it in a variable. The first `READ` gets the first line, the next `READ` the second, and so
on. The `DATA` lines go at the end of the program, after `END`: they are never run, only read.

[`MID$`](../../reference/entries/mid-str.md)`(mapLine, c, 1)` gives one character of `mapLine`: the one at
position `c`. So a loop inside a loop fills the grid: the outer `FOR` goes down the rows, and for each row, the
inner `FOR` goes across its columns:

<!-- begin generated: tutorial:c07-grid -->
```qb64
OPTION _EXPLICIT
DIM tile(1 TO 3, 1 TO 5) AS STRING
DIM mapLine AS STRING
DIM r AS INTEGER
DIM c AS INTEGER
DIM gems AS INTEGER

FOR r = 1 TO 3
    READ mapLine
    PRINT mapLine
    FOR c = 1 TO 5
        tile(r, c) = MID$(mapLine, c, 1)
        IF tile(r, c) = "*" THEN gems = gems + 1
    NEXT
NEXT
PRINT "This map has"; gems; "gems."
PRINT "The tile at row 2, column 4 is " + tile(2, 4)
END

DATA "#####"
DATA "#*.*#"
DATA "#####"
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
#####
#*.*#
#####
This map has 2 gems.
The tile at row 2, column 4 is *

Press any key to continue
```
<!-- end generated -->

`gems` was never given a value before `gems = gems + 1`. A number variable starts at 0, so it counts from 0.

## Drawing the maze

The game reads its maze the same way, 11 lines of 15 characters. Two more characters: `D` is the door, and `P`
where the player starts. When the program finds the `P`, it remembers its row and column, and puts floor there.

To draw, the program goes through the grid with the same two loops, and draws each tile at its pixel. A
`SELECT CASE` picks how by the tile's character:

```qb64
SELECT CASE tile(r, c)
    CASE "#"
        LINE (x, y)-(x + TILE - 1, y + TILE - 1), WALL_COLOR, BF
```

Floor has no `CASE`, so nothing is drawn there, and it stays black.

## Walls that stop the player

In chapter 6, the `IF`s inside each `CASE` knew where the walls were. Now the walls are in the map, so the
program asks the map. First it works out where the key would take the player, in `newRow` and `newCol`. Then it
moves there only if that tile is not a wall:

```qb64
IF tile(newRow, newCol) <> "#" THEN
    row = newRow
    col = newCol
END IF
```

The maze has a wall all the way round, so the player can never step outside the grid.

## The whole program

The test walked right into a wall, then down and left, then pressed Esc:

<!-- begin generated: tutorial:c07-maze -->
```qb64
' Gem Hunt, chapter 7: a maze read from DATA lines. The walls stop the player. Esc ends.
OPTION _EXPLICIT
CONST TILE = 32, COLUMNS = 15, ROWS = 11
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST DOOR_COLOR = _RGB32(150, 90, 40)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)
DIM tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM mapLine AS STRING
DIM r AS INTEGER
DIM c AS INTEGER
DIM x AS INTEGER
DIM y AS INTEGER
DIM row AS INTEGER
DIM col AS INTEGER
DIM newRow AS INTEGER
DIM newCol AS INTEGER
DIM k AS STRING

' Read the maze: one DATA line for each row, one character for each tile.
FOR r = 1 TO ROWS
    READ mapLine
    FOR c = 1 TO COLUMNS
        tile(r, c) = MID$(mapLine, c, 1)
        IF tile(r, c) = "P" THEN
            ' The player starts here. Under the player is floor.
            row = r
            col = c
            tile(r, c) = "."
        END IF
    NEXT
NEXT

SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"

DO
    ' Draw every tile of the maze, then the player.
    CLS
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            x = (c - 1) * TILE
            y = (r - 1) * TILE
            SELECT CASE tile(r, c)
                CASE "#"
                    LINE (x, y)-(x + TILE - 1, y + TILE - 1), WALL_COLOR, BF
                CASE "*"
                    CIRCLE (x + TILE / 2, y + TILE / 2), 8, GEM_COLOR
                    PAINT (x + TILE / 2, y + TILE / 2), GEM_COLOR
                CASE "D"
                    LINE (x + 4, y)-(x + TILE - 5, y + TILE - 1), DOOR_COLOR, BF
            END SELECT
        NEXT
    NEXT
    x = (col - 1) * TILE
    y = (row - 1) * TILE
    CIRCLE (x + TILE / 2, y + TILE / 2), 12, PLAYER_COLOR
    PAINT (x + TILE / 2, y + TILE / 2), PLAYER_COLOR
    _PRINTSTRING (8, ROWS * TILE + 8), "Arrow keys walk. Esc ends."

    DO
        k = INKEY$
        _LIMIT 30
    LOOP WHILE k = ""

    ' Work out where the key would take the player.
    newRow = row
    newCol = col
    IF LEN(k) = 2 THEN
        SELECT CASE ASC(k, 2)
            CASE KEY_UP
                newRow = row - 1
            CASE KEY_DOWN
                newRow = row + 1
            CASE KEY_LEFT
                newCol = col - 1
            CASE KEY_RIGHT
                newCol = col + 1
        END SELECT
    END IF

    ' Go there, unless it is a wall.
    IF tile(newRow, newCol) <> "#" THEN
        row = newRow
        col = newCol
    END IF
LOOP UNTIL k = CHR$(KEY_ESC)
SYSTEM

DATA "###############"
DATA "#P....#.......#"
DATA "#.###.#.#####.#"
DATA "#.#*..#.#...#.#"
DATA "#.#####.#.#.#.#"
DATA "#.......#.#*..#"
DATA "#####.###.#####"
DATA "#*..#.....#...#"
DATA "#.#.#####.#.#D#"
DATA "#.#...*.....#.#"
DATA "###############"
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after the 13 keys of its script, `c07-maze.keys`.
<!-- end generated -->

## Try it yourself

- Draw your own maze. Keep a wall all round, 15 characters on each line and 11 lines.
- Give the floor a color of its own, with a `CASE "."`.
- The player walks over the gems without picking them up. Make a gem vanish when the player steps on it, by
  putting `"."` in its tile.

## New words

- [`DIM`](../../reference/entries/dim.md) with `(1 TO 3)` makes an array, and with `(1 TO 3, 1 TO 5)` a grid.
- [`DATA`](../../reference/entries/data.md) holds values in the program, and
  [`READ`](../../reference/entries/read.md) takes them one by one.
- [`MID$`](../../reference/entries/mid-str.md) gives part of a string.

Back: [6. Keys](06-keys.md). Next: [8. Your own words](08-your-own-words.md)
