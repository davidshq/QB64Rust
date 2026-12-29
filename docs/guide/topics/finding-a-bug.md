# Finding a bug

A program that builds can still go wrong: it prints a wrong answer, stops with an error, or lets the player walk
through a wall. This guide finds bugs with one tool at a time, the cheapest first: the compiler's message, the
output, the warnings, an assertion, the call stack, the debugger, and a unit test. It ends with a bug planted in
Gem Hunt that a test finds. You should know the split Gem Hunt of [Growing a program](growing-a-program.md).

The programs are written for the edition `next`, as a new project is: each variable is declared, and a `SUB` is
called with its arguments in parentheses ([Editions](../../reference/chapters/editions.md)).

## Read the message

The first bug is the one the compiler finds for you. Here the name `total` is misspelled `totl` on one line of a
program that adds up the moves of five games:

```qb64
    total = totl + moves(i)
```

In the edition `next` every variable is declared, so the compiler refuses a name it has not seen:

<!-- begin generated: transcript:bug-misspelled -->
```text
> qb64rust -c misspelled.bas
misspelled.bas:16:13: error: variable `totl` (SINGLE) is not declared (`OPTION _EXPLICIT`)
misspelled.bas:16:13: note: QB64pe: Variable 'totl' (SINGLE) not defined
1 error
```
<!-- end generated -->

The message names the file, the line and the column. In QB64pe's language, where variables need no `DIM`, the same
line builds: `totl` is a new variable that is always 0, and the program prints a wrong total with no message.

## A wrong answer

With the name put right, the program builds and runs, and its answer is still wrong:

<!-- begin generated: topic:bug-average -->
```qb64
' The average number of moves of five games. It has a bug: the average it prints is wrong.
DIM moves(5) AS INTEGER
DIM total AS INTEGER
DIM count AS INTEGER
DIM i AS INTEGER

moves(1) = 88
moves(2) = 95
moves(3) = 79
moves(4) = 101
moves(5) = 90

total = 0
FOR i = LBOUND(moves) TO UBOUND(moves)
    total = total + moves(i)
NEXT
count = UBOUND(moves) - LBOUND(moves) + 1
PRINT "Total moves:"; total
PRINT "Average:"; total / count
SYSTEM
```

The file `misspelled.bas`:

```qb64
$CONSOLE:ONLY
' bug-average with total misspelled on one line, which the edition next does not compile.
DIM moves(5) AS INTEGER
DIM total AS INTEGER
DIM count AS INTEGER
DIM i AS INTEGER

moves(1) = 88
moves(2) = 95
moves(3) = 79
moves(4) = 101
moves(5) = 90

total = 0
FOR i = LBOUND(moves) TO UBOUND(moves)
    total = totl + moves(i)
NEXT
count = UBOUND(moves) - LBOUND(moves) + 1
PRINT "Total moves:"; total
PRINT "Average:"; total / count
SYSTEM
```

Output:

```text
Total moves: 453 
Average: 75.5 
```
<!-- end generated -->

The five games took 88, 95, 79, 101 and 90 moves, which is 453, and 453 / 5 is 90.6. The total is right, so the
division is wrong: `count` is not 5. Printing it, with `PRINT "count:"; count` before the last line, shows 6.

`DIM moves(5)` makes an array of six elements, 0 to 5, since an array starts at 0 unless its `DIM` says otherwise.
The program never sets `moves(0)`, so it adds a 0 and counts one game too many. `DIM moves(1 TO 5) AS INTEGER`
makes the five elements the program means, and it then prints 90.6.

**Tip.** When an answer is wrong, print the values it is made of, one line each, and compare each with what you
expect. The first one that differs is where to look.
<!-- src: tests\guide\topics\bug-average -->

## Turn on the warnings

