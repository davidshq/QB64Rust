# 10. Mazes and a best score

In this chapter you finish Gem Hunt: three mazes, a title screen, and a file that keeps your best count for each
maze from one game to the next.

## More than one maze

Each maze is 11 `DATA` lines, as before, with a [label](../../reference/glossary.md) in front: `Maze1:`,
`Maze2:`, `Maze3:`. A label is a name followed by a colon that marks a place in the program.
[`RESTORE`](../../reference/entries/restore.md) makes the next `READ` start at a label's `DATA`:

```qb64
SELECT CASE n
    CASE 1
        RESTORE Maze1
    CASE 2
        RESTORE Maze2
```

So `LoadMaze 2` reads the second maze, whichever maze was read before.

## Playing one maze

The loop that plays a maze moves into a `FUNCTION`, `PlayMaze`. It gives true when the player leaves by the door,
and false when they press Esc. [`EXIT FUNCTION`](../../reference/entries/exit.md) leaves a function at once.
`PlayMaze` was not given a value before it, so it gives 0, false:

```qb64
IF k = CHR$(KEY_ESC) THEN EXIT FUNCTION
```

The main program plays the mazes in order, and keeps the fewest moves for each in the array `best`:

```qb64
DO WHILE maze <= MAZES AND gaveUp = 0
    LoadMaze maze
    IF PlayMaze THEN
        IF best(maze) = 0 OR player.moves < best(maze) THEN best(maze) = player.moves
```

A best of 0 means the maze has not been finished yet.

## Keeping the best counts in a file

Variables are lost when the program ends. To keep the best counts until the next game, the program writes them to
a file, and reads them back when it starts. A small program shows how:

<!-- begin generated: tutorial:c10-save -->
```qb64
OPTION _EXPLICIT
DIM f AS INTEGER
DIM best AS INTEGER

' Write a number to a file.
f = FREEFILE
OPEN "best.txt" FOR OUTPUT AS #f
PRINT #f, 42
CLOSE #f

' Read it back, if the file is there.
IF _FILEEXISTS("best.txt") THEN
    f = FREEFILE
    OPEN "best.txt" FOR INPUT AS #f
    INPUT #f, best
    CLOSE #f
    PRINT "The best count in the file is"; best
END IF
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
The best count in the file is 42

Press any key to continue
```
<!-- end generated -->

- [`OPEN`](../../reference/entries/open.md) opens a file by its name. `FOR OUTPUT` makes a new file to write,
  and replaces one of that name. `FOR INPUT` reads one that is there.
- The file gets a number, and every statement that uses the file names that number after a `#`.
  [`FREEFILE`](../../reference/entries/freefile.md) gives a number no other open file has.
- [`PRINT #`](../../reference/entries/print.md) writes to the file as `PRINT` writes to the window, and
  [`INPUT #`](../../reference/entries/input.md) reads a number back.
- [`CLOSE`](../../reference/entries/close.md) finishes with the file, so that everything written is saved.
- [`_FILEEXISTS`](../../reference/entries/_fileexists.md) is true when a file of that name is there. The first
  time the game runs, there is no file yet, and opening one `FOR INPUT` would stop the program with an error.

The game does the same in `LoadBest` and `SaveBest`, with one line for each maze, in a file called
`gemhunt.txt` beside the program.

## Play again

After the last maze, or after Esc, the game shows the best counts and asks "Play again? (Y/N)". The outer `DO`
loop goes back to the title screen until the answer is `N`.

## The whole program

The test started with a file that held 100, 10 and 0: a best of 100 moves for maze 1, 10 for maze 2, and maze 3
not finished. It played all three mazes, in 79, 112 and 88 moves, and answered `N`. The window ended on the list
of best counts: 79 for maze 1, which beat 100; 10 for maze 2, which 112 did not beat; and 88 for maze 3.

