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
