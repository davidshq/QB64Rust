# 9. Gems and the door

In this chapter the maze becomes a game you can win: pick up every gem, and the door opens.

## Values that belong together

The player now has three things to remember: a row, a column and a count of moves. A
[`TYPE`](../../reference/entries/type.md) puts them together under one name, as a
[user type](../../reference/glossary.md):

<!-- begin generated: tutorial:c09-type -->
```qb64
OPTION _EXPLICIT
TYPE PlayerState
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
END TYPE
DIM player AS PlayerState

player.row = 2
player.col = 3
player.moves = 0

player.col = player.col + 1
player.moves = player.moves + 1

PRINT "The player stands at row"; player.row; "column"; player.col
PRINT "Moves so far: " + _TOSTR$(player.moves)
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
The player stands at row 2 column 4
Moves so far: 1

Press any key to continue
```
<!-- end generated -->

`TYPE PlayerState` … `END TYPE` describes the parts, and `DIM player AS PlayerState` makes a variable of that type.
A dot picks out a part: `player.row`, `player.moves`. One `DIM SHARED player AS PlayerState` then gives every
`SUB` the whole player.

[`_TOSTR$`](../../reference/entries/_tostr-str.md) turns a number into a string, with no space in front, so that
it can be joined to other strings with `+`.

## Picking up a gem

`LoadMap` counts the gems as it reads the maze, in `gemsLeft`. When the player steps onto a gem, `MovePlayer`
puts floor in its tile, so that it is no longer drawn, and counts it off:

```qb64
IF tile(player.row, player.col) = "*" THEN
    tile(player.row, player.col) = "."
    gemsLeft = gemsLeft - 1
END IF
```

The same `SUB` counts every move the player makes, and the main loop shows both counts at the bottom of the
window.

## The door

The door is shut while any gem is left. `CanWalk` now has three answers:

```qb64
SELECT CASE tile(r, c)
    CASE "#"
        CanWalk = 0
    CASE "D"
        CanWalk = (gemsLeft = 0)
    CASE ELSE
        CanWalk = -1
END SELECT
```

`CASE ELSE` catches every value the other `CASE`s did not. `(gemsLeft = 0)` is true, -1, only when no gem is
left. `DrawTile` shows the change: a shut door is a filled box, and an open one only its frame, drawn with `B` in
place of `BF`.

## Winning

The main loop now ends in two ways: Esc, or the player standing on the door:

```qb64
LOOP UNTIL k = CHR$(KEY_ESC) OR tile(player.row, player.col) = "D"
```

After the loop, the program asks which one happened. If it was the door, it shows the count of moves and waits for
Esc.

## The whole program

The test played the maze to the door, in 79 moves, and the window ended on "You won":

<!-- begin generated: tutorial:c09-level -->
```qb64
' Gem Hunt, chapter 9: one whole maze. Collect every gem, and the door opens. Esc gives up.
OPTION _EXPLICIT
CONST TILE = 32, COLUMNS = 15, ROWS = 11
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST DOOR_COLOR = _RGB32(150, 90, 40)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)

TYPE PlayerState
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
END TYPE

DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED player AS PlayerState
DIM SHARED gemsLeft AS INTEGER
DIM k AS STRING

LoadMap
SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"

DO
    DrawMap
    _PRINTSTRING (8, ROWS * TILE + 8), "Gems left: " + _TOSTR$(gemsLeft) + "   Moves: " + _TOSTR$(player.moves)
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
LOOP UNTIL k = CHR$(KEY_ESC) OR tile(player.row, player.col) = "D"

IF tile(player.row, player.col) = "D" THEN
    DrawMap
    _PRINTSTRING (8, ROWS * TILE + 8), "You won in " + _TOSTR$(player.moves) + " moves! Press Esc."
    DO
        k = WaitForKey$
    LOOP UNTIL k = CHR$(KEY_ESC)
END IF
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

' Reads the maze from the DATA lines, finds where the player starts, and counts the gems.
SUB LoadMap
    DIM mapLine AS STRING
    DIM r AS INTEGER
    DIM c AS INTEGER
    gemsLeft = 0
    player.moves = 0
    FOR r = 1 TO ROWS
        READ mapLine
        FOR c = 1 TO COLUMNS
            tile(r, c) = MID$(mapLine, c, 1)
            IF tile(r, c) = "P" THEN
                player.row = r
                player.col = c
                tile(r, c) = "."
            END IF
            IF tile(r, c) = "*" THEN gemsLeft = gemsLeft + 1
        NEXT
    NEXT
END SUB

' Draws every tile and the player.
SUB DrawMap
    DIM r AS INTEGER
    DIM c AS INTEGER
    CLS
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            DrawTile r, c
        NEXT
    NEXT
    DrawCircle player.row, player.col, 12, PLAYER_COLOR
END SUB

' Draws the tile at row r, column c. The door is a filled box while it is shut, and only its frame once it is open.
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
            IF gemsLeft = 0 THEN
                LINE (x + 4, y)-(x + TILE - 5, y + TILE - 1), DOOR_COLOR, B
            ELSE
                LINE (x + 4, y)-(x + TILE - 5, y + TILE - 1), DOOR_COLOR, BF
            END IF
    END SELECT
END SUB

' Draws a filled circle in the middle of the tile at row r, column c.
SUB DrawCircle (r AS INTEGER, c AS INTEGER, radius AS INTEGER, shade AS _UNSIGNED LONG)
    DIM x AS INTEGER
    DIM y AS INTEGER
    x = (c - 1) * TILE + TILE / 2
    y = (r - 1) * TILE + TILE / 2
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

' True when the player may walk onto the tile at row r, column c: not a wall, and not the door while it is shut.
FUNCTION CanWalk% (r AS INTEGER, c AS INTEGER)
    SELECT CASE tile(r, c)
        CASE "#"
            CanWalk = 0
        CASE "D"
            CanWalk = (gemsLeft = 0)
        CASE ELSE
            CanWalk = -1
    END SELECT
END FUNCTION

' Moves the player, counts the move, and picks up a gem the player steps on.
SUB MovePlayer (rowStep AS INTEGER, colStep AS INTEGER)
    IF CanWalk(player.row + rowStep, player.col + colStep) THEN
        player.row = player.row + rowStep
        player.col = player.col + colStep
        player.moves = player.moves + 1
        IF tile(player.row, player.col) = "*" THEN
            tile(player.row, player.col) = "."
            gemsLeft = gemsLeft - 1
        END IF
    END IF
END SUB
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after the 80 keys of its script, `c09-level.keys`.
<!-- end generated -->

## Try it yourself

- Show "The door is open!" at the bottom of the window once the last gem is picked up.
- Add a gem to the maze. Does the door still wait for it?
- Count the times the player walks into a wall, and show the count when they win.

## New words

- [`TYPE`](../../reference/entries/type.md) … [`END TYPE`](../../reference/entries/type.md) describes a user type,
  whose parts a dot picks out.
- [`CASE ELSE`](../../reference/entries/select-case.md) catches what no other `CASE` did.
- [`_TOSTR$`](../../reference/entries/_tostr-str.md) turns a number into a string.

Back: [8. Your own words](08-your-own-words.md). Next: [10. Mazes and a best score](10-levels-and-a-best-score.md)
