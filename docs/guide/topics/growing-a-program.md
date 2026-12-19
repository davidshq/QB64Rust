# Growing a program

By chapter 10 of the tutorial, Gem Hunt is close to 300 lines in one file, and each change means finding the
lines it touches. This guide shows how to keep a growing program easy to change: SUBs that take what they need,
records in place of arrays side by side, a project file, modules, the warnings, and a first unit test. It ends
with Gem Hunt in three files that play exactly as the one file did. You should know SUBs and FUNCTIONs
([chapter 8](../tutorial/08-your-own-words.md)) and `TYPE` ([chapter 9](../tutorial/09-gems-and-the-door.md)).

The programs are written for the edition `next`, as a new project is: each variable is declared, a `SUB` is called
with its arguments in parentheses, and lists, enums and modules need no `$EXTENSIONS` line
([Editions](../../reference/chapters/editions.md)).

## A SUB that takes what it needs

A SUB can work on `DIM SHARED` variables, as Gem Hunt's `MovePlayer` works on `player` and `tile`. Then a line
that calls it does not say what it works on, and every caller must set the shared variables first. A SUB that
takes parameters says it in the call, and a FUNCTION gives its answer back:

<!-- begin generated: topic:grow-parameters -->
```qb64
' Two ways for a SUB to get what it works on: from DIM SHARED variables, or as parameters.
DIM SHARED who AS STRING
DIM SHARED moves AS INTEGER

' The first way: the SUB reads the shared variables, so each caller must set them before the call.
who = "Ann"
moves = 88
ShowShared()
who = "Bob"
moves = 95
ShowShared()

' The second way: the SUB takes what it needs, and the call says what that is.
Show("Ann", 88)
Show("Bob", 95)

' A FUNCTION gives its answer back, in place of leaving it in a shared variable.
PRINT "Ann took"; PerGem(88, 4); "moves a gem"
SYSTEM

' Reads who and moves, which any line of the program may have changed.
SUB ShowShared
    PRINT who; " took"; moves; "moves"
END SUB

' Uses only its parameters.
SUB Show (player AS STRING, count AS INTEGER)
    PRINT player; " took"; count; "moves"
END SUB

' The moves for each gem found.
FUNCTION PerGem (count AS INTEGER, gems AS INTEGER) RETURNS SINGLE
    PerGem = count / gems
END FUNCTION
```

Output:

```text
Ann took 88 moves
Bob took 95 moves
Ann took 88 moves
Bob took 95 moves
Ann took 22 moves a gem
```
<!-- end generated -->

Both SUBs print the same lines, but `Show("Bob", 95)` can be read alone. To know what `ShowShared()` prints, you
must find the last lines that set `who` and `moves`, anywhere in the program. Keep `DIM SHARED` for what the whole
program shares, such as Gem Hunt's maze, and pass the rest.

## Records in place of arrays side by side

Three arrays with one element for each gem keep a gem's row, column and value apart, and only the same index ties
them together. An array of a `TYPE` keeps each gem as one value, which a SUB takes as one parameter. A list of
the `TYPE` goes further: it has no size to choose, and a gem is added when it is found and removed when it is spent
([Lists and maps](../../reference/chapters/collections.md)):

<!-- begin generated: topic:grow-type -->
```qb64
' The same gems kept three ways: three arrays side by side, one array of a TYPE, and a list of the TYPE.
TYPE Gem
    row AS INTEGER
    col AS INTEGER
    value AS INTEGER
END TYPE

DIM gemRow(1 TO 3) AS INTEGER
DIM gemCol(1 TO 3) AS INTEGER
DIM gemValue(1 TO 3) AS INTEGER
DIM gems(1 TO 3) AS Gem
DIM found AS LIST OF Gem
DIM g AS Gem
DIM i AS INTEGER

' Three arrays: gem i is gemRow(i), gemCol(i) and gemValue(i), and only the same i ties them together.
gemRow(1) = 4: gemCol(1) = 4: gemValue(1) = 10
gemRow(2) = 6: gemCol(2) = 12: gemValue(2) = 20
gemRow(3) = 8: gemCol(3) = 2: gemValue(3) = 10
PRINT "Three arrays:"
FOR i = 1 TO 3
    PRINT "  gem " + _TOSTR$(i) + " at row " + _TOSTR$(gemRow(i)) + ", column " + _TOSTR$(gemCol(i)) + _
        ", worth " + _TOSTR$(gemValue(i))
NEXT

' One array of a TYPE: gem i is gems(i), one value with three members.
FOR i = 1 TO 3
    gems(i).row = gemRow(i)
    gems(i).col = gemCol(i)
    gems(i).value = gemValue(i)
NEXT
PRINT "One array of Gem:"
FOR i = 1 TO 3
    ShowGem(gems(i))
NEXT

' A list of the TYPE has no size to choose: a gem is added when it is found, and taken out when it is spent.
g.row = 6: g.col = 12: g.value = 20
found.Add(g)
found.Add(gems(1))
PRINT "Found"; found.Count; "gems:"
FOR i = 0 TO found.Count - 1
    ShowGem(found[i])
NEXT
found.Remove(0)
PRINT "After one is spent,"; found.Count; "is left:"
ShowGem(found[0])
SYSTEM

' Prints one gem: a whole record passes as one parameter.
SUB ShowGem (one AS Gem)
    PRINT "  at row " + _TOSTR$(one.row) + ", column " + _TOSTR$(one.col) + ", worth " + _TOSTR$(one.value)
END SUB
```