`-w` prints warnings about code that builds but is probably a mistake: a SUB that nothing calls, code after
`SYSTEM` that never runs, a local variable that is never set
([Warnings about likely mistakes](../../MANUAL.md#warnings-about-likely-mistakes)). They cost nothing to read, and
the editor shows them as you type. [Growing a program](growing-a-program.md#the-warnings) shows one.

## State what must be true

An `_ASSERT` says what must be true at a line. With `$ASSERTS` at the top of the program, an `_ASSERT` whose
condition is false stops the program there, and prints its message on the console. Without `$ASSERTS`, it does
nothing ([`_ASSERT`](../../reference/entries/_assert.md)). This is the average program with one before the
division:

<!-- begin generated: topic:bug-assert -->
```qb64
$ASSERTS
$CONSOLE:ONLY
' bug-average with an _ASSERT that states what must be true before it divides: one element for each game.
CONST GAMES = 5
DIM moves(5) AS INTEGER
DIM total AS INTEGER
DIM count AS INTEGER
DIM i AS INTEGER

moves(1) = 88
moves(2) = 95
moves(3) = 79
moves(4) = 101
moves(5) = 90

total = 0
FOR i = LBOUND(moves) TO UBOUND(moves)
    total = total + moves(i)
NEXT
count = UBOUND(moves) - LBOUND(moves) + 1
_ASSERT count = GAMES, "count is " + _TOSTR$(count) + ", but there are " + _TOSTR$(GAMES) + " games"
PRINT "Total moves:"; total
PRINT "Average:"; total / count
SYSTEM
```

Output:

```text
count is 6, but there are 5 games

Runtime error: Line: 21 (in main module)
_ASSERT failed (check console for description) (error 315)
```
<!-- end generated -->

The program stops before it prints a wrong answer, and the message says what was wrong. Keep the `_ASSERT` lines
when the bug is fixed: they catch the next one, and without `$ASSERTS` they do not stop the program.

## Where a runtime error came from

A runtime error names the line where it happened. When that line is in a SUB that several lines call, the line
does not say which call led there. A program built with `--call-trace` adds the call stack: the procedure that
was running, and the line of each call that led to it
([The call stack of a runtime error](../../MANUAL.md#the-call-stack-of-a-runtime-error)):

<!-- begin generated: topic:bug-stack -->
```qb64
' Prints the first and the last game. Two lines call ShowGame, and one of them passes a game that is not there.
CONST GAMES = 5
DIM SHARED moves(1 TO GAMES) AS INTEGER

moves(1) = 88
moves(2) = 95
moves(3) = 79
moves(4) = 101
moves(5) = 90

ShowGame(1)
ShowGame(LastGame)
SYSTEM

' Prints the moves of game n.
SUB ShowGame (n AS INTEGER)
    PRINT "Game"; n; "took"; moves(n); "moves"
END SUB

' The number of the last game: one too many, since it counts from 0.
FUNCTION LastGame RETURNS INTEGER
    LastGame = GAMES + 1
END FUNCTION
```

Not run: Its runtime error is shown by the transcript bug-stack, which builds it with --call-trace.
<!-- end generated -->

<!-- begin generated: transcript:bug-stack -->
```text
> qb64rust -c bug-stack.bas --call-trace
> bug-stack
building bug-stack.exe
bug-stack.exe
Game 1 took 88 moves
Game 6 took
Runtime error: Line: 18 (in main module)
Subscript out of range (error 9)
Call stack:
  SUB ShowGame (bug-stack.bas:18)
  Main module (bug-stack.bas:13)
```
<!-- end generated -->

The error is on line 18, in `ShowGame`, but line 18 is right. The call stack's last row says the main module called
`ShowGame` on line 13, which passes `LastGame`. So `LastGame` gives 6, a game that is not there.

## Step through it in the debugger

When reading does not find the bug, watch the program run. In VS Code with the QB64Rust extension
([Debug it](../../QUICKSTART.md#debug-it)):

1. Click in the gutter to the left of a line before the bug, such as the `FOR` line of the average program, to set
   a breakpoint.
2. Press **F5**. The program is built for debugging and stops at that line.
3. Step one BASIC line at a time, and watch `total`, `i` and `count` under "Locals" and "Main module", or hover a
   name to see its value.

In the average program, the first step into the loop shows `i` at 0, not 1.

## Record the values of variables

A build with `--trace-values` records each value a store leaves in a variable over a whole run, for a value that
goes wrong only now and then. A tool of the repository then lists the range each variable took
([Recording the values of variables](../../MANUAL.md#recording-the-values-of-variables)).

## In Gem Hunt

This Gem Hunt has a bug in the module `Maze`: in the first maze, the player can walk into some walls. Here the
player went down 4, right 2 and up, and stands inside a wall:

![Gem Hunt with the player inside a wall](bug-gem-hunt.png)

The game's rules are in a module that draws nothing and reads no key, so a test can find the bug without playing.
One of the tests of [Growing a program](growing-a-program.md#a-first-unit-test) checks that wall:

```qb64
SUB TestAWallAboveStopsThePlayer
    DIM n AS INTEGER
    Maze.Load(1)
    FOR n = 1 TO 4
        Maze.Move(Maze.Direction.Down)
    NEXT
    Maze.Move(Maze.Direction.Right)
    Maze.Move(Maze.Direction.Right)
    AssertEqualInt(6, Maze.player.row, "row before")
    AssertEqualInt(4, Maze.player.col, "column before")
    Maze.Move(Maze.Direction.Up)
    AssertEqualInt(6, Maze.player.row, "the wall at row 5, column 4 stops the player")
END SUB
```

Run against this Gem Hunt, three of the five tests go wrong:

<!-- begin generated: transcript:bug-test -->
```text
> qb64rust test maze_test.bas --jobs 1
ok      maze_test.bas:TestLoadFindsThePlayer (0.20 s)
ok      maze_test.bas:TestAWallStopsThePlayer (0.12 s)
FAIL    maze_test.bas:TestAWallAboveStopsThePlayer (0.13 s)
ERROR   maze_test.bas:TestTheDoorIsShutWhileGemsAreLeft (0.13 s)
FAIL    maze_test.bas:TestAGemIsPickedUp (0.12 s)

--- FAIL maze_test.bas:TestAWallAboveStopsThePlayer
the wall at row 5, column 4 stops the player: expected 6, got 5
  in the SUB at maze_test.bas:19
its folder is kept: <temp>\qb64rust-test\…\tests\TestAWallAboveStopsThePlayer\temp

--- ERROR maze_test.bas:TestTheDoorIsShutWhileGemsAreLeft
Subscript out of range (error 9)
  at maze.bas:87
output:
  
  Runtime error: Line: 87 (in maze.bas)
  Subscript out of range (error 9)
its folder is kept: <temp>\qb64rust-test\…\tests\TestTheDoorIsShutWhileGemsAreLeft\temp

--- FAIL maze_test.bas:TestAGemIsPickedUp
moves: expected 8, got 6
  in the SUB at maze_test.bas:38
its folder is kept: <temp>\qb64rust-test\…\tests\TestAGemIsPickedUp\temp

2 passed, 2 failed, 1 errors, 0 timed out
```
<!-- end generated -->

The error points at line 87 of `maze.bas`, the `SELECT CASE` of `CanWalk`:

```qb64
    SELECT CASE tile(c, r)
```

The row and the column are swapped. `tile(c, r)` reads the tile at row c, column r, which is a wall only where the
maze happens to be the same both ways, and is outside the array for a column above 11. Written
`SELECT CASE tile(r, c)`, it is the Gem Hunt of [Growing a program](growing-a-program.md#in-gem-hunt), whose tests
all pass.

The main file is that guide's, with its first line changed. The modules, the project file and the tests are in the
repository's `tests\guide\topics\bug-gem-hunt.files\` folder.

<!-- begin generated: topic:bug-gem-hunt -->
```qb64
' Gem Hunt in three files, with a bug: in maze 1, the player can walk into some of the walls.
IMPORT Maze
IMPORT Draw

CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST BEST_FILE = "gemhunt.txt"

DIM SHARED best(1 TO Maze.MAZES) AS INTEGER
DIM level AS INTEGER
DIM gaveUp AS INTEGER
DIM k AS STRING

SCREEN _NEWIMAGE(Maze.COLUMNS * Draw.TILE, Maze.ROWS * Draw.TILE + Draw.TILE, 32)
_TITLE "Gem Hunt"
LoadBest()

DO
    ' The title screen.
    CLS
    _PRINTSTRING (40, 48), "G E M   H U N T"
    _PRINTSTRING (40, 88), "Collect every gem, then leave by the door."
    _PRINTSTRING (40, 108), "Arrow keys walk. Esc gives up."
    ShowBest(148)
    _PRINTSTRING (40, 248), "Press a key to start."
    k = WaitForKey$

    ' Play the mazes in order, until the last one is done or the player gives up.
    level = 1
    gaveUp = 0
    DO WHILE level <= Maze.MAZES AND gaveUp = 0
        Maze.Load(level)
        IF PlayMaze THEN
            IF best(level) = 0 OR Maze.player.moves < best(level) THEN best(level) = Maze.player.moves
            level = level + 1
        ELSE
            gaveUp = -1
        END IF
    LOOP
    SaveBest()

    ' The end of a game.
    CLS
    IF gaveUp THEN
        _PRINTSTRING (40, 48), "You gave up in maze " + _TOSTR$(level) + "."
    ELSE
        _PRINTSTRING (40, 48), "You found every gem in every maze!"
    END IF
    ShowBest(88)
    _PRINTSTRING (40, 188), "Play again? (Y/N)"
    DO
        k = UCASE$(WaitForKey$)
    LOOP UNTIL k = "Y" OR k = "N"
LOOP UNTIL k = "N"
SYSTEM

' Plays one maze. Gives true when the player leaves by the door, and false when they give up with Esc.
FUNCTION PlayMaze RETURNS INTEGER
    DIM k AS STRING
    DIM y AS INTEGER
    y = Maze.ROWS * Draw.TILE + 8
    DO
        Draw.Board()
        _PRINTSTRING (8, y), "Gems left: " + _TOSTR$(Maze.gemsLeft) + "   Moves: " + _TOSTR$(Maze.player.moves)
        k = WaitForKey$
        IF k = CHR$(KEY_ESC) THEN EXIT FUNCTION
        IF ASC(k) = 0 THEN
            SELECT CASE ASC(k, 2)
                CASE KEY_UP
                    Maze.Move(Maze.Direction.Up)
                CASE KEY_DOWN
                    Maze.Move(Maze.Direction.Down)
                CASE KEY_LEFT
                    Maze.Move(Maze.Direction.Left)
                CASE KEY_RIGHT
                    Maze.Move(Maze.Direction.Right)
            END SELECT
        END IF
    LOOP UNTIL Maze.TileAt$(Maze.player.row, Maze.player.col) = "D"
    Draw.Board()
    _PRINTSTRING (8, y), "Out in " + _TOSTR$(Maze.player.moves) + " moves! Press a key."
    k = WaitForKey$
    PlayMaze = -1
END FUNCTION

' Reads the best counts from the file, if there is one. A count of 0 means the maze has not been finished yet.
SUB LoadBest
    DIM f AS INTEGER
    DIM n AS INTEGER
    IF _FILEEXISTS(BEST_FILE) THEN
        f = FREEFILE
        OPEN BEST_FILE FOR INPUT AS #f
        FOR n = 1 TO Maze.MAZES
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
    FOR n = 1 TO Maze.MAZES
        PRINT #f, best(n)
    NEXT
    CLOSE #f
END SUB

' Lists the best count of each maze, starting at pixel row y.
SUB ShowBest (y AS INTEGER)
    DIM n AS INTEGER
    DIM text AS STRING
    FOR n = 1 TO Maze.MAZES
        IF best(n) = 0 THEN
            text = "not finished yet"
        ELSE
            text = _TOSTR$(best(n)) + " moves"
        END IF
        _PRINTSTRING (40, y + (n - 1) * 20), "Maze " + _TOSTR$(n) + ", best: " + text
    NEXT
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
```

The file `draw.bas`:

```qb64
' Drawing Gem Hunt's maze, from what the module Maze holds.
MODULE Draw
IMPORT Maze
EXPORT TILE, Board

CONST TILE = 32
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST DOOR_COLOR = _RGB32(150, 90, 40)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)

' Draws every tile and the player.
SUB Board
    DIM r AS INTEGER
    DIM c AS INTEGER
    CLS
    FOR r = 1 TO Maze.ROWS
        FOR c = 1 TO Maze.COLUMNS
            DrawTile(r, c)
        NEXT
    NEXT
    DrawCircle(Maze.player.row, Maze.player.col, 12, PLAYER_COLOR)
END SUB

' Draws the tile at row r, column c. The door is a filled box while it is shut, and only its frame once it is open.
SUB DrawTile (r AS INTEGER, c AS INTEGER)
    DIM x AS INTEGER
    DIM y AS INTEGER
    x = (c - 1) * TILE
    y = (r - 1) * TILE
    SELECT CASE Maze.TileAt$(r, c)
        CASE "#"
            LINE (x, y)-(x + TILE - 1, y + TILE - 1), WALL_COLOR, BF
        CASE "*"
            DrawCircle(r, c, 8, GEM_COLOR)
        CASE "D"
            IF Maze.gemsLeft = 0 THEN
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
    x = (c - 1) * TILE + TILE \ 2
    y = (r - 1) * TILE + TILE \ 2
    CIRCLE (x, y), radius, shade
    PAINT (x, y), shade
END SUB
```

The file `maze.bas`:

```qb64
' Gem Hunt's mazes, and the rules of walking in them. Nothing here draws or reads a key.
MODULE Maze
EXPORT COLUMNS, ROWS, MAZES, Direction, PlayerState, player, gemsLeft, Load, TileAt, CanWalk, Move

CONST COLUMNS = 15, ROWS = 11, MAZES = 3

' The four ways the player can walk.
ENUM Direction
    Up
    Down
    Left
    Right
END ENUM

TYPE PlayerState
    row AS INTEGER
    col AS INTEGER
    moves AS INTEGER
END TYPE

DIM SHARED player AS PlayerState
DIM SHARED gemsLeft AS INTEGER
DIM SHARED tile(1 TO ROWS, 1 TO COLUMNS) AS STRING
DIM SHARED plans AS LIST OF LIST OF STRING

' The plans of the three mazes, one string a row: # a wall, * a gem, D the door, P where the player starts.
plans.Add(["###############", _
           "#P....#.......#", _
           "#.###.#.#####.#", _
           "#.#*..#.#...#.#", _
           "#.#####.#.#.#.#", _
           "#.......#.#*..#", _
           "#####.###.#####", _
           "#*..#.....#...#", _
           "#.#.#####.#.#D#", _
           "#.#...*.....#.#", _
           "###############"])
plans.Add(["###############", _
           "#P..#....*....#", _
           "#.#.#.#####.#.#", _
           "#.#...#...#.#.#", _
           "#.#####.#.#.#.#", _
           "#*......#...#*#", _
           "#######.#####.#", _
           "#.....#.....#.#", _
           "#.###.#####.#.#", _
           "#*..#.......#D#", _
           "###############"])
plans.Add(["###############", _
           "#.....*.......#", _
           "#.#####.#####.#", _
           "#.#...#.#...#.#", _
           "#.#.#.#.#.#.#.#", _
           "#P..#*..#.#*..#", _
           "#####.###.#####", _
           "#D....#...#...#", _
           "#####.#.#.#.#.#", _
           "#*......#...#*#", _
           "###############"])

' Sets up maze number n from its plan: finds where the player starts, and counts the gems.
SUB Load (n AS INTEGER)
    DIM r AS INTEGER
    DIM c AS INTEGER
    gemsLeft = 0
    player.moves = 0
    FOR r = 1 TO ROWS
        FOR c = 1 TO COLUMNS
            tile(r, c) = MID$(plans[n - 1][r - 1], c, 1)
            IF tile(r, c) = "P" THEN
                player.row = r
                player.col = c
                tile(r, c) = "."
            END IF
            IF tile(r, c) = "*" THEN gemsLeft = gemsLeft + 1
        NEXT
    NEXT
END SUB

' The tile at row r, column c: "#", "*", "D" or ".".
FUNCTION TileAt$ (r AS INTEGER, c AS INTEGER)
    TileAt$ = tile(r, c)
END FUNCTION

' True when the player may walk onto the tile at row r, column c: not a wall, and not the door while it is shut.
FUNCTION CanWalk (r AS INTEGER, c AS INTEGER) RETURNS INTEGER
    SELECT CASE tile(c, r)
        CASE "#"
            CanWalk = 0
        CASE "D"
            CanWalk = (gemsLeft = 0)
        CASE ELSE
            CanWalk = -1
    END SELECT
END FUNCTION

' Moves the player one tile the way given, counts the move, and picks up a gem the player steps on.
SUB Move (way AS Direction)
    DIM r AS INTEGER
    DIM c AS INTEGER
    r = player.row
    c = player.col
    SELECT CASE way
        CASE Direction.Up
            r = r - 1
        CASE Direction.Down
            r = r + 1
        CASE Direction.Left
            c = c - 1
        CASE Direction.Right
            c = c + 1
    END SELECT
    IF CanWalk(r, c) THEN
        player.row = r
        player.col = c
        player.moves = player.moves + 1
        IF tile(r, c) = "*" THEN
            tile(r, c) = "."
            gemsLeft = gemsLeft - 1
        END IF
    END IF
END SUB
```

The file `maze_test.bas`:

```qb64
' Tests of the module Maze: where the player starts, a wall, the shut door, and a gem picked up.
IMPORT Maze

SUB TestLoadFindsThePlayer
    Maze.Load(1)
    AssertEqualInt(2, Maze.player.row, "row")
    AssertEqualInt(2, Maze.player.col, "column")
    AssertEqualInt(0, Maze.player.moves, "moves")
    AssertEqualInt(4, Maze.gemsLeft, "gems")
END SUB

SUB TestAWallStopsThePlayer
    Maze.Load(1)
    Maze.Move(Maze.Direction.Up)
    AssertEqualInt(2, Maze.player.row, "row")
    AssertEqualInt(0, Maze.player.moves, "a move into a wall is not counted")
END SUB

SUB TestAWallAboveStopsThePlayer
    DIM n AS INTEGER
    Maze.Load(1)
    FOR n = 1 TO 4
        Maze.Move(Maze.Direction.Down)
    NEXT
    Maze.Move(Maze.Direction.Right)
    Maze.Move(Maze.Direction.Right)
    AssertEqualInt(6, Maze.player.row, "row before")
    AssertEqualInt(4, Maze.player.col, "column before")
    Maze.Move(Maze.Direction.Up)
    AssertEqualInt(6, Maze.player.row, "the wall at row 5, column 4 stops the player")
END SUB

SUB TestTheDoorIsShutWhileGemsAreLeft
    Maze.Load(1)
    AssertFalse(Maze.CanWalk(9, 14), "the door")
END SUB

SUB TestAGemIsPickedUp
    DIM n AS INTEGER
    Maze.Load(1)
    FOR n = 1 TO 4
        Maze.Move(Maze.Direction.Right)
    NEXT
    Maze.Move(Maze.Direction.Down)
    Maze.Move(Maze.Direction.Down)
    Maze.Move(Maze.Direction.Left)
    Maze.Move(Maze.Direction.Left)
    AssertEqualInt(8, Maze.player.moves, "moves")
    AssertEqualInt(3, Maze.gemsLeft, "gems")
    AssertEqualStr(".", Maze.TileAt$(4, 4), "the gem's tile")
END SUB
```

The file `qb64rust.toml`:

```toml
[project]
edition = "next"
```

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after it presses `space`, `down`, `down`, `down`, `down`, `right`, `right`, `up`, `esc`, `n`.
<!-- end generated -->

## In the reference

- [Assertions and $DEBUG](../../reference/chapters/asserts-and-debug.md),
  [Error handling](../../reference/chapters/error-handling.md), [Lints](../../reference/chapters/lints.md) and
  [Run-time checks](../../reference/chapters/run-time-checks.md).
- The words: [`_ASSERT`](../../reference/entries/_assert.md), [`$ASSERTS`](../../reference/entries/meta-asserts.md),
  [`DIM`](../../reference/entries/dim.md), [`LBOUND`](../../reference/entries/lbound.md),
  [`UBOUND`](../../reference/entries/ubound.md).