<!-- begin generated: tutorial:c10-gem-hunt -->
```qb64
' Gem Hunt, the finished game: three mazes, and the best count of each kept in a file.
OPTION _EXPLICIT
CONST TILE = 32, COLUMNS = 15, ROWS = 11, MAZES = 3
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST DOOR_COLOR = _RGB32(150, 90, 40)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)
CONST BEST_FILE = "gemhunt.txt"

TYPE PlayerState
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
END TYPE

DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED player AS PlayerState
DIM SHARED gemsLeft AS INTEGER
DIM SHARED best(1 TO MAZES) AS INTEGER
DIM maze AS INTEGER
DIM gaveUp AS INTEGER
DIM k AS STRING

SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"
LoadBest

DO
    ' The title screen.
    CLS
    _PRINTSTRING (40, 48), "G E M   H U N T"
    _PRINTSTRING (40, 88), "Collect every gem, then leave by the door."
    _PRINTSTRING (40, 108), "Arrow keys walk. Esc gives up."
    ShowBest 148
    _PRINTSTRING (40, 248), "Press a key to start."
    k = WaitForKey$

    ' Play the mazes in order, until the last one is done or the player gives up.
    maze = 1
    gaveUp = 0
    DO WHILE maze <= MAZES AND gaveUp = 0
        LoadMaze maze
        IF PlayMaze THEN
            IF best(maze) = 0 OR player.moves < best(maze) THEN best(maze) = player.moves
            maze = maze + 1
        ELSE
            gaveUp = -1
        END IF
    LOOP
    SaveBest

    ' The end of a game.
    CLS
    IF gaveUp THEN
        _PRINTSTRING (40, 48), "You gave up in maze " + _TOSTR$(maze) + "."
    ELSE
        _PRINTSTRING (40, 48), "You found every gem in every maze!"
    END IF
    ShowBest 88
    _PRINTSTRING (40, 188), "Play again? (Y/N)"
    DO
        k = UCASE$(WaitForKey$)
    LOOP UNTIL k = "Y" OR k = "N"
LOOP UNTIL k = "N"
SYSTEM

Maze1:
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
Maze2:
DATA "###############"
DATA "#P..#....*....#"
DATA "#.#.#.#####.#.#"
DATA "#.#...#...#.#.#"
DATA "#.#####.#.#.#.#"
DATA "#*......#...#*#"
DATA "#######.#####.#"
DATA "#.....#.....#.#"
DATA "#.###.#####.#.#"
DATA "#*..#.......#D#"
DATA "###############"
Maze3:
DATA "###############"
DATA "#.....*.......#"
DATA "#.#####.#####.#"
DATA "#.#...#.#...#.#"
DATA "#.#.#.#.#.#.#.#"
DATA "#P..#*..#.#*..#"
DATA "#####.###.#####"
DATA "#D....#...#...#"
DATA "#####.#.#.#.#.#"
DATA "#*......#...#*#"
DATA "###############"

' Plays one maze. Gives true when the player leaves by the door, and false when they give up with Esc.
FUNCTION PlayMaze%
    DIM k AS STRING
    DO
        DrawMaze
        _PRINTSTRING (8, ROWS * TILE + 8), "Gems left: " + _TOSTR$(gemsLeft) + "   Moves: " + _TOSTR$(player.moves)
        k = WaitForKey$
        IF k = CHR$(KEY_ESC) THEN EXIT FUNCTION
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
    LOOP UNTIL tile(player.row, player.col) = "D"
    DrawMaze
    _PRINTSTRING (8, ROWS * TILE + 8), "Out in " + _TOSTR$(player.moves) + " moves! Press a key."
    k = WaitForKey$
    PlayMaze = -1
END FUNCTION

' Reads maze number n from its DATA lines, finds where the player starts, and counts the gems.
SUB LoadMaze (n AS INTEGER)
    DIM mapLine AS STRING
    DIM r AS INTEGER
    DIM c AS INTEGER
    SELECT CASE n
        CASE 1
            RESTORE Maze1
        CASE 2
            RESTORE Maze2
        CASE 3
            RESTORE Maze3
    END SELECT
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

' Reads the best counts from the file, if there is one. A count of 0 means the maze has not been finished yet.
SUB LoadBest
    DIM f AS INTEGER
    DIM n AS INTEGER
    IF _FILEEXISTS(BEST_FILE) THEN
        f = FREEFILE
        OPEN BEST_FILE FOR INPUT AS #f
        FOR n = 1 TO MAZES
            INPUT #f, best(n)
        NEXT
        CLOSE #f
    END IF
END SUB

' Writes the best counts to the file, one a line.
SUB SaveBest
    DIM f AS INTEGER
    DIM n AS INTEGER
    f = FREEFILE
    OPEN BEST_FILE FOR OUTPUT AS #f
    FOR n = 1 TO MAZES
        PRINT #f, best(n)
    NEXT
    CLOSE #f
END SUB

' Lists the best count of each maze, starting at pixel row y.
SUB ShowBest (y AS INTEGER)
    DIM n AS INTEGER
    DIM text AS STRING
    FOR n = 1 TO MAZES
        IF best(n) = 0 THEN
            text = "not finished yet"
        ELSE
            text = _TOSTR$(best(n)) + " moves"
        END IF
        _PRINTSTRING (40, y + (n - 1) * 20), "Maze " + _TOSTR$(n) + ", best: " + text
    NEXT
END SUB

' Draws every tile and the player.
SUB DrawMaze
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

The program runs in a window. The test compares the screen it leaves with QB64pe's, after the 284 keys of its script, `c10-gem-hunt.keys`.
<!-- end generated -->

## Try it yourself

- Draw a maze of your own, and make it maze 4. Which lines must change besides the `DATA`? Delete
  `gemhunt.txt` before you run the game again: it holds counts for three mazes, and reading a fourth would go past
  the end of the file, which stops the program with error 62.
- Show the best count for the maze being played at the bottom of the window.
- Make Esc in a maze go back to the title screen, rather than to the end of the game.

## Where next

You have written a whole game. Some ways to go on:

- Take Gem Hunt further with the topic guides: draw it with
  [pictures](../topics/pictures-and-sprites.md), let it [save a game](../topics/saving-and-loading.md),
  [split it into files](../topics/growing-a-program.md), and [find a bug](../topics/finding-a-bug.md) in it.
- Make it move on its own, with a loop that draws 60 times a second:
  [Run a game loop at a steady speed](../cookbook/steady-game-loop.md) and
  [Move a sprite without flicker](../cookbook/move-a-sprite.md).
- Add sound: [Play a tune](../cookbook/play-a-tune.md) and [Play a sound file](../cookbook/play-a-sound-file.md).
- Add chance, such as gems in new places each game: [Make random numbers](../cookbook/random-numbers.md).
- Use pictures for the tiles: [Show a picture](../cookbook/show-an-image.md).
- Look up any word in the [language reference](../../reference/README.md), and browse the rest of the
  [cookbook](../README.md).

## New words

- A [label](../../reference/glossary.md) such as `Maze1:` marks a place, and
  [`RESTORE`](../../reference/entries/restore.md) makes `READ` start at it.
- [`EXIT FUNCTION`](../../reference/entries/exit.md) leaves a function at once.
- [`OPEN … FOR OUTPUT`](../../reference/entries/open.md) and `FOR INPUT` open a file to write or to read.
- [`FREEFILE`](../../reference/entries/freefile.md) gives a free file number.
- [`PRINT #`](../../reference/entries/print.md) writes to a file, and [`INPUT #`](../../reference/entries/input.md)
  reads from one.
- [`CLOSE`](../../reference/entries/close.md) finishes with a file.
- [`_FILEEXISTS`](../../reference/entries/_fileexists.md) tells whether a file is there.

Back: [9. Gems and the door](09-gems-and-the-door.md)
