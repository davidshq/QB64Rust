# 8. Your own words

In this chapter you split the game into named pieces. The game does just what it did in chapter 7, but each part
is easy to find and change.

## SUB: a name for some lines

The program of chapter 7 is one long list. To find the part that draws a gem, you read it all. A
[`SUB`](../../reference/entries/sub.md) gives a few lines a name of your own. After that, the name is a new
statement, used like `PRINT`:

<!-- begin generated: tutorial:c08-sub -->
```qb64
OPTION _EXPLICIT
SayHello "Sam"
SayHello "Ada"
PRINT "Twice 21 is"; Twice(21)
END

' Greets one person by name.
SUB SayHello (who AS STRING)
    PRINT "Hello, " + who + "!"
END SUB

' Gives a number doubled.
FUNCTION Twice% (n AS INTEGER)
    Twice = n * 2
END FUNCTION
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
Hello, Sam!
Hello, Ada!
Twice 21 is 42

Press any key to continue
```
<!-- end generated -->

`SayHello "Sam"` runs the lines of `SayHello`, with `who` holding `"Sam"`. `who` is a
[parameter](../../reference/glossary.md): a variable of the `SUB` that gets its value from the line that calls
it. The second call runs the same lines again with `"Ada"`.

[`FUNCTION`](../../reference/entries/function.md) is the same, but it gives back a value, as `LEN` and `UCASE$`
do. Inside, assigning to the function's own name sets the value it gives: `Twice = n * 2`. The `%` at the end of
`Twice%` says that the value is an `INTEGER`. A function that gives a string has a name ending in `$`, as `INKEY$`
does. The call may leave the `%` out.

The `SUB`s and `FUNCTION`s go after the main program and its `DATA` lines. The program starts at the top, as
always, and a `SUB` runs only when it is called.

## Variables inside and outside

A variable made with `DIM` inside a `SUB` belongs to that `SUB` alone. It is made new each time the `SUB` runs,
and no other part of the program can see it. So two `SUB`s can each have a variable called `r` without getting in
each other's way.

The maze and the player's place are needed everywhere. `DIM SHARED` at the top of the program makes a variable
that every `SUB` and `FUNCTION` can see:

```qb64
DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED row AS INTEGER
DIM SHARED col AS INTEGER
```

A `CONST` at the top can be seen everywhere too.

## The game in pieces

With the pieces named, the main loop reads almost like a description of the game:

```qb64
DO
    DrawMap
    k = WaitForKey$
```

Each arrow key calls `MovePlayer` with a step of one row or one column:

```qb64
CASE KEY_UP
    MovePlayer -1, 0
```

`MovePlayer` asks `CanWalk` whether the tile there can be walked on, and moves only if it can:

```qb64
FUNCTION CanWalk% (r AS INTEGER, c AS INTEGER)
    CanWalk = tile(r, c) <> "#"
END FUNCTION
```

A comparison such as `tile(r, c) <> "#"` is itself a value: -1 when it is true and 0 when it is false. `IF` takes
any value other than 0 as true. So `IF CanWalk(row + rowStep, col + colStep) THEN` reads just as it sounds. See
[true and false](../../reference/glossary.md).

`DrawCircle` draws a filled circle in a tile, for both the gems and the player. Its last parameter is a color, of
the type [`_UNSIGNED LONG`](../../reference/entries/_unsigned.md). That is the type `_RGB32` gives: a whole number
big enough for every color. The middle of a tile is worked out with `\`, the
[division of whole numbers](../../reference/chapters/numeric-semantics.md), since `x` and `y` hold whole numbers.

## The whole program

The test pressed the same keys as in chapter 7, and the window ended the same, pixel for pixel:

<!-- begin generated: tutorial:c08-maze -->
```qb64
' Gem Hunt, chapter 8: the maze of chapter 7, in named pieces. Esc ends.
OPTION _EXPLICIT
CONST TILE = 32, COLUMNS = 15, ROWS = 11
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST DOOR_COLOR = _RGB32(150, 90, 40)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)
DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED row AS INTEGER
DIM SHARED col AS INTEGER
DIM k AS STRING

LoadMap
SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"

