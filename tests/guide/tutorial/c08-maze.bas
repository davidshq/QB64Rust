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