Output:

```text
Three arrays:
  gem 1 at row 4, column 4, worth 10
  gem 2 at row 6, column 12, worth 20
  gem 3 at row 8, column 2, worth 10
One array of Gem:
  at row 4, column 4, worth 10
  at row 6, column 12, worth 20
  at row 8, column 2, worth 10
Found 2 gems:
  at row 6, column 12, worth 20
  at row 4, column 4, worth 10
After one is spent, 1 is left:
  at row 4, column 4, worth 10
```
<!-- end generated -->

## A project file

A file named `qb64rust.toml` beside the program holds its settings. Gem Hunt's says which language it is written
in:

```toml
[project]
edition = "next"
```

The edition `next` turns on what this guide uses: declared variables, calls in parentheses, lists, enums and
modules ([The settings file](../../MANUAL.md#the-settings-file)). Put that file beside chapter 10's Gem Hunt and
it no longer builds, since its calls are written the old way. The compiler shows each line to write:

```text
gemhunt.bas:35:5: error: a call takes its arguments in parentheses: `ShowBest(148)`
```

So rewrite the calls first, while there is no settings file:
`qb64rust -y -f:CallParens=true gemhunt.bas -o gemhunt2.bas` writes the program again with every call in the new
form. Then write the file, or let
`qb64rust init --edition next` write it. In a folder that already holds a program, `init` keeps QB64pe's language
unless it is given `--edition next` ([Setting up a project](../../MANUAL.md#setting-up-a-project)).

## Modules

A module is a file that keeps its own names. Its `EXPORT` line says which names other files may use, and the rest
stay hidden. A program uses a module with `IMPORT`, and writes its names after the module's name and a dot
([Modules](../../reference/chapters/modules.md)).

Gem Hunt splits into three files:

| File | What it holds |
|---|---|
| `maze.bas`, module `Maze` | The three mazes, the tiles, the player, and the rules of walking: `Load`, `CanWalk`, `Move` |
| `draw.bas`, module `Draw` | The drawing of the maze: `Board`, which draws every tile and the player |
| `grow-gem-hunt.bas` | The game: the title screen, the play of each maze, the best counts, the keys |

`maze.bas` starts with its name and what it exports:

```qb64
MODULE Maze
EXPORT COLUMNS, ROWS, MAZES, Direction, PlayerState, player, gemsLeft, Load, TileAt, CanWalk, Move
```

The tile array is not in that list. Another file reads a tile with `Maze.TileAt$(r, c)`, and only the module's own
SUBs change one, so a stray line elsewhere cannot put a wall in the middle of a maze.

A module holds no `DATA` lines yet, so the mazes are a list of strings, one list for each maze, which the module
fills when the program starts:

```qb64
DIM SHARED plans AS LIST OF LIST OF STRING
```

`Maze.Load(n)` then takes maze n from `plans[n - 1]`. `draw.bas` uses the names of `Maze`, so it imports it too:

```qb64
MODULE Draw
IMPORT Maze
EXPORT TILE, Board
```

The main file imports both, and calls `Draw.Board()`, `Maze.Load(level)` and `Maze.Move(Maze.Direction.Up)`.
Its maze counter is now `level`, so that `maze` and `Maze` are not confused.

A program in QB64pe's language splits its files with `$INCLUDE` instead
([`$INCLUDE`](../../reference/entries/meta-include.md)). An included file shares every name with the program, so
it hides nothing.

## The warnings

`-w` prints warnings about code that builds but is probably a mistake
([Warnings about likely mistakes](../../MANUAL.md#warnings-about-likely-mistakes)). A split leaves such code
behind. Here `leftover.bas` is the main file with its old `FUNCTION CanWalk`, which `maze.bas` now holds, still at
its end:

<!-- begin generated: transcript:grow-warnings -->
```text
> qb64rust -w -c leftover.bas
settings from qb64rust.toml
leftover.bas:138:10: warning: FUNCTION `CanWalk` is never called
building leftover.exe
leftover.exe
```
<!-- end generated -->

Nothing calls the old copy, since the game calls `Maze.Move`, so it can go. The editor shows the same warnings as
you type.

## A first unit test

A file whose name ends in `_test.bas` holds unit tests: each `SUB` in it whose name starts with `Test` is one, and
`qb64rust test` runs them ([Testing your code](../../MANUAL.md#testing-your-code)). The module `Maze` draws
nothing and reads no key, so a test can drive it directly. `maze_test.bas` imports it:

```qb64
IMPORT Maze

SUB TestAWallStopsThePlayer
    Maze.Load(1)
    Maze.Move(Maze.Direction.Up)
    AssertEqualInt(2, Maze.player.row, "row")
    AssertEqualInt(0, Maze.player.moves, "a move into a wall is not counted")
END SUB
```

<!-- begin generated: transcript:grow-test -->
```text
> qb64rust test maze_test.bas --jobs 1
ok      maze_test.bas:TestLoadFindsThePlayer (0.22 s)
ok      maze_test.bas:TestAWallStopsThePlayer (0.13 s)
ok      maze_test.bas:TestAWallAboveStopsThePlayer (0.13 s)
ok      maze_test.bas:TestTheDoorIsShutWhileGemsAreLeft (0.15 s)
ok      maze_test.bas:TestAGemIsPickedUp (0.13 s)

5 passed, 0 failed, 0 errors, 0 timed out
```
<!-- end generated -->

`--jobs 1` runs one test at a time, so they are listed in order. A test of the game's rules runs in a fraction of a
second, where playing a maze by hand to see the same thing takes a minute.

## In Gem Hunt

This is the main file. The modules `maze.bas` and `draw.bas`, the project file, `maze_test.bas` and
`leftover.bas` are in the repository's `tests\guide\topics\grow-gem-hunt.files\` folder. Put them beside the main
file to build it. The game draws the same screens as chapter 10's, after the same keys.

![Gem Hunt after its last game, drawn by its three files](grow-gem-hunt.png)

<!-- begin generated: topic:grow-gem-hunt -->
```qb64
' Gem Hunt in three files: this one plays the game, maze.bas holds the mazes and their rules, draw.bas draws them.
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
    x = (c - 1) * TILE + TILE / 2
    y = (r - 1) * TILE + TILE / 2
    CIRCLE (x, y), radius, shade
    PAINT (x, y), shade
END SUB
```

The file `leftover.bas`:

```qb64
' Gem Hunt's main file, with lines the split left behind: the old tile array, gemsLeft and CanWalk.
IMPORT Maze
IMPORT Draw

CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST BEST_FILE = "gemhunt.txt"

DIM SHARED best(1 TO Maze.MAZES) AS INTEGER
DIM SHARED tile(1 TO Maze.ROWS, 1 TO Maze.COLUMNS) AS STRING
DIM SHARED gemsLeft AS INTEGER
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

' True when the player may walk onto the tile at row r, column c: not a wall, and not the door while it is shut.
FUNCTION CanWalk (r AS INTEGER, c AS INTEGER) RETURNS INTEGER
    SELECT CASE tile(r, c)
        CASE "#"
            CanWalk = 0
        CASE "D"
            CanWalk = (gemsLeft = 0)
        CASE ELSE
            CanWalk = -1
    END SELECT
END FUNCTION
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
    SELECT CASE tile(r, c)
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

The program runs in a window. The test compares the screen it leaves with its reviewed recording, after the 284 keys of its script, `grow-gem-hunt.keys`.
<!-- end generated -->

## In the reference

- [Modules](../../reference/chapters/modules.md), [Editions](../../reference/chapters/editions.md),
  [Procedures](../../reference/chapters/procedures.md) and [Lists and maps](../../reference/chapters/collections.md).
- The words: [`MODULE`](../../reference/entries/module.md), [`EXPORT`](../../reference/entries/export.md),
  [`IMPORT`](../../reference/entries/import.md), [`TYPE`](../../reference/entries/type.md),
  [`DIM`](../../reference/entries/dim.md), [`$INCLUDE`](../../reference/entries/meta-include.md).