DO
    DrawMap
    k = WaitForKey$
    IF LEN(k) = 2 THEN
        SELECT CASE ASC(k, 2)
            CASE KEY_UP
                MovePlayer -1, 0
            CASE KEY_DOWN
                MovePlayer 1, 0
            CASE KEY_LEFT
                MovePlayer 0, -1
            CASE KEY_RIGHT
                MovePlayer 0, 1
        END SELECT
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

' Reads the maze from the DATA lines, and finds where the player starts.
SUB LoadMap
    DIM mapLine AS STRING
    DIM r AS INTEGER
    DIM c AS INTEGER
    FOR r = 1 TO ROWS
        READ mapLine
        FOR c = 1 TO COLUMNS
            tile(r, c) = MID$(mapLine, c, 1)
            IF tile(r, c) = "P" THEN
                row = r
                col = c
                tile(r, c) = "."
            END IF
        NEXT
    NEXT
END SUB

' Draws the whole window: every tile, the player, and the line of help at the bottom.
SUB DrawMap
    DIM r AS INTEGER
    DIM c AS INTEGER
    CLS
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            DrawTile r, c
        NEXT
    NEXT
    DrawCircle row, col, 12, PLAYER_COLOR
    _PRINTSTRING (8, ROWS * TILE + 8), "Arrow keys walk. Esc ends."
END SUB

' Draws the tile at row r, column c.
SUB DrawTile (r AS INTEGER, c AS INTEGER)
    DIM x AS INTEGER
    DIM y AS INTEGER
    x = (c - 1) * TILE
    y = (r - 1) * TILE
    SELECT CASE tile(r, c)
        CASE "#"
            LINE (x, y)-(x + TILE - 1, y + TILE - 1), WALL_COLOR, BF
        CASE "*"
            DrawCircle r, c, 8, GEM_COLOR
        CASE "D"
            LINE (x + 4, y)-(x + TILE - 5, y + TILE - 1), DOOR_COLOR, BF
    END SELECT
END SUB

' Draws a filled circle in the middle of the tile at row r, column c.
SUB DrawCircle (r AS INTEGER, c AS INTEGER, radius AS INTEGER, shade AS _UNSIGNED LONG)
    DIM x AS INTEGER
    DIM y AS INTEGER
    x = (c - 1) * TILE + TILE \ 2
    y = (r - 1) * TILE + TILE \ 2
    CIRCLE (x, y), radius, shade
    PAINT (x, y), shade
END SUB

' Waits for a key, and gives it.
FUNCTION WaitForKey$
    DIM k AS STRING
    DO
        k = INKEY$
        _LIMIT 30
    LOOP WHILE k = ""
    WaitForKey$ = k
END FUNCTION

' True when the player may walk onto the tile at row r, column c.
FUNCTION CanWalk% (r AS INTEGER, c AS INTEGER)
    CanWalk = tile(r, c) <> "#"
END FUNCTION

' Moves the player by a number of rows and columns, unless a wall is in the way.
SUB MovePlayer (rowStep AS INTEGER, colStep AS INTEGER)
    IF CanWalk(row + rowStep, col + colStep) THEN
        row = row + rowStep
        col = col + colStep
    END IF
END SUB
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after the 13 keys of its script, `c08-maze.keys`.
<!-- end generated -->

## Try it yourself

- Write a `SUB DrawStatus` that prints the line at the bottom of the window, and call it from `DrawMap`.
- Add a `FUNCTION IsGem% (r AS INTEGER, c AS INTEGER)` that is true when the tile is a gem.
- Make the gems bigger. How many lines did you change?

## New words

- [`SUB`](../../reference/entries/sub.md) … [`END SUB`](../../reference/entries/sub.md) names some lines, and
  calling its name runs them.
- [`FUNCTION`](../../reference/entries/function.md) … [`END FUNCTION`](../../reference/entries/function.md) does
  the same, and gives back a value.
- [`DIM SHARED`](../../reference/entries/shared.md) makes a variable every `SUB` and `FUNCTION` can see.
- [`_UNSIGNED LONG`](../../reference/entries/_unsigned.md) is the type of a whole number that holds a color.
  [`LONG`](../../reference/entries/long.md) on its own is a whole number with a sign.

Back: [7. The map](07-the-map.md). Next: [9. Gems and the door](09-gems-and-the-door.md)
