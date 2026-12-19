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
