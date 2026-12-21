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
