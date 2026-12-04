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
